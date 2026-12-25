# Test and Local CI Optimization Specification (TO)

**Status:** active specification covering `LC-4` and `LC-11` (2026-12-18). This document specifies the normative rules, invariants, cache boundaries, change-classification contracts, execution tiers, and verification harnesses that keep local testing fast and CPU-frugal without weakening safety, security, arithmetic, or release guarantees.

The key words `MUST`, `MUST NOT`, `REQUIRED`, `SHALL`, `SHALL NOT`, `SHOULD`, `SHOULD NOT`, `RECOMMENDED`, `MAY`, and `OPTIONAL` in this document are to be interpreted as described in RFC 2119 and RFC 8174.

Related specifications: [Specification index](../../index.md), [Testing strategy](../../11-testing-strategy.md), [Local-first CI/CD](../../local-ci-cd.md), [Architecture](../../08-architecture.md), [Non-functional requirements](../../07-non-functional-requirements.md), and [Rust checked arithmetic](../../rust-checked-arithmetic/index.md).

---

## 1. Problem & Non-Weakening Safety Invariants

Interactive edits, hook runs, and multi-agent verification previously saturated local CPU and wall clock because: (1) consecutive `cargo clippy` and test invocations risked compiler-wrapper cache pollution (`kache/shims`, `CC`/`CXX`) forcing native dependency rebuilds; (2) unoptimized matcher test profiles ran pure-CPU matching and property suites slowly (`tests/main.rs` took `0.60 s` warm); (3) `scripts/generate-status.sh` forked `2 * N` `grep` subprocesses over `tasks.md`; (4) `git push` across `origin`'s four mirror `pushurl` destinations re-ran full checks four times back-to-back even for docs-only or UI-only commits; and (5) running integration binaries, `cargo doc`, and `cargo deny` on every small edit delayed local feedback loops.

Optimizations in this repository are governed by four strict non-weakening invariants:

- **TO-SAFE-1 (No assertion or threshold weakening).** An optimization MUST NOT delete tests, relax assertions, skip failing tests to force green, lower coverage floors, weaken Clippy `deny` rules, or silence a census test.
- **TO-SAFE-2 (Arithmetic overflow checking stays enabled).** Every `[profile.test]` and `[profile.release]` configuration MUST keep `overflow-checks = true` (`RCA-ENF-4` in [Rust checked arithmetic](../../rust-checked-arithmetic/index.md)). Increasing optimization levels (`opt-level = 1` or `2`) MUST NOT disable runtime overflow or debug assertions in tests.
- **TO-SAFE-3 (No silent skips).** Any check omitted by `--smoke` or `--changed` MUST be deferred explicitly to `--fast` or hosted CI, and any target narrowed by `PPM_CI_ONLY` MUST exclude only unselected targets. A target whose prerequisites are missing locally (such as `ui` without `node_modules`, or `swift`/`kotlin` without a `vendor/lily-design-system` checkout) MUST emit `SKIP` with its reason, and missing `ui` dependencies MUST fail non-zero unless `PPM_CI_ALLOW_SKIP=1` is explicitly set.
- **TO-SAFE-4 (Deferred checks run upstream before merge/release).** Every gate deferred from `--smoke` or `--changed` (integration binaries `tests/main.rs`, `cargo doc` with `-D warnings`, migration crate clippy/tests, `cargo deny`, UI production `pnpm build`, site unit tests and `syncpack lint`, database suites, Playwright e2e suites, mobile simulator/APK builds, `mutants`, `osv`, and container smoke) MUST remain enforced by `--fast`, [`.github/workflows/ci.yml`](../../../.github/workflows/ci.yml) (`ci-ok`), [`.github/workflows/mobile.yml`](../../../.github/workflows/mobile.yml), or [`.github/workflows/release.yml`](../../../.github/workflows/release.yml).

---

## 2. Execution Tiers & Gate Ordering

Local and hosted verification operate across five explicit tiers so routine feedback takes seconds while clean-room verification remains complete:

