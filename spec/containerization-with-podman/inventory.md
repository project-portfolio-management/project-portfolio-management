# Container Supply-Chain Inventory and Independence Record

This document inventories every external container image, build stage, test service, CI helper, tool download, package
mirror, vulnerability database, signing mechanism, and identity provider used under
[`index.md`](index.md), explains how to replace each one, documents runtime permissions beyond the defaults, and
records the results of the four-step independence test.

## External images and bootstrap stages

Every external image is fully qualified and pinned by SHA-256 digest with its human-readable version recorded beside
the digest (`scripts/check-actions-pinned.py`, `scripts/check-containerization.py`, `scripts/update-image-digests.py`).

| Component | Reference | Version | Purpose | Replacement |
| --- | --- | --- | --- | --- |
| Debian bootstrap stage | `registry.fedoraproject.org/fedora:43@sha256:540a478fc25d266a6c63f13050b6dfd6232e9937c8af9025e7eb3c4e6e7d8a51` | Fedora 43 | Fallback `debootstrap` execution environment verified by `debian-archive-keyring` (macOS / hosts without `mmdebstrap`) | Run `ci/debian-base/build.sh` on a Linux host with `mmdebstrap` installed (zero registry pulls), or mirror Fedora into zot |
| Shared base image | `localhost/ppm-debian-base:local` | Debian 13 (`trixie`) | Local base built from signed Debian packages (`ci/debian-base/`) | Rebuild with `DEBIAN_MIRROR=... ci/debian-base/build.sh` |
| Service runtime | `FROM scratch` | `project-portfolio-management` | Minimal shell-free API server (`USER 1000:1000`) | Built from source via `project-portfolio-management-service-with-rust/Containerfile` |
| UI runtime | `FROM scratch` | `project-portfolio-management-ui` | Minimal shell-free SvelteKit server (`USER 1000:1000`) | Built from source via `project-portfolio-management-ui-with-svelte/Containerfile` |
| PostgreSQL 19 | `project-portfolio-management-postgres:local` | PostgreSQL 19 (PGDG) | Production TLS DB (`ci/postgres-tls/Containerfile`, `USER 70:70`) and test DB | Mirror `apt.postgresql.org` or point `DB_URL_FILE` at an external PostgreSQL 19 instance |
| PL/pgSQL checker DB | `ppm-pg-plpgsql-check:local` | PostgreSQL 19 + `plpgsql_check` 2.12.1 | Test-only CI database (`ci/postgres-plpgsql-check/Containerfile`) | Mirror the `github.com/okbob/plpgsql_check` tarball |
| Redis 8 cache | `project-portfolio-management-redis:local` | Redis 8 (Debian 13) | Cache and optional UI session store (`ci/redis/Containerfile`, `USER 999:999`) | Point `PROJECT_PORTFOLIO_MANAGEMENT_REDIS_URL_FILE` / `REDIS_URL_FILE` at any Redis-compatible server (such as Valkey) |
| Fluvio broker (optional) | `localhost/fluvio:local` (`FROM scratch`) | Fluvio v0.17.1 (`fluvio-run`) | Optional self-hosted event broker built from source (`ci/fluvio/Containerfile`, `USER 1000:1000`, AU-232) | Default build uses `LoggingSink` and needs no broker; or push an approved OCI archive to zot |
| Mail server (optional) | `ghcr.io/stalwartlabs/stalwart:v1.3@sha256:387e8b7a1ff8b51356c67b7f9df2e4832d6f9015ed17237324a5d0207619028a` | Stalwart v1.3 | Optional `--profile mail` SMTP/IMAP/JMAP server | Set `SMTP_HOST`, `SMTP_PORT`, `SMTP_USER`, `SMTP_PASSWORD_FILE` to any SMTP relay |
| Prometheus (CI `docs`) | `quay.io/prometheus/prometheus:v3.7.3@sha256:49214755b6153f90a597adcbff0252cc61069f8ab69ce8411285cd4a560e8038` | Prometheus v3.7.3 | Runs `promtool` against `operations/prometheus/alerts.yml` | Mirror to zot or install `promtool` from source |
| OWASP ZAP (CI `zap`) | `ghcr.io/zaproxy/zaproxy:stable@sha256:d0fa70b1d435b883ed66ab97f8b50a5406dc75e9fbaeef80a8884293c8f9437c` | OWASP ZAP v2.17.1 | Passive baseline HTTP scan via Podman | Mirror to zot or run ZAP locally |
| Keycloak (ignored test) | `quay.io/keycloak/keycloak:26.8.3@sha256:d4b6ba7b426d96b94d4b47d631d6eaa435c86a4857785491522aec92c51bc222` | Keycloak 26.8.3 | Opt-in container tests (`tests/keycloak_*.rs`) | Mirror to zot or point at any OIDC/Keycloak test instance |

