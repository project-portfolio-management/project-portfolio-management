# Local-first CI/CD (PPM, proposed 2026-11-04)

> **Status: proposed, not built.** This file is an assessment and a plan. Nothing in it changes how the build runs today, and every decision it lists is the owner's (LC-D1). The owner's reason: GitHub-hosted CI is unreliable and costs money, so do more of it locally.

## Advice, in one paragraph

Make **the local machine the place CI runs first and the place its result is recorded**, and make every hosted runner a second opinion rather than the gate. Do that in this order, because each step pays for itself before the next: (1) one entry point for every check, called by both the developer and the workflow, so "it passed locally" and "it passed in CI" mean the same commands; (2) a pre-push gate that runs the fast stages and an on-demand `all` that runs the rest, in Linux containers where the service needs PostgreSQL, Redis or Keycloak; (3) a signed record of what passed for which commit, posted as a commit status to the hosts that accept one, so branch protection can require it without a hosted runner; (4) narrow the hosted workflow to a weekly clean-room run, tags and manual dispatch. Only after those, and only if one laptop proves a bottleneck, add a self-managed runner (GitLab's is the cheapest fit) or a small always-on Linux machine. **Do not make `act` or a Forgejo runner the plan.**

## Where PPM stands

- **What runs today.** `.github/workflows/ci.yml` (about 1,000 lines and 24 jobs on 2026-12-23, with a `ci-ok` aggregate): API fmt, clippy and DB-free tests; the PostgreSQL 19 integration tests; the restore drill; the matcher; `cargo deny`; dependency review on pull requests and an OSV scan of the seven lockfiles (`osv-scanner.toml`; neither is in `ci-ok`, RE-16); `cargo machete`; the UI (check, unit, build, Playwright and axe); the docs; the Pages site; the container build and compose smoke; the ZAP baseline; a "fresh clone builds with the documented commands" job; gitleaks; and workflow lint. `chaos.yml`, `fuzz.yml`, `mobile.yml`, `mutants.yml` and `release.yml` are separate.
- **A reusable script layer exists in part.** `scripts/` holds the backup, restore, chaos, link, SBOM, pinned-action and status checks, but the workflow does not call one entry point for them.
- **Remotes.** `origin` fetches from GitHub and pushes to GitLab, GitHub and Codefloe (which took the place of Codeberg on 2026-12-23).
- **Machine.** 16 cores, 128 GB, Apple silicon, with `docker`, `colima`, `podman`, `dagger` and `just` installed. A full PPM service run on this machine passed 1201 lib tests in about 5 seconds; clippy in the CI form took 15 minutes cold.

## Options assessed

| Option | Cost | Fit for PPM | Verdict |
|---|---|---|---|
| **One entry point** (`scripts/ci-check.sh <stage>`, or `just`) that the workflow also calls | Free; a few days | Already proven in CRM (GitHub and Woodpecker call the same commands). The other projects inline their steps | **Adopt first.** Everything below depends on it |
| **Pre-push gate** (a fast stage set) plus `all` on demand | Free | The fast stages are fmt, clippy, lib tests and the doc scripts; minutes on 16 cores | **Adopt** |
| **Local attestation**: a git note or signed file of commit, tree hash, stages, durations, tool versions, host; and a **commit status** posted to the host | Free; needs a token per host | Lets branch protection require "local CI passed" on GitHub, GitLab and Forgejo without a hosted runner. Trust is one maintainer's machine | **Adopt**, with the limits under "Risks" |
| **Parallel database suites**: one throwaway database per test binary, binaries run concurrently | Free | The database binaries run serially today. On 16 cores the 20-odd binaries could overlap, for a several-fold speed-up | **Adopt**, after the entry point |
| **Linux containers locally** (colima or docker, digests pinned as in the workflow) | Free | Already installed. Apple silicon runs `arm64`; CI is `amd64`, so run the few parity-sensitive jobs with `--platform linux/amd64` | **Adopt** |
| **Nightly and weekly jobs by `launchd`** (chaos, mutants, `cargo deny` advisories, gitleaks over history, ZAP) | Free | These are the jobs that cost the most hosted minutes and need no push | **Adopt** |
| **GitLab Runner on this machine** (shell executor) for the GitLab mirror | Free | Registers to GitLab.com; no hosted minutes. Runs only while this machine is on and logged in | **Optional** second opinion |
| **Woodpecker on Codeberg** | Free, by request, "as-is", may break | Needs approval; a different pipeline syntax (CRM already carries a `.woodpecker.yml`) | **Optional**; do not depend on it |
| **Dagger** | Free engine | Installed. One pipeline in code for both worlds, a shared cache. Reports of per-step overhead on a Rust workspace | **Pilot** on one project, measured against plain cargo; do not migrate blind |
| **`act`** (run the GitHub workflow locally) | Free | Needs Docker, images lack GitHub's tooling, service containers and API-calling actions are the weak points, and it would run the workflow YAML rather than the shared entry point | **Do not rely on it**; keep it only for debugging a workflow edit |
| **Forgejo Actions runner** | Free | Needs your own Forgejo (Codeberg does not host Actions); not compatible with GitHub Actions; a macOS runner is built from source | **Skip** unless a Forgejo is hosted anyway |
| **GitHub self-hosted runner** | A per-minute platform charge was announced, then reported postponed | Policy has already moved once; building the plan on it repeats the unreliability the owner is trying to leave | **Do not depend on it** |
| **A small always-on Linux machine** running a runner | A few euros a month | Removes the laptop as a single point of failure and gives a native `amd64` clean room | **Decide later**, on evidence from the first weeks |

## The design: local-first, hosted-as-audit

1. **One entry point per project**, with the stages of the current jobs as names. The workflow's steps become `run: scripts/ci-check.sh <stage>`; the service containers stay in the workflow and in the local helper that starts them. A new check is added once.
2. **Two local gates.** `pre-push` runs the fast stages (format, lint, unit, the doc and link scripts). The gate and its self-tests clear what git tells a hook about its repository (`GIT_DIR` and the like), so a push from a linked worktree cannot lead them to the real one. **Built 2026-11-26 (LC-4), upgraded 2026-12-18 (LC-11):** `scripts/ci-changes.sh` (`--local-projects`, `--needs-script-tests`, covering external-file reads across tests) classifies changed files into targets (`docs`, `site`, `matcher`, `ui`, `swift`, `kotlin`, `service`); `scripts/ci-local.sh` (`--smoke` cheap-first fail-fast, `--changed [base]`, `--fast`, `--list`, `PPM_CI_ONLY`, stripping `kache/shims` and wrapper variables unless `PPM_CI_KEEP_CACHE=1`; also `make smoke` and `make test-changed`) runs them; and `scripts/pre-push.sh` (installed by `scripts/install-pre-push.sh`) scopes pushed commits via `scripts/ci-changes.sh`, defaults to `PPM_PRE_PUSH_MODE=smoke` (deferring `cargo doc`, `--test main` and `cargo deny` to `--fast` or hosted CI, while `PPM_PRE_PUSH_MODE=fast` runs them), runs `docs` in a detached worktree of each pushed commit, and deduplicates across `origin`'s four `pushurl` mirrors using `<git-common-dir>/pre-push.stamp` (running only missing delta targets if a mirror lags behind, and never writing a stamp on failure; `PPM_PRE_PUSH_DRY_RUN=1`, `PPM_PRE_PUSH_NO_CACHE=1`). A skip (`PPM_SKIP_PRE_PUSH="why"`) is appended to `<git-common-dir>/pre-push-skips.log`. See [Test and local CI optimization (`TO`)](tests/optimizations/index.md) for the normative rules, cache invariants, Vitest `jsdom` vs `node` evaluation, and measured timings. `all` runs every stage, starts PostgreSQL 19, Redis and Keycloak in containers, and writes the attestation. **Identifier scan (RE-30, built 2026-12-02):** `scripts/check-public-identifiers.py` is one of the fast stages, because the repository is public (spec/07 NFR-5); it reads every tracked text file, not a commit message or a pull request body, so that search stays a manual step. **Release gate tests (PR-1, 2026-12-11):** `scripts/test-check-release-ci.py` is one of the fast stages too, and runs in CI's `pins` job and as `make test-release-gate`. **Secret scan (2026-12-19):** where `gitleaks` is installed, the docs stage scans the history of the pushed commit, as CI's `secrets` job does; a finding that is pushed stays in the history, and one had reached `main` (a made-up test key).
3. **The attestation** (`refs/notes/ci`, plus a `local-ci` commit status) names the commit, the tree hash, each stage with its exit code and duration, the toolchain and image digests, and the host. It is written only when every stage passed on a clean tree. A dirty tree is never attested.
4. **Hosted CI narrows** to `workflow_dispatch`, tags, and a weekly schedule. The weekly run is the clean room: a fresh clone building with the documented commands on `amd64`, which a laptop cannot be.
5. **Release stays reproducible.** Build the Linux binaries on the host with the musl target the specs already describe, build and sign the images, and keep the hosted release workflow as the manual fallback.
6. **Speed comes from the machine we have.** A shared `CARGO_TARGET_DIR`, `sccache` or equivalent, `cargo nextest` where it helps, and the database binaries in parallel. Measure first (LC-1); do not guess.

## Evidence (LC-1, in part, measured 2026-11-26)

Read from the GitHub API for every run of `ci.yml` from 2026-10-10 to 2026-11-26 (676 runs: 591 on a push, 75 on a pull
request, 10 by hand), and timed on this machine during the work of 2026-11-26. **Not measured yet:** any local job
cold (a cleaned target directory), and the local times on a machine nobody else is building on; the local figures below
were taken while other sessions were building, so they are upper bounds.

**Outcomes.** 314 passed, 137 failed, 224 were cancelled, 1 was running. Of the cancelled, 177 ended within 15 minutes:
`concurrency: cancel-in-progress` stopping a run that a newer push replaced, not the platform failing. 8 runs waited more
than five minutes for a runner and 2 more than an hour (the longest 6 h 17 min). 8 runs were re-run.

**Why the 137 failed**, by the first failing step of each failing job (a run can have several causes; the `ci-ok`
aggregate is left out):

| Cause | Runs | Caught by the pre-push gate (LC-4)? |
|---|---|---|
| Slow suites: Playwright, real-token binaries, request suites, coverage, restore, backups, UI check | 59 | No |
| Generated or checked documents: status block, links, site copy, rumdl, derived bodies, translation exports | 53 | Yes (docs stage) |
| Containers, images, the composed stack, ZAP | 39 | No |
| `cargo deny` (mostly advisories published between runs) | 30 | Advisories only, and only when the database has the advisory |
| fmt, clippy, lib tests, UI lint | 28 | Yes (rust and ui stages) |
| Toolchain setup (`dtolnay/rust-toolchain` pinned to a version that did not exist), 2026-10-10 to 2026-10-18 | 15 | No; a workflow defect, since fixed |
| Package versions (syncpack) | 7 | No |

73 of the 137 failed runs had at least one cause the pre-push gate now catches; in 32 those were the only causes. No
failure was classified as the hosted platform itself failing, but the 39 container, image and ZAP failures were not read
one by one and may include registry or network failures; the unreliability visible in the record is the queueing (the
two long waits).

**Where the time goes** (median of the 25 most recent passing runs, minutes): UI with Playwright and axe 41.0;
coverage 27.9; the database suites 19.4; the restore drill 15.1; ZAP 10.7; the container smoke 10.5; the Pages site 8.7;
API fmt, clippy and DB-free tests 6.7; rumdl 6.2; the fresh clone 4.5; everything else under 1. A passing run takes 23.5
minutes at the median and 36.8 at the 90th percentile (jobs run in parallel).

**The same work here, warm** (this machine, 2026-11-26, shared with other builds): the pre-push gate 55 s (its docs
stage 4 s); the UI unit tests 13 to 19 s; every ignored database test in one process 16 min (serial); `make coverage-db`
about 7 to 8 min after the first instrumented build; the full Playwright suite 36.5 min on 8 workers. A hosted run is
not slower than this machine for the long jobs; what a local gate saves is the round trip for the cheap failures.

## Risks

| Risk | What follows | Mitigation |
|---|---|---|
| One machine is a single point of failure, and a sleeping laptop runs nothing | Nightly jobs miss; a push waits | `launchd` with wake, a status page of the last attestation, and the optional always-on machine |
| macOS is not Linux (case, paths, libc, locale, `arm64`) | A pass here, a failure there | Run the service and database stages in Linux containers; the weekly hosted clean room catches the rest |
| An attestation is only as honest as its host | A self-signed "passed" proves little to a second maintainer | State it plainly; sign with a key held off the repository; require the hosted weekly run for any release |
| Secrets on the developer machine | A leaked token posts false statuses | A token that can only post commit statuses; never reuse the push key |
| Two systems drift | Local green, hosted red | Both call the same entry point; a test fails the build if a workflow step is not a call to it |
| Hosted terms change again | A plan built on a free tier breaks | Nothing in this plan needs a hosted service to be free |

## What to measure first

Before any change beyond the entry point, time every job's commands on this machine, cold and warm, and compare with the hosted runs' durations from the workflow history. The decision to add a runner or a machine rests on those numbers and on how often a hosted run was down or queued (LC-1).

## Sources

Read on 2026-11-04. These are search results and vendor pages, not trials: the claims about `act`, Dagger's cache overhead and Codeberg's current terms are **not verified by running them** here, and the last four rows of the options table say what to test first.

- GitHub's pricing announcement: [Update to GitHub Actions pricing](https://github.blog/changelog/2025-12-16-coming-soon-simpler-pricing-and-a-better-experience-for-github-actions/) (a platform charge on self-hosted runners from 1 March 2026) and [GitHub's own summary](https://resources.github.com/actions/2026-pricing-changes-for-github-actions/). A secondary report says the self-hosted charge was postponed: [feedbagel](https://feedbagel.com/post/github-postpones-price-increase-for-self-hosted-runners-in-github-actions). **Re-check GitHub's billing page before relying on either.**
- `act`: [a usage guide listing its limits](https://tessl.io/registry/pantheon-ai/github-actions-toolkit/1.0.1/files/validator/references/act_usage.md) (needs Docker, not fully compatible, secrets supplied by hand, actions that call GitHub's API can fail, default images lack tools GitHub's runners have).
- Forgejo Actions: [differences from GitHub Actions](https://forgejo.org/docs/next/user/actions/github-actions/) (familiar, not compatible; a smaller default image; some `github` context keys and the `permissions` key are ignored) and [a macOS runner built from source](https://angu-software.codeberg.page/devops/2026/03/01/forging-a-mac-os-compatible-forgejo-actions-runner.html).
- Codeberg: [CI](https://docs.codeberg.org/ci/) (Woodpecker, by request, as-is, reasonable use; Forgejo Actions needs your own runner).
- GitLab: [Install GitLab Runner on macOS](https://docs.gitlab.com/runner/install/osx/) (a self-managed runner registers to GitLab.com; the shell executor is the macOS recommendation; the service runs while a user is logged in).
- Dagger: [the engine](https://dagger.io/dagger-engine) (the same pipeline code locally and in CI; a shared layer cache).
- Woodpecker: [local execution](https://woodpecker-ci.org/docs/usage/local-execution) (`woodpecker-cli exec`; pick the Docker backend explicitly; secrets by flag).

## Decision

LC-D1 (proposed, 2026-11-04). Run CI locally first and record the result as an attestation and a commit status; narrow hosted CI to a weekly clean room, tags and manual dispatch.

**Agent guides (RE-25).** `scripts/check-agent-guides.py` fails a tracked `AGENTS.md` with no sibling `CLAUDE.md` that holds only
`@AGENTS.md`, a root guide over 12 KB or another over 32 KB, or a backticked repository path that does not exist. It runs in the
pre-push gate and CI's `pins` job; `--self-test` plants each fault. It does not judge whether a rule belongs in a guide.

### Mutation test outcomes (AU-239)

A timeout is inconclusive. Report the affected mutants and fail the job until a completed run shows that
the tests catch them. A survivor also fails the job, including a run with both survivors and timeouts.
Historical benchmark counts describe their original runs.

One exception (AU-278): a mutant whose loop cannot end can never be reported by a test, only timed out, and no
rerun changes that. `scripts/run-mutants.sh` accepts a timeout that is listed in the workspace's
`.cargo/mutants-loops.txt`; it still fails on any other timeout and on any survivor.

- An entry is added only after the loop has been read, and states why it cannot end. A loop whose only exit is a
  counter overflowing after some 10^17 passes counts, and its entry says so. A test that is only slow under a
  mutant does not count: change the test so that it fails sooner.
- An entry names the file, the mutant and the text of the source line it changes, not the line number, so that an
  edit above the loop does not undo it and the same mutant on a line with other text is not accepted by it. A line
  with identical text elsewhere in the function is accepted like the listed one. An entry accepts one mutant; two
  mutants alike need two entries. Editing the line makes the entry stale, unless the file has the same text on another
  line: the script's test looks for the text anywhere in the file.
- An entry is not an exclusion: the mutant still runs, and a run in which a test catches it is fine.

### Push retries (AU-240)

The gate refuses to stamp a pass when the checked-out commit changes during checks. A failed push requires
the commit and diff review in the [review checklist](../agents/review-checklist.md) before retrying.