| Tier | Entry point | Scope | Default stop behaviour | When run |
| --- | --- | --- | --- | --- |
| 0 (`pre-push`) | [`scripts/pre-push.sh`](../../../scripts/pre-push.sh) (installed by [`scripts/install-pre-push.sh`](../../../scripts/install-pre-push.sh)) | Change-scoped `--smoke` (`PPM_PRE_PUSH_MODE=smoke\|fast`, default `smoke`) across pushed commits + `docs` in a detached worktree, deduplicated across 4 mirrors | Fail-fast in `--smoke` | Every `git push` |
| 1a (`--changed` / `make test-changed`) | [`scripts/ci-local.sh`](../../../scripts/ci-local.sh) `--changed [base]` / [`Makefile`](../../../Makefile) | Dirty tree (else `@{upstream}` / `origin/main` merge-base..`HEAD`, else `<base>..HEAD` + untracked); selects touched targets via [`scripts/ci-changes.sh`](../../../scripts/ci-changes.sh); defaults to `--smoke` | Fail-fast (`--keep-going` overrides) | After each focused edit |
| 1b (`--smoke` / `make smoke`) | `sh scripts/ci-local.sh --smoke` / `make smoke` | Cheap-first pipeline across selected targets (`docs site matcher ui swift kotlin service`), deferring `--test main`, `cargo doc`, `cargo deny`, `ui` build, and script-test suites unless triggered | Fail-fast (`--keep-going` overrides) | Quick cross-repo confidence |
| 1c (`--fast`) | `sh scripts/ci-local.sh --fast` | Adds script-test harnesses, `site` check/unit + `syncpack lint`, matcher `--all-targets` + `cargo doc` + `--locked` + `cargo deny`, `ui` build, `kotlin` `assembleDebug test lint`, service `--all-targets` + `cargo doc` + `migration` + `--test main` + `cargo deny` (39 steps total when all targets apply) | Keep-going (`--fail-fast` overrides) | Pre-merge local verification |
| 2 / 3 (CI) | [`.github/workflows/ci.yml`](../../../.github/workflows/ci.yml), [`mobile.yml`](../../../.github/workflows/mobile.yml), [`release.yml`](../../../.github/workflows/release.yml) | Clean Linux `x86-64` (+ macOS Swift) run including PostgreSQL 19 `api-db`, `restore`, `coverage`, `mutants`, `mutants-domain`, `deny`, `osv`, `machete`, Playwright `ui` / `ui-real`, `container`, `zap`, `fresh-clone`, `pins`, and `ci-ok` | Independent per job (`ci-ok` aggregates required jobs) | Every push, PR, schedule, and release tag |

- **TO-TIER-1 (Cheap-first ordering in `--smoke`).** [`scripts/ci-local.sh`](../../../scripts/ci-local.sh) MUST execute targets in fixed cheap-first order (`docs`, `site`, `matcher`, `ui`, `swift`, `kotlin`, `service`) regardless of the order passed in `PPM_CI_ONLY` or returned by `scripts/ci-changes.sh`:
  1. `docs`: generated status block (`scripts/generate-status.sh --check`), OpenAPI bodies (`scripts/generate-openapi-bodies.py --check`), `llms.txt`/`llms.json` (`scripts/generate-llms.py --check`), translation review exports, [`scripts/check-agent-guides.py`](../../../scripts/check-agent-guides.py), workflow/pin checks, locale checks, [`scripts/check-public-identifiers.py`](../../../scripts/check-public-identifiers.py), [`scripts/check-links.py`](../../../scripts/check-links.py), site content sync check, [`scripts/lint-markdown.sh`](../../../scripts/lint-markdown.sh) (`rumdl check .`), plus script-test harnesses ([`test-check-release-ci.py`](../../../scripts/test-check-release-ci.py), [`test-pre-push.sh`](../../../scripts/test-pre-push.sh), [`test-ci-changes.sh`](../../../scripts/test-ci-changes.sh), [`test-ci-local.sh`](../../../scripts/test-ci-local.sh)) when `--needs-script-tests` is `true`, `PPM_SMOKE_SCRIPT_TESTS=1`, or `--fast` is set;
  2. `site`: [`project-portfolio-management.github.io/scripts/sync-content.mjs`](../../../project-portfolio-management.github.io/scripts/sync-content.mjs) `--check` (plus `pnpm run check` when `project-portfolio-management.github.io/` itself changed and `node_modules` exists);
  3. `matcher`: `cargo fmt --check`, fuzz lockfile `cargo metadata --locked`, `cargo clippy --lib --bins --all-features -- -D warnings`, and `cargo nextest run --lib` (falling back to `cargo test --lib`);
  4. `ui`: `pnpm run lint`, `pnpm run check`, `pnpm exec vitest run`;
  5. `swift` / `kotlin`: unit tests when `swift`/`java` + Android SDK + `vendor/lily-design-system` (or `LILY_DESIGN_SYSTEM_DIR`, fetched via [`scripts/fetch-lily.sh`](../../../scripts/fetch-lily.sh)) are available;
  6. `service`: `cargo fmt --all --check`, `RCA-ENF-5` arithmetic grep across `src`, `domain/src`, `datetime/src`, and `migration`, fuzz lockfile `cargo metadata --locked`, `cargo clippy --workspace --lib --bins --all-features -- -D warnings`, and `cargo nextest run --workspace --lib` (falling back to `cargo test --workspace --lib`).
