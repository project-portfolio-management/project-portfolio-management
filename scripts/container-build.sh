#!/bin/sh
# Build the repository's OCI container images with rootless Podman (no Docker, no registry credentials).
#
# Usage:
#   scripts/container-build.sh [--target all|base|postgres|redis|service|ui|fluvio|<comma-list>]
#                              [--version X.Y.Z] [--revision SHA] [--arch amd64|arm64]
#                              [--prepare-offline DIR] [--offline DIR] [--oci-out DIR]
#   (`all` builds base, postgres, redis, service, ui; `fluvio` is opt-in, AU-232)
#
# Environment:
#   BASE_TAG   Tag for the shared minimal Debian 13 base (default: localhost/ppm-debian-base:local)
set -eu

REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$REPO_ROOT"

TARGETS="all"
VERSION=""
REVISION="$(git rev-parse HEAD 2>/dev/null || echo "")"
ARCH=""
PREPARE_OFFLINE=""
OFFLINE_DIR=""
OCI_OUT=""
BASE_TAG="${BASE_TAG:-localhost/ppm-debian-base:local}"

while [ "$#" -gt 0 ]; do
  case "$1" in
    --target) shift; TARGETS="$1" ;;
    --version) shift; VERSION="$1" ;;
    --revision) shift; REVISION="$1" ;;
    --arch) shift; ARCH="$1" ;;
    --prepare-offline) shift; PREPARE_OFFLINE="$1" ;;
    --offline) shift; OFFLINE_DIR="$1" ;;
    --oci-out) shift; OCI_OUT="$1" ;;
    -h|--help)
      sed -n '2,11p' "$0" | sed 's/^# \{0,1\}//'
      exit 0
      ;;
    *)
      echo "container-build: unknown option: $1" >&2
      exit 2
      ;;
  esac
  shift
done

command -v podman >/dev/null 2>&1 || { echo "container-build: podman is required" >&2; exit 1; }

if [ "$TARGETS" = "all" ]; then
  TARGET_LIST="base postgres redis service ui"
else
  TARGET_LIST="$(printf '%s' "$TARGETS" | tr ',' ' ')"
fi

ARCH_ARGS=""
if [ -n "$ARCH" ]; then
  ARCH_ARGS="--arch $ARCH"
fi