## Tool downloads, package mirrors, vulnerability databases, signing, and identity

| Category | Host | Pinned Artifact / Purpose | Owner | Replacement |
| --- | --- | --- | --- | --- |
| Debian archive | `deb.debian.org` | Signed Debian 13 (`trixie`) packages verified by `debian-archive-keyring` | Maintainer | Set `DEBIAN_MIRROR` to an internal signed Debian mirror or snapshot |
| Debian security | `security.debian.org` | Signed Debian 13 security updates | Maintainer | Set `DEBIAN_SECURITY_MIRROR` |
| PostgreSQL APT | `apt.postgresql.org` | Signed PGDG `postgresql-19` packages | Maintainer | Mirror PGDG internally and keep key verification enabled |
| PGDG signing key | `www.postgresql.org` | `ACCC4CF8.asc` (SHA-256 `0144068502a1eddd2a0280ede10ef607d1ec592ce819940991203941564e8e76`) | Maintainer | Cache locally in offline build directory |
| Rust toolchain | `static.rust-lang.org` | `rust-1.101.0-<arch>-unknown-linux-gnu.tar.xz` (SHA-256 verified in `Containerfile`) | Maintainer | Cache under `/offline-cache/dist/` (`scripts/container-build.sh --prepare-offline`) |
| Rust crates | `crates.io` | Locked dependencies in `Cargo.lock` | Maintainer | Vendor with `cargo vendor --locked` into `/offline-cache/cargo-vendor/` |
| Node.js runtime | `nodejs.org` | `node-v26.15.1-linux-<arch>.tar.xz` (SHA-256 verified in `Containerfile`) | Maintainer | Cache under `/offline-cache/dist/` |
| npm packages | `registry.npmjs.org` | Locked dependencies in `pnpm-lock.yaml` | Maintainer | Pre-fetch with `pnpm fetch` into `/offline-cache/pnpm-store/` |
| Extension / tool releases | `github.com` | `plpgsql_check` v2.12.1, `fluvio` v0.17.1 source tarball (`ci/fluvio/Containerfile`), Anchore `grype` v0.124.0, Anchore `syft` v1.58.0 (all SHA-256 verified) | Maintainer | Mirror binaries/tarballs and point `PATH` or `PPM_TOOL_CACHE` / `/offline-cache/dist` to them |
| Fluvio CLI (opt-in) | `hub.infinyon.cloud` | `fluvio` v0.17.1 installer used only in optional `Containerfile.fluvio-cli` | Maintainer | Pre-install `fluvio` CLI from source or mirror |
| OCI registry | `ghcr.io` | Default release registry (replaceable via `OCI_REGISTRY`) | Maintainer | Self-hosted **zot** ([`operations/oci-registry-with-zot.md`](../../operations/oci-registry-with-zot.md)) |
| Vulnerability DB | Anchore Grype DB (`grype`) | Vulnerability feed queried by `scripts/scan-vulnerabilities.py` (no Google / OSV-Scanner) | Maintainer | Host an internal Grype DB mirror via `GRYPE_DB_UPDATE_URL` |
| Release signing | Local OpenSSL Ed25519 | Independent keypair (`PPM_RELEASE_SIGNING_KEY_FILE`) signing `release-manifest.json` | Maintainer | Keep private key offline / in maintainer-controlled HSM or CI secret; distribute public key out-of-band |
| Identity provider | Operator-configured | PASETO Ed25519 keys, any OIDC issuer, or Keycloak | Deployer | Replace via `PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS_FILE`, `OIDC_ISSUER`, or `KEYCLOAK_*` |

