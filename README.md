# Project Portfolio Management

One entity, five projects plus a GitHub Pages docs site: a registry of **plans** (one recursive
`/api/plans` collection; an optional `kind` label such as Portfolio, Project
or Program; any plan may contain any other) with explainable duplicate
matching, plus a project-management workspace (tasks, schedule, cost,
resources, governance).

**Version 0.4.4** checks that a what-if preview still matches the edits being saved and rejects amounts
that would lose precision. It also protects scenario commitments and funding changes during concurrent edits.
Before upgrading, check for queued bulk jobs. The container starts a worker by default. Critical-chain
schedules still have limitations for overlapping and part-time work (AU-213 and AU-214).
See the [release notes](CHANGELOG.md) for details.

| Subproject | What it is | Run | Test |
|---|---|---|---|
| [`project-portfolio-management-matcher-with-rust`](project-portfolio-management-matcher-with-rust) | Rust library: the `Plan` type and the matching engine, embedded by the API | `cargo run` (demo) | `cargo test`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo fmt --check` |
| [`project-portfolio-management-service-with-rust`](project-portfolio-management-service-with-rust) | Axum and axa REST service; the API DTO is the matcher's `Plan` | `cargo run -- start` (needs Postgres) | `cargo test` (database-free); `DB_URL=… cargo test --test main -- --ignored --test-threads=1 --skip load_test::` (the database suites; need Postgres; see [AGENTS.md](AGENTS.md)) |
| [`project-portfolio-management-ui-with-svelte`](project-portfolio-management-ui-with-svelte) | SvelteKit 3 / Svelte 5 SPA with a BFF; calls the API | `pnpm install && pnpm dev` (http://localhost:5173) | `pnpm run check`, `npx vitest run`, `npx playwright test` |
| [`project-portfolio-management-mobile-app-with-swift`](project-portfolio-management-mobile-app-with-swift) | iOS and iPadOS app (Swift 6, SwiftUI, 0.1.0 unreleased) | Xcode 27 (after `scripts/fetch-lily.sh`) | `cd PortfolioKit && swift test` |
| [`project-portfolio-management-mobile-app-with-kotlin`](project-portfolio-management-mobile-app-with-kotlin) | Android app (Kotlin, Jetpack Compose, 0.1.0 unreleased) | Android Studio / Gradle (after `scripts/fetch-lily.sh`) | `./gradlew assembleDebug test lint` |
| [`project-portfolio-management.github.io`](project-portfolio-management.github.io) | Public docs site (static SvelteKit, GitHub Pages) | `pnpm install && pnpm dev` | `pnpm run check`, `pnpm run test:unit`, `pnpm run build`, `npx playwright test` |

The Rust toolchain is pinned in [`rust-toolchain.toml`](rust-toolchain.toml)
(1.100.1). The UI needs Node 26 and pnpm; its e2e tests stub the backend, so
they do not need the service. Run `pkill -f 'vite preview'` before
`npx playwright test` if an earlier preview server may still be running.

## Run the API from a fresh clone

`compose.yaml` at the repository root runs the API with its database; it
builds from `project-portfolio-management-service-with-rust/Containerfile` with the
repository root as the build context (rootless Podman, `FROM scratch` runtime;
see [`spec/containerization-with-podman/index.md`](spec/containerization-with-podman/index.md)).

```sh
# Secure by default: login enforcement is ON, so the API needs the public keys
# of whatever issues your tokens (see the header of compose.yaml).
# Keep the three secrets and the name (a .env file beside compose.yaml): every later command needs them.
POSTGRES_PASSWORD=change-me PPM_REDIS_PASSWORD="$(openssl rand -hex 32)" PPM_CURSOR_KEY="$(openssl rand -hex 32)" PPM_DEPLOYMENT_ID=acme-example \
PPM_PASETO_KEYS_URL=https://auth.example.com/.well-known/paseto-keys \
  podman compose up -d --build --wait
curl -fsS http://localhost:1241/_health/ready

# Throwaway, UNSAFE (login off), for poking with curl on your own machine:
POSTGRES_PASSWORD=x PPM_REDIS_PASSWORD=x PPM_CURSOR_KEY="$(openssl rand -hex 32)" PPM_DEPLOYMENT_ID=try-out \
  podman compose --profile dev-insecure up -d --build --wait postgres migrate api-dev-insecure