prepare_offline_cache() {
  cache_abs="$(mkdir -p "$PREPARE_OFFLINE" && cd "$PREPARE_OFFLINE" && pwd)"
  echo "Preparing offline cache in $cache_abs ..."
  mkdir -p "$cache_abs/dist" "$cache_abs/cargo-vendor" "$cache_abs/pnpm-store" "$cache_abs/pnpm-cli" \
           "$cache_abs/apt-service" "$cache_abs/apt-ui" "$cache_abs/apt-postgres" "$cache_abs/apt-redis"

  host_arch="$(podman info --format '{{.Host.Arch}}')"
  case "$host_arch" in
    amd64|x86_64)
      rust_target="x86_64-unknown-linux-gnu"
      rust_sha="1ca5a637c974ee38f38baf6d2bc697d87dc9c221579982d00b44a179f67a8858"
      node_arch="x64"
      node_sha="382e7f8a496c242fcfa2063d23d7904cb5b0629a6cb059e26548f047511e41ae"
      ;;
    arm64|aarch64)
      rust_target="aarch64-unknown-linux-gnu"
      rust_sha="e220bb96590b2916669dc431dda267366907fdedfc5a9e6877cf47cb70e93d17"
      node_arch="arm64"
      node_sha="47740c479c839dec174bfffccda8207540211c4d33031759fa168472f2fa6420"
      ;;
    *)
      echo "container-build: unsupported arch for offline cache: $host_arch" >&2
      exit 1
      ;;
  esac

  rust_tar="rust-1.101.0-${rust_target}.tar.xz"
  if [ ! -f "$cache_abs/dist/$rust_tar" ]; then
    curl -fsSL -o "$cache_abs/dist/$rust_tar" "https://static.rust-lang.org/dist/$rust_tar"
  fi
  echo "$rust_sha  $cache_abs/dist/$rust_tar" | sha256sum -c - || echo "$rust_sha  $cache_abs/dist/$rust_tar" | shasum -a 256 -c -

  node_tar="node-v26.15.1-linux-${node_arch}.tar.xz"
  if [ ! -f "$cache_abs/dist/$node_tar" ]; then
    curl -fsSL -o "$cache_abs/dist/$node_tar" "https://nodejs.org/dist/v26.15.1/$node_tar"
  fi
  echo "$node_sha  $cache_abs/dist/$node_tar" | sha256sum -c - || echo "$node_sha  $cache_abs/dist/$node_tar" | shasum -a 256 -c -

  if [ -z "$(ls -A "$cache_abs/cargo-vendor" 2>/dev/null || true)" ]; then
    (cd project-portfolio-management-service-with-rust && cargo vendor --locked "$cache_abs/cargo-vendor" >/dev/null)
  fi

  if ! podman image exists "$BASE_TAG"; then
    "$REPO_ROOT/ci/debian-base/build.sh" --tag "$BASE_TAG"
  fi

  podman run --rm \
    --user 0:0 \
    -e "NODE_TAR=$node_tar" \
    -v "$cache_abs:/cache:Z" \
    -v "$REPO_ROOT/project-portfolio-management-ui-with-svelte:/ui-src:ro,Z" \
    "$BASE_TAG" \
    /bin/sh -ceu '
      mkdir -p /tmp/apt-service/partial /tmp/apt-ui/partial /cache/apt-service /cache/apt-ui /cache/pnpm-cli /cache/pnpm-store
      apt-get update
      rm -f /cache/apt-service/*.deb
      DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends --download-only \
        -o Dir::Cache::archives=/tmp/apt-service \
        ca-certificates curl gcc libc6-dev make perl pkg-config xz-utils
      cp /tmp/apt-service/*.deb /cache/apt-service/
      ls /cache/apt-service/*.deb >/dev/null

      rm -f /cache/apt-ui/*.deb
      DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends --download-only \
        -o Dir::Cache::archives=/tmp/apt-ui \
        ca-certificates curl libatomic1 xz-utils
      cp /tmp/apt-ui/*.deb /cache/apt-ui/
      ls /cache/apt-ui/*.deb >/dev/null

      dpkg -i /cache/apt-ui/*.deb || dpkg --configure -a
      tar -xJf "/cache/dist/${NODE_TAR}" -C /usr/local --strip-components=1
      pm="$(node -p "require(\"/ui-src/package.json\").packageManager")"
      mkdir -p /tmp/pnpm-prefix /tmp/ui-fetch
      npm install --prefix /tmp/pnpm-prefix "$pm"
      rm -rf /cache/pnpm-cli/*
      cp -a /tmp/pnpm-prefix/node_modules/. /cache/pnpm-cli/
      cp /ui-src/package.json /ui-src/pnpm-lock.yaml /ui-src/pnpm-workspace.yaml /ui-src/.npmrc /tmp/ui-fetch/
      cd /tmp/ui-fetch
      mkdir -p /cache/pnpm-cache /cache/pnpm-store
      XDG_CACHE_HOME=/cache/pnpm-cache \
        /tmp/pnpm-prefix/node_modules/.bin/pnpm install --frozen-lockfile --ignore-scripts --store-dir /cache/pnpm-store
    '

  echo "Offline dist, apt-service, apt-ui, cargo-vendor, pnpm-cli, and pnpm-store cached in $cache_abs"
}

if [ -n "$PREPARE_OFFLINE" ]; then
  prepare_offline_cache
fi

OFFLINE_ARGS=""
if [ -n "$OFFLINE_DIR" ]; then
  [ -d "$OFFLINE_DIR" ] || { echo "container-build: offline cache directory does not exist: $OFFLINE_DIR" >&2; exit 1; }
  OFFLINE_ABS="$(cd "$OFFLINE_DIR" && pwd)"
  OFFLINE_ARGS="--network=none --volume ${OFFLINE_ABS}:/offline-cache:ro,Z --build-arg OFFLINE=1"
fi

build_one() {
  target="$1"
  case "$target" in
    base)
      if [ -n "$OFFLINE_DIR" ]; then
        podman image exists "$BASE_TAG" || { echo "container-build: --offline requires prebuilt $BASE_TAG" >&2; exit 1; }
        echo "Reusing prebuilt base image $BASE_TAG (offline)"
      else
        "$REPO_ROOT/ci/debian-base/build.sh" --tag "$BASE_TAG"
        "$REPO_ROOT/ci/debian-base/test.sh" "$BASE_TAG"
      fi
      ;;
    postgres)
      # shellcheck disable=SC2086
      podman build --format oci $ARCH_ARGS $OFFLINE_ARGS \
        --build-arg "BASE_IMAGE=$BASE_TAG" \
        -t project-portfolio-management-postgres:local \
        -f ci/postgres-tls/Containerfile \
        .
      ;;
    redis)
      # shellcheck disable=SC2086
      podman build --format oci $ARCH_ARGS $OFFLINE_ARGS \
        --build-arg "BASE_IMAGE=$BASE_TAG" \
        -t project-portfolio-management-redis:local \
        -f ci/redis/Containerfile \
        .
      ;;
    service)
      # shellcheck disable=SC2086
      podman build --format oci $ARCH_ARGS $OFFLINE_ARGS \
        --build-arg "BASE_IMAGE=$BASE_TAG" \
        --build-arg "VERSION=$VERSION" \
        --build-arg "REVISION=$REVISION" \
        -t project-portfolio-management-service:local \
        -f project-portfolio-management-service-with-rust/Containerfile \
        .
      if [ -n "$OCI_OUT" ]; then
        mkdir -p "$OCI_OUT"
        podman save --format oci-archive \
          -o "$OCI_OUT/project-portfolio-management-service.oci.tar" \
          project-portfolio-management-service:local
      fi
      ;;
    ui)
      # shellcheck disable=SC2086
      podman build --format oci $ARCH_ARGS $OFFLINE_ARGS \
        --build-arg "BASE_IMAGE=$BASE_TAG" \
        -t project-portfolio-management-ui:local \
        -f project-portfolio-management-ui-with-svelte/Containerfile \
        .
      if [ -n "$OCI_OUT" ]; then
        mkdir -p "$OCI_OUT"
        podman save --format oci-archive \
          -o "$OCI_OUT/project-portfolio-management-ui.oci.tar" \
          project-portfolio-management-ui:local
      fi
      ;;
    fluvio)
      # Opt-in Fluvio broker built from verified upstream source (AU-232; excluded from `all`).
      # shellcheck disable=SC2086
      podman build --format oci $ARCH_ARGS $OFFLINE_ARGS \
        --build-arg "BASE_IMAGE=$BASE_TAG" \
        -t localhost/fluvio:local \
        -f ci/fluvio/Containerfile \
        .
      if [ -n "$OCI_OUT" ]; then
        mkdir -p "$OCI_OUT"
        podman save --format oci-archive \
          -o "$OCI_OUT/fluvio.oci.tar" \
          localhost/fluvio:local
      fi
      ;;
    *)
      echo "container-build: unknown target: $target" >&2
      exit 2
      ;;
  esac
}

for t in $TARGET_LIST; do
  build_one "$t"
done

echo "container-build: completed [$TARGET_LIST]"