- **TO-TIER-2 (Fail-fast default in `--smoke`).** `--smoke` MUST abort after the first failing step (`fail_fast=1`) unless `--keep-going` is supplied, while `--fast` MUST continue across all selected steps (`fail_fast=0`) unless `--fail-fast` is supplied.
- **TO-TIER-3 (Plan inspection and no-op exit).** `sh scripts/ci-local.sh --list` MUST print every planned or skipped step without executing builds or tests. `sh scripts/ci-local.sh --changed` MUST exit `0` when no files changed in scope and `ci-changes.sh --local-projects` emits an empty target set.
- **TO-TIER-4 (`--changed` and `--range` diff selection).** Without `--base` or `--range`, [`scripts/ci-changes.sh`](../../../scripts/ci-changes.sh) MUST inspect uncommitted working-tree changes (`git diff --name-only HEAD` and untracked non-ignored files) when non-empty, and otherwise compute the merge-base against `@{upstream}` (falling back through `origin/HEAD`, `origin/main`, `origin/mobile-apps`, `main`, `mobile-apps`, or `HEAD^`). `--range <zero-sha>..<head>` MUST resolve the branch base so new-branch pushes classify only the branch's changes.

---

## 3. Path Classification & External-File-Read Census

All local target classification (`service`, `matcher`, `ui`, `site`, `swift`, `kotlin`, `docs`) and `--needs-script-tests` detection MUST have a single source of truth in [`scripts/ci-changes.sh`](../../../scripts/ci-changes.sh).

- **TO-CHG-1 (Docs-first isolation).** Every non-empty change enables `docs`, while pure documentation, task, and changelog edits (`spec/*` other than `spec/index.md` and `spec/post-quantum-cryptography/inventory.md`, `tasks.md`, `CHANGELOG.md` in `--mode smoke`) MUST emit `docs` alone without triggering Rust, UI, site, or mobile targets.
- **TO-CHG-2 (Local smoke vs fast asymmetry for UI and root metadata).** Edits under `project-portfolio-management-ui-with-svelte/src/*` MUST emit `ui docs` in `--mode smoke` so local Svelte edits never recompile Rust, and MUST add `service` in `--mode fast` because service DB-free integration tests (`tests/outbound_hosts.rs`) inspect UI sources. Root files read by `public_files.rs` (`README.md`, `INSTALL.md`, `SECURITY.md`, `CITATION.cff`, `NEWS.md`, `COMPARISONS.md`, `BENCHMARKS.md`, `CONTRIBUTING.md`, `RFC.md`, `CODEOWNERS`, `MAINTAINERS.md`, `CHANGELOG.md`, `AI_STATEMENT.md`, `GOVERNANCE.md`) likewise add `service` only in `--mode fast`.
- **TO-CHG-3 (Cross-directory dependency mapping).** Files read across subproject boundaries MUST trigger every reading target in `--mode smoke`:
  - `project-portfolio-management-service-with-rust/domain/src/{currency,canvas,delivery_confidence,benefit_validation,governance,director_pack,schedule_health,lifecycle,fever,evm,mspdi,tracker_import}.rs`, `project-portfolio-management-service-with-rust/src/controllers/{drum,mspdi_import,tracker_import}.rs`, `tests/fixtures/merge-cases.json`, `openapi.json`, `api-routes.txt`, `compose.yaml`, `governance/welsh-translation-review.md`, `governance/translation-reviews/*`, and `scripts/demo/token.mjs` MUST enable `ui`;
  - `project-portfolio-management-matcher-with-rust/{Cargo.toml,Cargo.lock}`, `project-portfolio-management-ui-with-svelte/package.json`, `rust-toolchain.toml`, `operations/prometheus/alerts.yml`, `operations/deployment.md`, `spec/post-quantum-cryptography/inventory.md`, `governance/{personal-data-inventory.csv,retention-schedule.md}`, and `LICENSES/*` / `LICENSE.md` MUST enable `service`;
  - `spec/index.md`, `locales/*`, `operations/wpm-bridge.md`, `README.md`, `INSTALL.md`, `SECURITY.md`, `PRIVACY.md`, `index.md`, and `project-portfolio-management-skill/SKILL.md` MUST enable `site`;
  - `scripts/fetch-lily.sh` MUST enable `swift` and `kotlin`.
