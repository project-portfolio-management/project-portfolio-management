---
name: project-portfolio-management-maintainer-skill
description: Expert maintainer workflow for the Project Portfolio Management repository (Rust matcher, Rust Axum/axa service on sqlx and PostgreSQL 19, SvelteKit 3 UI, Swift and Kotlin apps, specs, governance, releases). Use when changing code, specs, tasks.md, migrations, CI, governance or documents, preparing or checking a release, reviewing a change, or deciding what to do next from the backlog.
---

# Maintaining Project Portfolio Management

Read `AGENTS.md` at the root and the `AGENTS.md` of any project you touch before editing. This skill is the short route
through them; if it disagrees with a file, the file wins and this skill needs fixing. The generic user skill is
`skills/project-portfolio-management-skill/`; the older working-in-the-repo notes are `project-portfolio-management-skill/`.

## Map

| Where | What |
|---|---|
| `project-portfolio-management-service-with-rust/` | workspace: service, `datetime/` (jiff 1.1 types), `domain/` (pure rules; may not depend on axum, axa, sqlx or tokio), `migration/` (frozen SQL) |
| `project-portfolio-management-matcher-with-rust/` | the `Plan` type and matching engine (pure library) |
| `project-portfolio-management-ui-with-svelte/` | SvelteKit 3, Svelte 5 runes, Lily widgets, one `DataTable` |
| `…-mobile-app-with-swift/`, `…-with-kotlin/` | apps at 0.1.0, outside the release tag (`spec/mobile-apps.md`) |
| `spec/`, each project's `spec/index.md` | the source of truth; the entity spec wins on cross-project contract |
| `tasks.md`, `plan.md`, `spec/16-open-questions.md` | backlog, research history, undecided owner questions (OQ-n) |
| `governance/`, `operations/`, `agents/` | registers and policies, run and upgrade guides, shared agent rules |

## The working rules

1. **Spec first.** A behavioural change is one commit holding a spec edit, a code edit and a test edit
   (`agents/spec-driven-development.md`, `spec/18-change-control.md`).
2. **One item, one commit, one push**, then `gh run list`. Stage named files, never `git add -A`. Push the branch by
   name (`git push origin <branch>`), never `git push --all`.
3. **Say plainly what is not built or not verified** in every `CHANGELOG.md` entry (root and project) and in `tasks.md`.
   Never weaken a guard or census test to get green: fix the cause or record why.
4. **An owner decision is not yours.** Open questions (OQ-n) and accepted risks (`governance/accepted-risks.md`) are
   recorded as undecided until the maintainer answers; do not decide them in code.
5. **A delivery by an agent leaves a record** in the pull request (models, review findings, declined findings, what was
   found after review, what it cannot show). A fix commit is re-read by a reviewer who did not write it.
6. Never claim a translation is reviewed (`governance/welsh-translation-review.csv`).
7. Use Podman, not Docker, in instructions. Prefix cargo with `RUSTC_WRAPPER= CARGO_BUILD_RUSTC_WRAPPER=` if the kache wrapper fails.

## Design facts that catch people

- No ORM: plain sqlx through `src/db.rs` only (a census refuses `ctx.db` elsewhere). Rows are `src/models/_entities`.
- Migrations are frozen files in `migration/migrations/`: never edit a released one (checksum), add a new file with a new
  timestamp, and an `.up.sql` with its `.down.sql`. Production does not migrate on start.
- Dates and instants are `crate::datetime` types (over `jiff`); no `chrono`, no system zone.
- Identity is the OIDC token's `sub` (`src/auth/oidc.rs`); email is display and audit only (`tests/identity_key.rs`, NFR-18).
- Absent evidence is `null` with a reason; money is integer minor units per currency. Private plans answer as nonexistent.
- A new route lands in `api-routes.txt`, `openapi.json` and `plan-guard-census.txt`; new personal data lands in
  `governance/personal-data-inventory.csv` and `domain/src/subjects.rs` `COLUMNS`.
- UI: `style:` directives, never `style="…"`; Playwright waits on state, not `waitForTimeout` or `networkidle`
  (`tests/unit/no-fixed-pauses.test.ts` is a ratchet that only goes down); in-app links through `localeHref()`.