## Upstream Docker / Google dependencies (flagged)

1. **Fluvio broker image (`project-portfolio-management-service-with-rust/compose.fluvio.yaml`):**
   Upstream InfinyOn publishes prebuilt `fluvio` broker container images on Docker Hub only (`infinyon/fluvio`).
   `compose.fluvio.yaml` no longer pulls from Docker Hub; it defaults to `PPM_FLUVIO_IMAGE=localhost/fluvio:local`.
   **Workaround:** build the `FROM scratch` broker image from the SHA-256-verified upstream source archive via
   `ci/fluvio/Containerfile` (`scripts/container-build.sh --target base,fluvio`, AU-232) or push an approved OCI archive
   into a self-hosted registry (such as zot). The default service build and all required CI gates run with `LoggingSink`
   and do not need Fluvio.
2. **Android mobile app Gradle repositories (`project-portfolio-management-mobile-app-with-kotlin/settings.gradle.kts`):**
   The Kotlin/Jetpack Compose Android app (outside container builds and outside the release tag) resolves AndroidX/Compose
   artifacts from `google()` (`maven.google.com`). **Workaround:** mirror required Maven artifacts internally or use
   Android Studio's offline Gradle cache; this does not affect container builds, the service, matcher, or UI.
3. **Playwright Chromium browser downloads (CI `ui`, `ui-locales`, `ui-real`, `site`):**
   `pnpm exec playwright install --with-deps chromium` downloads a Playwright-built Chromium archive (not a Google
   account or Google Cloud service). **Workaround:** cache `~/.cache/ms-playwright` internally or point `PLAYWRIGHT_BROWSERS_PATH`
   at a pre-populated mirror, or run tests against Firefox/WebKit packaged by the OS distribution.
4. **GitHub Actions runner host (`github.com`):**
   Workflows live in `.github/workflows/*.yml`, but every container build, smoke test, vulnerability scan, signing step,
   and verification step is encapsulated in `scripts/*.sh` and `scripts/*.py` so Codefloe/Forgejo, GitLab CI, Buildbot,
   or a local workstation can run the exact same commands.

## Runtime permissions beyond defaults

| Workload | User | Rootfs | Caps | No-new-privs | Extra permissions |
| --- | --- | --- | --- | --- | --- |
| `api`, `migrate`, `api-demo`, `migrate-demo`, `api-dev-insecure` | `1000:1000` | read-only | `ALL` dropped | yes | Writable `/tmp` tmpfs + `/app/data/artifacts` and `/app/data/search-index` volumes |
| `ui`, `ui-demo`, `seed-demo` | `1000:1000` | read-only | `ALL` dropped | yes | Writable `/tmp` tmpfs |
| `postgres`, `postgres-demo`, `compose.test.yaml` postgres | `70:70` | read-only | `ALL` dropped | yes | Writable `/tmp` tmpfs + `/var/lib/postgresql` volume/tmpfs |
| `redis`, `redis-demo`, `compose.test.yaml` redis | `999:999` | read-only | `ALL` dropped | yes | Writable `/tmp` tmpfs |
| `mail` (optional Stalwart) | `1000:1000` | read-only | `ALL` dropped | yes | Writable `/tmp` tmpfs + `/etc/stalwart` and `/var/lib/stalwart` volumes |
| `sc`, `spu` (optional Fluvio in `compose.fluvio.yaml`) | `1000:1000` | read-only | `ALL` dropped | yes | Writable `/tmp` tmpfs + `/fluvio/metadata` and `/fluvio/data` volumes |
| `operations/exit.md` one-shot export | `0:0` (rootless UID mapping) | read-only | `ALL` dropped | yes | Used solely so files written to a host bind mount belong to the invoking host user under rootless Podman |

