# Optional Fluvio Broker Source Container (`AU-232`)

Builds a minimal `FROM scratch` OCI image containing the Fluvio broker binary (`fluvio-run`, SC and SPU) directly from
the SHA-256-verified upstream source archive (`github.com/fluvio-community/fluvio`, tag `v0.17.1`), without pulling
prebuilt broker images from Docker Hub (`spec/containerization-with-podman/index.md`).

The default service build and all required CI gates use `LoggingSink` and do **not** require Fluvio. Build this image
only when running the optional `fluvio` cargo feature against a self-hosted broker inside the Podman stack.

## Build with rootless Podman

From the repository root, reusing the shared minimal Debian 13 base:

```sh
scripts/container-build.sh --target base,fluvio
```

Or standalone:

```sh
podman build --format oci \
  -f ci/fluvio/Containerfile \
  -t localhost/fluvio:local \
  .
```

To export a portable OCI archive (for loading on an air-gapped host or pushing to a self-hosted zot registry):

```sh
scripts/container-build.sh --target base,fluvio --oci-out /tmp/oci
```

## Run with `compose.fluvio.yaml`

`project-portfolio-management-service-with-rust/compose.fluvio.yaml` defaults `PPM_FLUVIO_IMAGE` to
`localhost/fluvio:local`:

```sh
podman compose -f project-portfolio-management-service-with-rust/compose.fluvio.yaml up -d
DB_URL=postgres://postgres:postgres@127.0.0.1:5432/project_portfolio_management_test \
  PROJECT_PORTFOLIO_MANAGEMENT_FLUVIO_ENDPOINT=127.0.0.1:9103 \
  cargo test --manifest-path project-portfolio-management-service-with-rust/Cargo.toml \
  --features fluvio --test main fluvio_relay:: -- --ignored
podman compose -f project-portfolio-management-service-with-rust/compose.fluvio.yaml down -v
```

## Runtime posture

- `FROM scratch` runtime stage containing `/fluvio-run`, its `ldd`-resolved shared libraries, CA certificates, time zone
  data, sliced `dpkg` package metadata, and an embedded CycloneDX SBOM at `/usr/share/sbom/fluvio-run.cdx.json`.
- No shell, compiler, or package manager in the final image.
- Runs as explicit numeric non-root `USER 1000:1000` with `/fluvio/metadata` and `/fluvio/data` writable only via
  mounted volumes under `read_only: true`.
- Keeps `WORKDIR /` and no `ENTRYPOINT` (only `CMD ["/fluvio-run", "--help"]`) so `compose.fluvio.yaml`'s
  `command: ["./fluvio-run", "sc|spu", ...]` matches upstream invocations.

## Offline build inputs

Pass `--volume <cache>:/offline-cache:ro,Z --network=none --build-arg OFFLINE=1` after placing:

- `/offline-cache/apt-fluvio/*.deb` — Debian 13 build packages (`ca-certificates`, `cmake`, `curl`, `g++`, `gcc`,
  `libc6-dev`, `libssl-dev`, `make`, `perl`, `pkg-config`, `xz-utils`).
- `/offline-cache/dist/rust-1.101.0-<arch>-unknown-linux-gnu.tar.xz` — pinned Rust toolchain archive.
- `/offline-cache/dist/fluvio-v0.17.1.tar.gz` — upstream Fluvio source tarball (SHA-256 verified).
- `/offline-cache/fluvio-cargo-vendor/` — crates vendored from the unpacked Fluvio source via `cargo vendor --locked`
  (plus an optional `/offline-cache/fluvio-cargo-config.toml` if upstream's `Cargo.lock` pins any non-crates.io source).
