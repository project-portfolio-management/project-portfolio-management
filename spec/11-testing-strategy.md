## 11. Testing Strategy

[Implementation status](14-implementation-status.md) counts the tests in the source tree.
The following suites exercise distinct parts of the contract. CI records which passed for a revision.

### 11.1 Per subproject

| Subproject | Suite | What a passing run establishes |
|---|---|---|
| Matcher | Unit, property, public API and doctests | The library scores the supplied plan pairs, exposes its component scores and round-trips the plan DTO. |
| Service | Workspace library tests and the database-free part of the `main` integration binary | Domain calculations, validation, route and schema inventories, and repository invariants hold for the cases under test. |
| Service with PostgreSQL | The ignored request suites and real-identity suites in `tests/main.rs` | Actual handlers, migrations, database transactions and access decisions work together on the test database. |
| Operator UI | Type checks, Vitest and Playwright | The production UI build renders and responds through the tested workflows. The browser fixtures supply the API responses. |
| Recovery | The `restore` CI job | A scratch database agrees with its source in schema, sequence positions and rows, the service reads its plans and attached files and creates a plan there, and the artifact checks in NFR-16 pass. |

### 11.2 Cross-subproject contracts

- **Service and matcher.** The matcher's `tests/public_api.rs` checks the JSON round trip.
  The service's `tests/requests/plans.rs` stores plans and finds deterministic duplicates across
  different kinds. The request tests in `tests/requests/goals.rs` read back goal edits through the plan.
  The contract also calls for coverage of the duplicate conflict on create and the storage boundary in
  §5.3. Operational sub-resource writes leave matching unchanged except for goal titles.
- **Operator UI and service.** TypeScript mirrors the service DTOs. The Playwright suite uses a
  mock API. A live-service smoke test remains proposed. For a pilot, exercise one complete write and
  read through the deployed UI in the pilot locale, including a validation error. Record the build,
  locale, expected values, and what the operator actually read back (RG-21).

### 11.2a Real Keycloak via Testcontainers (Podman)

`project-portfolio-management-service-with-rust/tests/keycloak_container.rs`
starts a real Keycloak (`quay.io/keycloak/keycloak:26.8.3`, pinned by SHA-256 digest and fully qualified
because Podman refuses short names), imports
`tests/fixtures/keycloak/mxi-realm.json`, mints tokens with the password
grant, and drives them through the real auth guard. It complements the
DB-free `tests/keycloak_guard.rs` (local OIDC stand-in). `#[ignore]`d and
behind the `keycloak` feature; see
[testcontainers-keycloak/](testcontainers-keycloak/index.md). Run:

```sh
export DOCKER_HOST="unix://$(podman machine inspect --format '{{.ConnectionInfo.PodmanSocket.Path}}')"
export TESTCONTAINERS_RYUK_DISABLED=true
cargo test --features keycloak --test main keycloak_container:: -- --ignored
```

Token fetch and verifier configuration must use the same origin
(`http://localhost:<mapped port>`): Keycloak derives `iss` from the request host.

### 11.3 Gates

The [root agent guide](../AGENTS.md) lists the workspace and matcher formatting, lint and test
commands, the PostgreSQL suites, the restore drill and the UI gates. Each behavioural change
includes its specification, implementation and regression test in one commit.

### Load test release gate (AU-231)

For `load-test.mjs run`, each scenario with a configured limit needs at least one HTTP response.
Each configured latency limit (`--slo-p95-ms` or `--slo-p99-ms`) needs its own finite, non-negative
percentile. Compare before rounding. For NFR-2, use `run --only "duplicate check" --slo-p99-ms 500
--max-error-rate 0`. Exactly 500 ms passes. The p99 gate is specific to `run` and other commands
reject the option. Record the volume, machine, topology, login mode, concurrency, duration, errors,
percentiles and memory usage alongside any published measurement.
Before timing a duplicate check with a p99 limit, require the seed's service URL and read back the
seed's write target by ID and name. This catches a different or reset server. Verify the database
population separately because a single plan cannot prove the whole dataset is intact.
Divide failed attempts (non-2xx responses and transport errors) by all HTTP responses plus transport
errors. Exclude requests cut off by the benchmark deadline from both counts. A missing measurement
or exceeded limit fails the run and names the scenario. Reject invalid limits before generating load.

For PR-9, the service benchmark times candidate retrieval at 500, 5,000 and 50,000 indexed plans
with the same probe and the route's scan limit. Check the index size and candidate count before timing. Keep index
construction outside the measurement. Report the HTTP and index timings separately.

### 11.4 Coverage, and what it does not show

Line coverage at `v0.3.1` (22 December 2026; [the audit](../docs/audits/2026-12-22.md) has the method):

| Code | Lines covered | Measured in CI |
|---|---|---|
| Service workspace | 98.09% (service crate 97.44%, domain 99.41%, datetime 99.21%, migration 99.71%) | yes, with no threshold |
| Matcher library | 99.18% | no |
| Web interface, unit tests only | 28.49% (its pages are tested in a browser, which is not counted) | no |
| iOS package, unit tests only | 39.7% (its screens are tested in a simulator, which is not counted) | no |
| Android app | not measured | no |

**Decided (AU-156, OQ-28, 2026-12-25):** 99% of lines is the aim for the Rust crates. Each crate has an enforced floor at
its last measured CI figure (`domain` 99.48%, `datetime` 99.21%, `migration` 99.71%, `service` 97.56%; CI run
`51865435902`, `scripts/coverage-summary.py --check-floors`), which can only rise. Coverage from the browser tests is
still to be collected before an aim is set for the web interface.

**A covered line is not a tested rule.** The audit found defects in domain files at 95% to 99.5%. So a change
that matches a row below includes that test, whatever the coverage figure says:

| The change | The test it needs |
|---|---|
| Computes a new value from a stored one, or checks before it writes | Two writers at once |
| Reads with a limit | More rows than the limit, with the wanted row last |
| Adds or changes a form | Submitted in a language other than English |
| Calculates over tasks | A task with no duration, and one on an assignee's own calendar |
| Uses a mobile platform call | The oldest version the app supports |