## Independence test results

Run `scripts/test-container-independence.sh` to repeat all four steps. Results recorded from the run on 2026-12-25 on
`arm64` macOS with rootless Podman (`podman-machine-default`, `applehv`):

- **Image sizes (`--format oci`, `linux/arm64`):** `project-portfolio-management-service:local` (`FROM scratch`)
  90.2 MB (31 MB `.oci.tar`); `project-portfolio-management-ui:local` (`FROM scratch`) 485 MB (143 MB `.oci.tar`);
  `ppm-debian-base:local` 152 MB; `project-portfolio-management-redis:local` 258 MB;
  `project-portfolio-management-postgres:local` 592 MB.
- **Vulnerability and coverage scans (Anchore Syft v1.58.0 + Grype v0.124.0, no Google / OSV-Scanner):** 0 blocking
  findings across all four lockfiles (`project-portfolio-management-service-with-rust/Cargo.lock`: 696 `rust-crate`;
  `project-portfolio-management-matcher-with-rust/Cargo.lock`: 116 `rust-crate`;
  `project-portfolio-management-ui-with-svelte/pnpm-lock.yaml`: 302 `npm`;
  `project-portfolio-management.github.io/pnpm-lock.yaml`: 113 `npm`) and both `FROM scratch` OCI archives
  (`service`: 411 packages cataloged across `deb` and `rust-crate`; `ui`: 310 packages cataloged across `deb` and `npm`).
- **Four-step independence test (`scripts/test-container-independence.sh`):** **PASSED** (0 skipped):
  - Step 1: Docker blocked on `PATH`, `scripts/check-containerization.py` passed, Podman built all five images, and
    `scripts/container-smoke.sh full` passed (read-only rootfs, `cap-drop=ALL`, empty `EffectiveCaps`,
    `no-new-privileges`, numeric non-root UID:GID, `pids_limit`, zero secrets in `Config.Env`/`Config.Cmd`,
    `/_health/{live,ready,startup}`, built-in `health --ready` inside `FROM scratch`, UI CSP `frame-ancestors`,
    anonymous `401` on API and UI proxy, PostgreSQL 19 TLS 1.3 with post-quantum hybrid `X25519MLKEM768` and zero
    plaintext connections, Redis unauthenticated `PING` refusal, deployment identity check, and artifact volume
    persistence across graceful `SIGTERM` exit 0).
  - Step 2: Both `service` and `ui` rebuilt completely offline (`podman build --network=none`) from cached Debian
    packages, SHA-256-verified Rust/Node tarballs, vendored crates, pnpm CLI, pnpm metadata cache, and pnpm store.
  - Step 3: Ed25519-signed OCI release bundle transferred to an isolated staging directory, local `service` tag
    deleted, verified against the independent Ed25519 public key, loaded offline, and passed
    `scripts/container-smoke.sh full` with `--pull=never` (PostgreSQL TLS 1.3 `5|0`, `X25519MLKEM768`).
  - Step 4: Markdown report written with no skipped checks.
- **Not verified here:** `linux/amd64` native build/smoke (local host is `arm64`), GitHub Actions runner execution of
  the updated workflows, and a production maintainer-controlled signing key stored in CI secrets
  (`PPM_RELEASE_SIGNING_KEY`).

### Disposable CI databases (AU-246)

Both PostgreSQL helpers use a fresh anonymous volume at `/var/lib/postgresql` and remove it with the container.
The root filesystem stays read-only, the process runs as 70:70 and readiness waits for the final TCP listener.
Run `sh scripts/test-ci-service.sh` to check both databases and cleanup on a Podman host.