- **TO-CHG-4 (External-file-read census enforcement).** [`scripts/test-ci-changes.sh`](../../../scripts/test-ci-changes.sh) MUST statically scan Rust sources (`include_str!`, `include_bytes!`, and cross-directory string paths in `project-portfolio-management-service-with-rust` and `project-portfolio-management-matcher-with-rust`), UI test files (`project-portfolio-management-ui-with-svelte/tests/**/*.ts`), and [`sync-content.mjs`](../../../project-portfolio-management.github.io/scripts/sync-content.mjs) (`DOCS` + `locales/en-001/index.md`) and MUST fail if any referenced external file fails to trigger the reading target.
- **TO-CHG-5 (`script_tests` gating in `--smoke`).** Script test harnesses (`test-check-release-ci.py`, `test-pre-push.sh`, `test-ci-changes.sh`, `test-ci-local.sh`) MUST run in `--smoke` only when `scripts/*` changed (`--needs-script-tests` returns `true`) or `PPM_SMOKE_SCRIPT_TESTS=1` is set, and MUST always run in `--fast`.
- **TO-CHG-6 (Untracked build directory exclusion in agent-guide checks).** [`scripts/check-agent-guides.py`](../../../scripts/check-agent-guides.py) MUST exclude `target`, `node_modules`, and `vendor` when collecting top-level directory prefixes (`tops`) so local build caches or fetched Lily checkouts never distort backticked-path validation.

---

## 4. Rust, Cargo & Profile Rules