```

Without a key set the service refuses to start, and it refuses to start in
`production` with login off. Continuous integration (`.github/workflows/ci.yml`)
builds and tests the service, matcher, web UI, documentation site and containers
on pushes to `main` and pull requests (mobile apps run in `.github/workflows/mobile.yml`
when mobile paths change, and weekly chaos, fuzz and full-mutation jobs run on
schedule); releases are cut by pushing a `vX.Y.Z` tag (`.github/workflows/release.yml`).

## Works on its own

This repository builds, runs and is tested **without** the contact-relationship (CRM) or workforce-planning (WPM)
repositories: nothing here depends on their code, and CI builds it from a fresh clone. The bridges are opt-in. Until you set
`PROJECT_PORTFOLIO_MANAGEMENT_WORKER_SERVICE_URL` and link a skill pool, the capacity views say `unknown` where WPM's supply
would be, and nothing is sent anywhere. A bridge carries references and counts, never a record, and always under the caller's own
token. Walk-through: [operations/wpm-bridge.md](operations/wpm-bridge.md).

## Where things live

- [`spec/`](spec) is the entity-wide specification (start at
  [`spec/index.md`](spec/index.md)). Each subproject also has its own `spec/`
  for its internals; the entity spec wins on the cross-subproject contract.
- [`agents/`](agents) holds shared guidance for AI agents (start at
  [`agents/index.md`](agents/index.md)); each subproject has an `AGENTS.md`.
- [`tasks.md`](tasks.md) is the backlog of record for the idea-driven items
  (`LT-`, `RM-`, `PL-`, `SC-`, `KO-`, `MS-`, `CR-`, `PJ-`, all ticked, each
  saying what is "Not built"; and the open `DP-`, `EX-`, `HD-` and `CC-`
  items added 2026-10-09).
- [`plan.md`](plan.md) is the research and decision history behind those
  items (ten passes, §1 to §56).
- [`LICENSES/`](LICENSES) holds the licence texts (see [Licence](#licence)).
- [`skills/`](skills) holds the [user skill](skills/project-portfolio-management-skill/SKILL.md)
  and [maintainer skill](skills/project-portfolio-management-maintainer-skill/SKILL.md)
  (older repo-contributor notes: [`project-portfolio-management-skill/`](project-portfolio-management-skill)).

See [`index.md`](index.md) for a link map.

## About the project

[Install](INSTALL.md) · [Contributing](CONTRIBUTING.md) · [Governance](GOVERNANCE.md) ·
[Maintainers](MAINTAINERS.md) · [Security](SECURITY.md) · [Changelog](CHANGELOG.md) ·
[News](NEWS.md) · [Comparisons](COMPARISONS.md) · [Benchmarks](BENCHMARKS.md) ·
[Request for comments](RFC.md) · [AI statement](AI_STATEMENT.md) · [How to cite](CITATION.cff)

## Licence

Licence is any of these, or contact us for custom licence options. [`LICENSE.md`](LICENSE.md) explains the choice.

* [MIT](https://opensource.org/license/mit) ([SPDX: MIT](https://spdx.org/licenses/MIT.html)), text in [`LICENSES/mit/index.md`](LICENSES/mit/index.md)
* [Apache License 2.0](https://www.apache.org/licenses/LICENSE-2.0) ([SPDX: Apache-2.0](https://spdx.org/licenses/Apache-2.0.html)), text in [`LICENSES/apache-2.0/index.md`](LICENSES/apache-2.0/index.md)
* [GNU General Public License v2.0](https://www.gnu.org/licenses/old-licenses/gpl-2.0-standalone.html) ([SPDX: GPL-2.0-only](https://spdx.org/licenses/GPL-2.0-only.html)), text in [`LICENSES/gpl-2.0-only/index.md`](LICENSES/gpl-2.0-only/index.md)
* [GNU General Public License v3.0](https://www.gnu.org/licenses/gpl-3.0-standalone.html) ([SPDX: GPL-3.0-only](https://spdx.org/licenses/GPL-3.0-only.html)), text in [`LICENSES/gpl-3.0-only/index.md`](LICENSES/gpl-3.0-only/index.md)
* [BSD 3-Clause License](https://opensource.org/license/bsd-3-clause) ([SPDX: BSD-3-Clause](https://spdx.org/licenses/BSD-3-Clause.html)), text in [`LICENSES/bsd-3-clause/index.md`](LICENSES/bsd-3-clause/index.md)
* [UK Open Government Licence v3.0](https://www.nationalarchives.gov.uk/doc/open-government-licence/version/3/) ([SPDX: OGL-UK-3.0](https://spdx.org/licenses/OGL-UK-3.0.html)), text in [`LICENSES/ogl-uk-3.0/index.md`](LICENSES/ogl-uk-3.0/index.md)
* [Creative Commons Attribution Share Alike 4.0 International](https://creativecommons.org/licenses/by-sa/4.0/) ([SPDX: CC-BY-SA-4.0](https://spdx.org/licenses/CC-BY-SA-4.0.html)), text in [`LICENSES/cc-by-sa-4.0/index.md`](LICENSES/cc-by-sa-4.0/index.md)

SPDX expression: `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only OR OGL-UK-3.0 OR CC-BY-SA-4.0`.
