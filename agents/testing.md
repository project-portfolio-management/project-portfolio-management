# Testing Strategy — Portfolio Entity

Entity-level view; normative inventory in entity spec
[§11](../spec/11-testing-strategy.md). Per-crate detail: matcher
[agents/testing.md](../project-portfolio-management-matcher-with-rust/agents/testing.md).

## What exists today

| Subproject | Suite | Command | Covers |
|---|---|---|---|
| matcher | Unit tests (`#[cfg(test)]` per module) | `cargo test` | Components, normalization, deterministic rules, kind-agnostic scoring, rank/find_matches |
| matcher | Public-API integration | `cargo test --test main public_api::` | The `lib.rs` re-export surface |
| matcher | Doctests | `cargo test` | rustdoc examples |
| service | DB-free embedding tests | `cargo test --test main matching::` | Matcher embedding + `Plan` JSON round-trip (the DTO/JSONB contract) |
| service | Unit tests | `cargo test --workspace --lib` | Pure rules beside each controller (most in the `domain/` crate); validation pins (`422` on blank name, containment cycle) |
| service | Request suites (`tests/main.rs` → `tests/requests/*`) | `cargo test --test main requests:: -- --ignored --test-threads=1` + Postgres `DB_URL` | Plan CRUD, match, merge, paging, bulk, cpm, task bulk, … `#[ignore]`d, so a plain `cargo test` is DB-free; serial because the database is shared |
| service | Real-token suites | `cargo test --test main <module>:: -- --ignored --test-threads=1` | `private_aggregates` (private plans in every aggregate, enumerates mounted GET routes), `list_paging` (every list vs `openapi::PAGED_LISTS`), `approvals`, `processes`, `controlled_documents`, `cross_plan`, `guests`, … Modules of the one test binary (`tests/main.rs`); each test runs in a process of its own (`own_process!()`), as the auth posture and the ABAC policy are read once per process |
| service | OTLP | `cargo test --test main otlp_` | Real export to an in-process collector, no database |
| service | Keycloak | `cargo test --features keycloak --test main keycloak_guard::` | Keycloak access tokens through the real guard (in-process test IdP) |
| front-end | Type-level check | `pnpm run check` | svelte-check strict, 0 errors / 0 warnings |
| front-end | Build | `pnpm run build` | Production build |

## Quality gates (all PRs)

```bash
# both Rust crates (in the service, `--workspace`/`--all` also cover its `domain` and `migration` crates)
cargo test --workspace --lib
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo fmt --all --check

# front-end
pnpm run check
pnpm run build
```

Three-part PR discipline: a behavioural change carries its spec edit
and its test edit in the same PR.

If several Rust tests report missing files that exist, check whether the test binary embeds another
worktree's `CARGO_MANIFEST_DIR`. Rerun the same gate with a fresh `CARGO_TARGET_DIR`. The default
local runner sets an empty `RUSTC_WRAPPER` because unsetting it can reactivate Cargo's configured wrapper.

Read a gate's own exit code. `cargo clippy … | tail -2 && git push` pushes whatever clippy said, because a pipeline's
status is its last command's (`tail`); on 12 December 2026 a clippy error reached the remote that way, in a clone
without the pre-push hook. Run the gate unpiped (or under `set -o pipefail`) and test its status before committing,
and install the hook once per clone (`scripts/install-pre-push.sh`), which runs the gates with `pipefail`.

A script that makes a repository of its own (`git init`) clears git's variables on its first line:
`unset $(git rev-parse --local-env-vars)`. Git sets `GIT_DIR` for a hook, and from a linked worktree always; on 23 December 2026
a self-test so led to the real repository committed there, and a push tried again without reading its log published the commit.
Push from the main checkout, once, and read the log before a second try.

## What is missing

The request suites need a Postgres (`compose.test.yaml`); confirm what CI
runs against the repository's own CI configuration rather than assuming.
Front-end gaps are tracked by the UI project.

## Contract seams worth pinning

- **Service ↔ matcher.** No adapter exists, so the contract is just
  serde round-tripping plus engine behaviour — `tests/matching.rs`
  pins both. If an adapter ever appears, add a bridge suite.
- **Kind-agnostic matching.** Matching never consults `kind`; pin it
  directly in the matcher (two plans with differing `kind` labels can
  still match) and confirm `check-duplicates` scores across labels.
- **Containment cycles.** A `parent_ref` that points a plan at itself or a
  descendant must return `422`; pin this at the service.
- **Front-end ↔ service.** Types are hand-mirrored; only an e2e smoke
  (T-5) catches drift. Until then, treat any matcher-type change as a
  mandatory `types.ts` review.
- **Private plans and lists.** A new aggregate `GET` must be decided in
  `private_aggregates`; a new list must join `PAGED_LISTS`.
- **Goals bridge.** The goal-title → match-component coupling
  (`data.goals[]`) is worth explicit request-level coverage.

## Writing new tests

- Matcher: keep tests deterministic and IO-free, mirroring the library's
  own rules (no clocks, no RNG seeds that matter). Note the `Timeframe`
  component uses dates — pin fixed dates, never `now()`. Include at least
  one pair with differing `kind` labels to pin that matching is
  kind-agnostic.
- Service: prefer DB-free tests where the behaviour allows; request-level
  tests are `#[ignore]`-gated (need Postgres and a `DB_URL`); tests
  that use real tokens go in their own binary. Never hold a transaction
  while querying the pool in a test setup either: the test pool has one
  connection.
- Construct minimal records with `Plan::new("…")` (kind defaults to
  `None`) and set only the fields under test — renormalization means
  absent components simply drop out of the score.