- `axum-test` follows `axa`; `jsonwebtoken` stays pinned; bump with care. Action pins are SHAs; bump `rust-toolchain.toml`
  and the `# 1.100.1` comments together.
- Counts in prose go stale: write them with `scripts/generate-status.sh`, not by hand.

## Gates (run what you touched; `scripts/pre-push.sh` runs the fast ones, `scripts/install-pre-push.sh` hooks it)

```sh
# service, from its directory
cargo fmt --all --check && cargo clippy --workspace --all-targets --all-features -- -D warnings && cargo nextest run --workspace --lib
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --document-private-items
cargo nextest run --test main                    # database-free
# database suites: podman compose -f compose.test.yaml up -d --wait, then DB_URL=… cargo nextest run --profile db --test main --run-ignored only
# matcher: cargo fmt --check && cargo clippy --all-targets --all-features -- -D warnings && cargo test --lib
# UI
pnpm run lint && pnpm run check && npx vitest run && PW_PORT=4183 CI=true pnpm exec playwright test
# repository, from the root
bash scripts/generate-status.sh --check; python3 scripts/generate-openapi-bodies.py --check; python3 scripts/generate-llms.py --check
python3 scripts/check-actions-pinned.py; python3 scripts/check-agent-guides.py; python3 scripts/check-links.py
zizmor --offline .github
```

Generators with `--check`: after adding tests run `scripts/generate-status.sh`; after a request-body change run
`scripts/generate-openapi-bodies.py`; after editing `llms.json` run `scripts/generate-llms.py`. After editing a mirrored
document, run `node project-portfolio-management.github.io/scripts/sync-content.mjs` (its `--check` is a CI job).
The link checker's 14,979 broken links under `vendor/` are a standing count, not yours.

## Reviewing

`agents/review-checklist.md` is the one list. Four reviewer agents read it and add no rule: `security-reviewer`,
`database-reviewer`, `rust-reviewer`, `ui-reviewer` (`.claude/agents/`). Use the one that matches the diff. A finding
you decline is written down with the reason.

## Releasing

1. A release is a tag `vX.Y.Z` that equals the service crate and UI versions (the matcher versions on its own); the
   workflow (`.github/workflows/release.yml`) verifies that and pushes an image to GHCR (private until the owner makes it public).
2. The workflow does not re-run tests; it enforces a completed passing `ci.yml` run for `$GITHUB_SHA` via
   `scripts/check-release-ci.py` (PR-1), so wait for `ci.yml` on `main` to finish green before pushing the `vX.Y.Z` tag.
3. Put the notes in the service `CHANGELOG.md` (`scripts/release-notes.sh` reads it): Breaking and Changed first, and
   what was not verified. Bump the version in `AGENTS.md`'s version line and each crate and `package.json`.
4. Tag, push the tag by name, and watch the run. Do not move or reuse a tag. Check memory/notes for a release already in flight.
5. Upgrade guidance for users lives in `operations/upgrade-and-migration.md`; update it if a migration rewrites rows.

## Managing the work

- Pick from `tasks.md` (open items first; each states what is "Not built"). Tick an item only with what landed and what did
  not. Add research to `plan.md` and lessons to `spec/lessons/`.
- Owner decisions wanted now are recorded in `spec/16-open-questions.md` and `governance/accepted-risks.md`; ask for them,
  do not assume them.
- Security reports: `SECURITY.md`. Privacy and erasure: `PRIVACY.md`, `governance/dpia.md`, the data-subject routes.
- Operations for the person on call: `operations/runbook.md`, `operations/backup-and-restore.md`, the restore drill
  `scripts/restore-test.sh` (run alone; two at once collide).
- CI is `.github/workflows/ci.yml` (`ci-ok` is the one required aggregate); `chaos.yml`, `mutants.yml`, `fuzz.yml` and
  `release.yml` are separate. `dependency-review` and `osv` report but are not in `ci-ok`; the owner makes them required.

## Before you say "done"

State which gates you ran and their result, which you did not run (CI, the full database suite, the Playwright suite,
mobile builds), and what the change cannot show. Do not push, tag, or touch another remote branch unless asked.