- **TO-RUST-1 (Crate-root lint placement).** Production-only panic/unwrap denials (`#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unreachable, clippy::todo, clippy::unimplemented))]`) live in the crate roots ([`project-portfolio-management-service-with-rust/src/lib.rs`](../../../project-portfolio-management-service-with-rust/src/lib.rs), [`src/bin/main.rs`](../../../project-portfolio-management-service-with-rust/src/bin/main.rs), [`domain/src/lib.rs`](../../../project-portfolio-management-service-with-rust/domain/src/lib.rs), [`datetime/src/lib.rs`](../../../project-portfolio-management-service-with-rust/datetime/src/lib.rs), [`migration/src/lib.rs`](../../../project-portfolio-management-service-with-rust/migration/src/lib.rs)), allowing `cargo clippy ... -- -D warnings` to share fingerprints cleanly without per-step extra `-D` CLI overrides.
- **TO-RUST-2 (`kache` stripping without invalidating `cc-rs`).** [`scripts/ci-local.sh`](../../../scripts/ci-local.sh) (`strip_kache_env`) MUST strip `*kache/shims*` from `PATH` and unset `RUSTC_WRAPPER`, `CARGO_BUILD_RUSTC_WRAPPER`, and `CC_KNOWN_WRAPPER_CUSTOM` by default unless `PPM_CI_KEEP_CACHE=1`. It MUST unset `CC`, `CXX`, `HOST_CC`, and `HOST_CXX` **only** when their existing values contain `kache`, and MUST NOT export a default `CC` or `CXX`, preventing `cc-rs` (`rerun-if-env-changed=CC`) from invalidating native dependency builds (`aws-lc-sys`, `ring`) when alternating between shell `cargo` and `scripts/ci-local.sh`.
- **TO-RUST-3 (Smoke library targets only).** In `--smoke`, `matcher` and `service` MUST run `cargo clippy ... --lib --bins --all-features -- -D warnings` and `cargo nextest run ... --lib` (else `cargo test ... --lib`), intentionally deferring `tests/main.rs`, `cargo doc`, `migration` standalone checks, and `cargo deny` to `--fast` and hosted CI so routine edits avoid multi-megabyte integration-binary relinks.
- **TO-RUST-4 (Workspace & fuzz isolation).** Pure domain rules live in `domain/` (`project-portfolio-management-domain`) and date/time wrappers in `datetime/` (`project-portfolio-management-datetime`), keeping HTTP/Axum/`sqlx` dependencies out of `domain/` ([spec/08-architecture.md §8.3c](../../08-architecture.md#83c-the-domain-crate-pure-rules-apart-from-the-service)) so controller edits do not recompile `domain/`. Standalone [`project-portfolio-management-service-with-rust/fuzz/Cargo.toml`](../../../project-portfolio-management-service-with-rust/fuzz/Cargo.toml) (`[workspace]`) and [`project-portfolio-management-matcher-with-rust/fuzz/Cargo.toml`](../../../project-portfolio-management-matcher-with-rust/fuzz/Cargo.toml) stay outside parent workspaces while `--smoke` and `--fast` verify their lockfiles via `cargo metadata --locked`.
- **TO-RUST-5 (Folded integration test binary).** Both [`project-portfolio-management-service-with-rust/Cargo.toml`](../../../project-portfolio-management-service-with-rust/Cargo.toml) and [`project-portfolio-management-matcher-with-rust/Cargo.toml`](../../../project-portfolio-management-matcher-with-rust/Cargo.toml) MUST set `autotests = false` and fold integration modules into one `[[test]] name = "main"` ([service `tests/main.rs`](../../../project-portfolio-management-service-with-rust/tests/main.rs), [matcher `tests/main.rs`](../../../project-portfolio-management-matcher-with-rust/tests/main.rs)), avoiding 69 separate library links in the service and 2 in the matcher. Service tests requiring process-global `OnceLock` or environment isolation MUST use `axa_test::own_process!`.
- **TO-RUST-6 (Selective test and dependency optimization).** Pure-CPU compute crates ([`project-portfolio-management-matcher-with-rust/Cargo.toml`](../../../project-portfolio-management-matcher-with-rust/Cargo.toml)) SHOULD set `[profile.dev.package."*"] opt-level = 2` (with `debug = false`) and `[profile.test] opt-level = 1` while preserving `overflow-checks = true`, `debug = "line-tables-only"`, `split-debuginfo = "unpacked"`, `[profile.mutants] debug = "none", incremental = false`, and `[profile.release] overflow-checks = true`. Large web workspaces ([`project-portfolio-management-service-with-rust/Cargo.toml`](../../../project-portfolio-management-service-with-rust/Cargo.toml)) SHOULD keep `debug = "line-tables-only"`, `split-debuginfo = "unpacked"`, `[profile.dev.package."*"] debug = false`, `[profile.mutants]`, and `[profile.release] overflow-checks = true`, without enabling `opt-level = 1` globally on `[profile.test]`.

---

## 5. Nextest & Database Serialization Rules

- **TO-DB-1 (`nextest` parallel unit suites & `db` group serialization).** [`project-portfolio-management-service-with-rust/.config/nextest.toml`](../../../project-portfolio-management-service-with-rust/.config/nextest.toml) MUST define `[test-groups] database = { max-threads = 1 }` and `[profile.db]` (inheriting `ci`, with `slow-timeout = { period = "120s", terminate-after = 5 }`, overriding `binary(=main)` to `database`), so database integration suites serialize safely against the shared PostgreSQL test database while non-DB unit and integration tests run in parallel across cores.
- **TO-DB-2 (`requests::` split against shared PostgreSQL).** Database test invocations MUST separate `requests::` suites from the remaining ignored suites (`cargo nextest run --profile db --test main --run-ignored only -E 'test(/^requests::/)'` followed by `-E 'not test(/^requests::/) and not test(/^load_test::/)'`), matching CI's `api-db` job (`LC-5` parallel per-binary scratch databases remains open).

---

## 6. Front-End (Vitest, SvelteKit & Site) Optimization Rules

- **TO-UI-1 (Intentional `jsdom` + `vmThreads` pool in Vitest).** [`project-portfolio-management-ui-with-svelte/vite.config.ts`](../../../project-portfolio-management-ui-with-svelte/vite.config.ts) MUST retain `environment: "jsdom"`, `pool: "vmThreads"`, and `setupFiles: ["tests/unit/setup-locales.ts"]` unless locale setup changes. Measured evaluation of moving 117 non-DOM unit files to `// @vitest-environment node` (keeping [`tests/unit/hooks.test.ts`](../../../project-portfolio-management-ui-with-svelte/tests/unit/hooks.test.ts) and [`tests/unit/signin-sso.test.ts`](../../../project-portfolio-management-ui-with-svelte/tests/unit/signin-sso.test.ts) on `jsdom`) reduced Vitest duration only from `9.97 s` to `9.76 s` (`11.05 s` to `10.82 s` wall time) because `vmThreads` + [`setup-locales.ts`](../../../project-portfolio-management-ui-with-svelte/tests/unit/setup-locales.ts) (`loadAllLocales()` across 17 locales) dominates startup, while triggering Node 26 `ExperimentalWarning: localStorage`; therefore the `node` split was intentionally not kept.
- **TO-UI-2 (Production build & browser suites deferred from `--smoke`).** `ui` in `--smoke` runs `pnpm run lint`, `pnpm run check`, and `pnpm exec vitest run` without `--coverage`, deferring `pnpm run build` to `--fast` and Playwright / `axe` suites to explicit local runs (`PW_PORT=4183 CI=true`) and CI.
- **TO-UI-3 (Site check scoping).** In `--smoke`, `site` runs `node scripts/sync-content.mjs --check`, running `pnpm run check` only when `project-portfolio-management.github.io/` itself was directly changed and `node_modules` is present; `pnpm run test:unit` and `pnpm exec syncpack lint` run in `--fast`.

---

## 7. Mobile App Rules

- **TO-MOB-1 (Mobile smoke vs fast gating).** When `swift` or `kotlin` targets are selected, `--smoke` runs `cd PortfolioKit && swift test` ([`PortfolioKit/Package.swift`](../../../project-portfolio-management-mobile-app-with-swift/PortfolioKit/Package.swift)) and `./gradlew test` ([`build.gradle.kts`](../../../project-portfolio-management-mobile-app-with-kotlin/build.gradle.kts)), while `--fast` runs `./gradlew assembleDebug test lint`. Simulator `xcodebuild` against [`PortfolioMobile.xcodeproj`](../../../project-portfolio-management-mobile-app-with-swift/PortfolioMobile.xcodeproj) and `:app:connectedDebugAndroidTest` remain outside `--smoke`/`--fast` in [`.github/workflows/mobile.yml`](../../../.github/workflows/mobile.yml) and manual runs.
- **TO-MOB-2 (Clean skip when Lily or platform SDK is absent).** If `swift`, `java`, `ANDROID_HOME`/`ANDROID_SDK_ROOT`, or `vendor/lily-design-system` (`LILY_DESIGN_SYSTEM_DIR`) is absent, `scripts/ci-local.sh` MUST emit `SKIP` with the missing prerequisite and continue rather than failing unrelated targets.

---

## 8. Generator Scripts & Multi-Mirror Pre-Push Deduplication

- **TO-HOOK-1 (Single-pass status scanning).** [`scripts/generate-status.sh`](../../../scripts/generate-status.sh) MUST aggregate all ticked and open task counts (`- [x] **XX-n` / `- [ ] **XX-n`) in a single `awk` pass over `tasks.md` rather than spawning `2 * N` `grep` subprocesses.
- **TO-HOOK-2 (Smoke default & mode override in `pre-push`).** [`scripts/pre-push.sh`](../../../scripts/pre-push.sh) MUST classify pushed commits via `scripts/ci-changes.sh --local-projects --mode "$mode"` (always adding `docs` whenever commits are pushed), default to `PPM_PRE_PUSH_MODE=smoke` (allowing `PPM_PRE_PUSH_MODE=fast` or explicit `PPM_PRE_PUSH_STAGES`), and default `PPM_CI_ALLOW_SKIP=1` for non-docs targets.
- **TO-HOOK-3 (Detached worktree `docs` verification).** `pre-push.sh` MUST evaluate `docs` inside a temporary detached worktree (`git worktree add --detach --quiet`) of each pushed commit and clean it up on exit, ensuring uncommitted or untracked working-tree files never mask or break pushed documentation checks.
- **TO-HOOK-4 (4-mirror SHA-256 stamp deduplication).** Because `origin` pushes to four `pushurl` mirrors, `pre-push.sh` MUST compute a state key `${mode}|${commit_key}|${worktree_sig}` (via `git hash-object --stdin` over `git status --porcelain=v1 --untracked-files=normal` and `git diff HEAD`) and store verified targets plus `cached_scripts` in `<git-common-dir>/pre-push.stamp`:
  - Consecutive identical mirror pushes whose needed targets and script-test flag are already stamped MUST skip immediately;
  - If a lagging mirror pushes a wider range under the same state key, `pre-push.sh` MUST execute **only** the missing delta targets and record the merged union;
  - Any gate failure MUST NOT write the stamp; working-tree edits, `HEAD` changes, or `PPM_PRE_PUSH_MODE` changes MUST invalidate it; `PPM_PRE_PUSH_DRY_RUN=1` MUST neither run checks nor write the stamp; `PPM_PRE_PUSH_NO_CACHE=1` MUST bypass the stamp.
- **TO-HOOK-5 (Audited skip log).** Setting `PPM_SKIP_PRE_PUSH="<why>"` MUST append a UTC timestamp, commit SHA, and reason line to `<git-common-dir>/pre-push-skips.log` before exiting `0`.
- **TO-HOOK-6 (The site's export).** `make publish-github-pages` pushes `origin/main`'s site folder as commits of their own, without the scripts that the `docs` stage runs. A push to the remote named `github-pages` MUST be refused, before any check runs, unless every pushed commit's tree is exactly `project-portfolio-management.github.io/` of `refs/remotes/origin/main`, every commit in its history holds a site folder that some commit of `origin/main` had, and the working tree holds that same folder. It then MUST run `docs` on `origin/main` in the export's place, the `site` target, and the secret scan over the export's own history (where `gitleaks` is installed), whatever `PPM_PRE_PUSH_STAGES` says. Its stamp MUST NOT count for another remote or another `origin/main`. Limits: it goes by the remote's name and by the local copy of `origin/main`, which `bin/publish-github-pages` fetches first; a push that only deletes is not checked, and one under `PPM_PRE_PUSH_DRY_RUN=1` has its content compared and no check run, as on any remote; it does not read the messages of commits or tags, nor ask whether CI passed on `origin/main`; without the site's `node_modules` the `site` target only compares the content copy.

---

## 9. Measured Evidence

All figures below were measured on Apple silicon macOS during `LC-11` (2026-12-18; warm caches unless noted):

### 9.1 Component CPU & Wall-Time Reductions

| Target / Gate | Before | After | Effect |
| --- | --- | --- | --- |
| `scripts/generate-status.sh` (single-pass `awk`) | `0.72 s` (`2 * N` `grep` subprocesses) | `0.30 s` (byte-identical output) | ~2.4× faster |
| Matcher `cargo test --locked` (warm; `[profile.test]` + `[profile.dev.package."*"]`) | `1.51 s` (`tests/main.rs` `0.60 s`) | `0.71 s` (`tests/main.rs` `0.06 s`) | ~2.1× overall; 10× on `tests/main.rs` |
| UI Vitest `node` vs `jsdom` evaluation (117 pure files on `node`, 2 on `jsdom`) | `9.97 s` Vitest (`11.05 s` wall) | `9.76 s` Vitest (`10.82 s` wall) + Node 26 `localStorage` warning | Not kept (`vmThreads` + `setup-locales.ts` dominates) |
| Service cold vs warm `--smoke` (`kache`-free steady state) | `124.07 s` + `113.96 s` cold | `19.33 s` warm `--smoke` slice | Eliminated cold rebuild overhead |

### 9.2 Slice & Full `--smoke` Timings (`LC-11`)

| Run mode | Scope | Wall time |
| --- | --- | --- |
| `PPM_CI_ONLY=matcher sh scripts/ci-local.sh --smoke` | `matcher` smoke slice | `1.86 s` |
| `PPM_CI_ONLY=site sh scripts/ci-local.sh --smoke` | `site` smoke slice | `2.41 s` |
| `PPM_CI_ONLY=docs sh scripts/ci-local.sh --smoke` | `docs` smoke slice | `8.72 s` |
| `PPM_CI_ONLY=service sh scripts/ci-local.sh --smoke` | `service` smoke slice | `19.33 s` |
| `PPM_CI_ONLY=ui sh scripts/ci-local.sh --smoke` | `ui` smoke slice | `29.04 s` |
| `sh scripts/ci-local.sh --smoke` | Full local `--smoke` run | `57.40 s` |

---

## 10. Verification Harness & Regression Censuses

- **TO-VER-1 (Classifier & external-read census).** [`scripts/test-ci-changes.sh`](../../../scripts/test-ci-changes.sh) verifies empty diffs, docs-only scoping, UI `--mode smoke` vs `--mode fast`, matcher/service/scripts/mobile rules, throwaway git `--range` and zero-SHA new-branch handling, and the Python external-file-read census across service, matcher, UI, and site.
- **TO-VER-2 (Local runner selection & `kache` stripping).** [`scripts/test-ci-local.sh`](../../../scripts/test-ci-local.sh) verifies `--smoke --list` vs `--fast --list`, `PPM_CI_ONLY` cheap-first ordering and unknown-target rejection, `--changed` scoping, clean `swift` skip, `strip_kache_env` (and `PPM_CI_KEEP_CACHE=1`), `--fail-fast`, and `--keep-going`.
- **TO-VER-3 (Mirror deduplication & pre-push safety).** [`scripts/test-pre-push.sh`](../../../scripts/test-pre-push.sh) verifies foreign-hook refusal, install/reinstall/uninstall, `PPM_SKIP_PRE_PUSH` logging, detached worktree failure reporting and cleanup, deletion-only pushes, dry-run, fail-no-stamp retry, 4-mirror single execution, lagged-mirror delta execution, mode invalidation, `PPM_PRE_PUSH_NO_CACHE=1`, dirty-tree stamp invalidation, and the site's export (TO-HOOK-6: let through or refused by its tree, its history, each ref and the working tree, its checks and its stamp) inside a throwaway repository.

---

## 11. Deferred Work & Open Optimization Backlog

- **TO-OPEN-1 (`LC-5`): Parallel database suites.** `api-db` and `nextest --profile db` still serialize database integration tests against one PostgreSQL database (`max-threads = 1`); sharding across per-binary throwaway databases remains open.
- **TO-OPEN-2 (`LC-1`, `LC-2`, `LC-6`, `LC-7`, `LC-8`, `LC-9`, `LC-10`): Local attestation, container orchestration & hosted narrowing.** Full cold timing inventory (`LC-1`), unified CI/local entry point (`LC-2`), container parity wrapper (`LC-3`), `refs/notes/ci` local attestation (`LC-6`), hosted narrowing (`LC-7`), and scheduled `launchd` drills (`LC-8`) remain open in [`tasks.md`](../../../tasks.md).
- **TO-OPEN-3 (Mobile unit tests without fetched Lily).** Local `swift` and `kotlin` smoke checks skip cleanly until `vendor/lily-design-system` is fetched via [`scripts/fetch-lily.sh`](../../../scripts/fetch-lily.sh); `xcodebuild` simulator UI tests and Android instrumented tests remain deferred to manual runs and [`.github/workflows/mobile.yml`](../../../.github/workflows/mobile.yml).
- **TO-OPEN-4 (Vitest locale setup decoupling).** If [`setup-locales.ts`](../../../project-portfolio-management-ui-with-svelte/tests/unit/setup-locales.ts) is refactored away from eager `loadAllLocales()` across every unit test file, re-evaluating `// @vitest-environment node` may yield larger gains; under current `vmThreads` setup, `jsdom` remains faster overall once Node 26 warning noise is weighed.
