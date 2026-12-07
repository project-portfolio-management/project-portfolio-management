# Faster test automation · 7 December 2026

**Start with the operator UI's locale sweep.** The UI finished last in each of the five successful CI runs sampled. Its median job time was **43.9 minutes**, including **39.6 minutes** for the main Playwright step. Two changes are worth trialling independently. Split the locale project onto its own runner, and replace idle-network waits with assertions that the content under test has rendered. Both preserve the route and locale matrix.

## Where the time goes

These are the five most recent successful `main` runs of `ci.yml` returned on 7 December. They ran on 2–3 December, before the current branch's latest changes. Durations come from GitHub job and step timestamps. Workflow elapsed time includes queueing. The older baseline in the repository also identified the UI as the longest job. [November baseline](../../../spec/local-ci-cd.md#evidence-lc-1-in-part-measured-2026-11-26)

| Run | Whole workflow | Operator UI | Main Playwright step | PostgreSQL integration | Instrumented coverage |
| --- | ---: | ---: | ---: | ---: | ---: |
| [89d8bd3b](https://github.com/project-portfolio-management/project-portfolio-management/actions/runs/46993092120) | 49.1 min | 48.5 | 44.7 | 28.9 | 29.6 |
| [a22d074c](https://github.com/project-portfolio-management/project-portfolio-management/actions/runs/47000472311) | 43.1 min | 43.0 | 39.6 | 28.3 | 26.8 |
| [302ca92f](https://github.com/project-portfolio-management/project-portfolio-management/actions/runs/47023127950) | 44.7 min | 43.9 | 33.7 | 17.2 | 18.8 |
| [a872e444](https://github.com/project-portfolio-management/project-portfolio-management/actions/runs/47029062530) | 40.4 min | 40.2 | 36.6 | 30.8 | 30.3 |
| [fd892176](https://github.com/project-portfolio-management/project-portfolio-management/actions/runs/47052407081) | 48.8 min | 48.0 | 44.3 | 28.7 | 30.7 |
| **Median** | **44.7 min** | **43.9** | **39.6** | **28.7** | **29.6** |

The distinction between elapsed time and runner minutes matters here. Two runners can shorten the wait for a result while increasing setup costs. Removing a repeated build or unnecessary wait can improve both. Coverage runs in parallel and is deliberately outside `ci-ok`. Optimizing coverage alone would not have made that check green earlier in this sample. [Aggregate check](../../../.github/workflows/ci.yml#L798)

## 1. Give the locale sweep its own preview server and runner

The Playwright config orders the locale project after the desktop and mobile projects because sharing a busy preview server previously made accessibility tests read half-rendered pages. Separate runners preserve that isolation while letting the projects overlap. The latest sampled green run used two browser workers for all 1,556 tests. The current checkout has 1,567. [Project dependency and rationale](../../../project-portfolio-management-ui-with-svelte/playwright.config.ts#L38) · [Hosted UI job](https://github.com/project-portfolio-management/project-portfolio-management/actions/runs/47052407081/job/144067627848)

I compared the current runner's discovery output for the following selections. The first two sets have **zero overlap**, and their union equals the full default manifest by project, file and test title.

| Invocation from the operator UI directory | Discovered tests | Intended execution |
| --- | ---: | --- |
| `pnpm exec playwright test --project=chromium --project=mobile` | 1,427 | Browser interactions, desktop axe and mobile checks |
| `pnpm exec playwright test --project=every-locale --no-deps` | 140 | All locales on all discovered routes, on an independent server |
| `pnpm exec playwright test tests/e2e/oidc-signin.spec.ts --project=chromium` | 7 | Existing second pass with the Redis session store |

Run both main selections as required jobs, keep the seven Redis cases in addition, and give each job distinct report artifacts. The locale invocation needs `--no-deps` or Playwright runs its predecessors again. Separate hosted runners also isolate the fixed mock-provider and mock-API ports. On a single machine, changing only `PW_PORT` would leave those two ports shared. Preserve the aggregate check's failure behavior by including both jobs in its dependencies. [Server and port configuration](../../../project-portfolio-management-ui-with-svelte/playwright.config.ts#L51) · [Redis pass](../../../.github/workflows/ci.yml#L467)

## 2. Wait for the content being checked

The locale sweep visits **140 routes × 17 locales = 2,380 pages**. Every visit requests `networkidle`, then checks a heading and reads the body. The installed Playwright version waits for a 500 ms quiet interval. Across this matrix that accounts for 1,190 seconds of quiet intervals in aggregate. Some useful work can overlap a quiet interval, and the workers run concurrently, so this is not a wall-clock saving. The shared fixture already documents that a lazily loaded locale can render *after* network idle. [Locale loop](../../../project-portfolio-management-ui-with-svelte/tests/e2e/every-locale.spec.ts#L148) · [Locale inventory](../../../project-portfolio-management-ui-with-svelte/src/lib/locales.ts#L20) · [Shared navigation fixture](../../../project-portfolio-management-ui-with-svelte/tests/e2e/test.ts#L35)

**Measured pilot.** I built the current UI in a temporary checkout, started a local production preview and navigated to the plans list twice in each locale with one Chromium worker. I alternated which mode ran first. Both waited for the correct document language, a visible heading and the seeded plan row. I compared the entire visible body text for each pair. All 17 pairs matched.

| Wait before the same content assertions | Total across 17 navigations |
| --- | ---: |
| Network idle | 13.714 s |
| DOM content loaded | 4.992 s |
| **Difference in this sample** | **8.722 s (64%)** |

Roll this out first on pages with a known data row or a definite empty, error or loaded state. A heading alone can appear while the body still says Loading. Include a deliberately delayed fixture response and a delayed locale catalogue in the trial. Preserve the existing light, dark, phone and translation assertions. Measure on the hosted runners before extrapolating the one-route result. [Plans page loading and data states](../../../project-portfolio-management-ui-with-svelte/src/routes/plans/+page.svelte#L31) · [Desktop accessibility checks](../../../project-portfolio-management-ui-with-svelte/tests/e2e/a11y.spec.ts#L33)

## 3. Build once per browser configuration

The UI workflow builds explicitly, the main Playwright invocation builds again in server startup, and the Redis invocation builds a third time. The demonstration server already reuses the main build. The Pages site likewise builds once in CI and again before its browser tests. The standalone UI build took a median **22 seconds** on the five hosted runs. One local build took 12.5 seconds. The unmeasured cost of moving artifacts between runners could exceed a rebuild of that size. [UI workflow](../../../.github/workflows/ci.yml#L459) · [UI server startup](../../../project-portfolio-management-ui-with-svelte/playwright.config.ts#L53) · [Demo server](../../../project-portfolio-management-ui-with-svelte/tests/e2e/support/demo-server.mjs#L1) · [Site workflow](../../../.github/workflows/ci.yml#L561) · [Site server startup](../../../project-portfolio-management.github.io/playwright.config.ts#L13)

Have CI build the browser fixture explicitly with its public OIDC settings, then start preview from that output. Restart the server with the Redis environment for the second pass. Keep a standalone Playwright invocation able to build from a clean checkout. For separate runners, compare building on each with transferring a same-commit artifact. Verify the sign-in button, memory and Redis sessions, demo mode and all Pages prerendered routes against the reused output. [Public sign-in settings](../../../project-portfolio-management-ui-with-svelte/src/env.ts#L9) · [Server-side session-store choice](../../../project-portfolio-management-ui-with-svelte/src/lib/server/session-store-instance.ts#L16)

## 4. Split the database suites across isolated databases

The latest green database job ran **297 request tests in 924.0 s** and **102 other database tests in 458.9 s**, serially. The median individual test took 3.02 s and the longest took 47.23 s. A simulation assigning those 399 recorded durations, longest first, to two equally fast runners gives **11.5 minutes of test execution per runner**, versus 23.0 minutes serially. This estimate excludes compilation, database startup, cache misses and contention. [Hosted database job](https://github.com/project-portfolio-management/project-portfolio-management/actions/runs/47052407081/job/144067627559) · [Database concurrency rule](../../../project-portfolio-management-service-with-rust/.config/nextest.toml#L25)

Start with the existing two filters running concurrently on separate runners, each with its own PostgreSQL service and the existing serial `db` profile. On the measured run that split would have left 15.4 minutes of request execution on the longer side. Consider duration-balanced partitions only if the simpler split still limits feedback. Preserve the feature and load-test exclusions, run the PL/pgSQL check once with its migrated database, and compare the union of executed test IDs with the original selection. For local parallel runs, also separate search indexes, artifact directories and any fixed ports. Keep the restore drill on its own database. [Current filters and PL/pgSQL step](../../../.github/workflows/ci.yml#L110) · [Search-index isolation](../../../project-portfolio-management-service-with-rust/tests/requests/mod.rs#L95)

**Database templates are a lower priority.** Request-test boot rebuilds the schema. In a scratch PostgreSQL 18.7 cluster I compared creating an empty database and applying the 157 forward migrations with cloning a migrated template. Three fresh runs took 0.395, 0.428 and 0.401 s. The clones took 0.520, 0.276 and 0.319 s. Every database had 157 migration records, 192 public tables and 49 user triggers. This compared setup commands only. It excluded the service's existing-schema drop phase, router boot and test body. Instrument those phases on Linux before adopting a template lifecycle. Keep migration, upgrade, rollback and fresh-install cases on the real migration runner. [Test boot](../../../project-portfolio-management-service-with-rust/src/app.rs#L794) · [Schema reset](../../../project-portfolio-management-service-with-rust/migration/src/lib.rs#L357)

## 5. Make the restore suite exercise restored data

The drill already compares migration history, table contents and stored artifacts. It then runs the request suite with `DB_URL` pointing to the restored copy. The common request helper calls `App::boot_test`, which runs `migrations::fresh` before constructing the router. Those cases repeat expensive clean-schema coverage and cannot establish that the application can read the records restored from backup. The latest hosted plain restore-and-suite step took 16.4 minutes including the backup, restore and comparisons. The time spent on just the repeated tests was not isolated. [Restore workflow](../../../.github/workflows/ci.yml#L249) · [Content comparisons](../../../scripts/restore-test.sh#L92) · [Representative request test](../../../project-portfolio-management-service-with-rust/tests/requests/bulk.rs#L58) · [Request-test boot](../../../project-portfolio-management-service-with-rust/src/app.rs#L794)

Seed a known plan and related record before backup, boot the service against the restored scratch database without resetting it, and assert the service returns those exact records and can read the restored artifact. Include a negative control that makes the probe fail if its seed is missing. Once that probe is demonstrated, replace the duplicate clean-schema suite **in the restore job** while retaining the complete suite in `api-db`. Keep the encrypted drill, digest comparisons and restore-refusal tests. This changes the evidence the drill produces and merits an explicit spec and test review. [Restore command hook](../../../scripts/restore-test.sh#L132) · [Encrypted and mismatch drills](../../../.github/workflows/ci.yml#L260)

## Smaller savings and rollout

- **Markdown lint.** The hosted `Install rumdl` step alone took a median **6.67 minutes**. CI compiles the pinned release from source on every fresh runner. Cache the exact binary by OS, architecture and version, or use a verified pinned release binary. Check its version, run the same full lint command, and measure a cold cache miss as well as a hit. This mainly saves runner minutes while the UI dominates elapsed time. [Lint job](../../../.github/workflows/ci.yml#L518)
- **Coverage.** The script emits a summary after each of four test invocations and then generates four final reports. Trial collection without intermediate reports, retaining one initial cleanup, all four selections, the final HTML, LCOV, JSON and summary, the exclusion expression and the disabled compiler cache wrapper. Compare covered and total lines per crate on the same SHA. No gain has been measured for this change. [Coverage script](../../../project-portfolio-management-service-with-rust/llvm-cov.sh#L26)
- **Matcher and mobile.** The hosted matcher job already took a median 26 seconds. The mobile apps have separate package/JVM and device gates. Use the existing module or test filter for local edit feedback, then run the full platform gate before delivery. The local Android app unit XML recorded 5.8 seconds across four test classes, excluding Gradle setup. No simulator or emulator speedup was measured. [Matcher job](../../../.github/workflows/ci.yml#L285) · [Swift gates](../../../project-portfolio-management-mobile-app-with-swift/README.md#build-run-and-test) · [Android gates](../../../project-portfolio-management-mobile-app-with-kotlin/README.md#build-test-run)

For each change, compare the same commit, inputs, worker count and cache condition. Record time to first failure, time to `ci-ok`, total runner minutes, executed test IDs and retries. Repeat the browser comparison on several hosted runs, including a cold start. Switch the required jobs after the test manifests agree and the slower-rendering fixtures still catch missing content. These recommendations were evaluated with historical CI timings, local discovery, one paired browser experiment and an isolated database setup experiment. The proposed workflow has not run in CI.
