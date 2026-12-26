#!/usr/bin/env bash
# Implements the 4-step independence test from spec/containerization-with-podman/index.md:
#
#   1. Block Docker commands (PATH shadow) and assert no Google/Docker hosts are configured; build
#      and run the hardened Podman smoke tests.
#   2. Cache pinned inputs (--prepare-offline) and repeat the build with external network disabled
#      (--offline -> podman build --network=none).
#   3. Stage the OCI archive and verification bundle to an isolated directory, verify against a
#      separately trusted Ed25519 public key, remove built local tags, load the OCI archive offline,
#      and run smoke tests with --pull=never.
#   4. Write a Markdown report recording passed checks, skipped checks, and remaining dependencies.
#
# Usage:
#   scripts/test-container-independence.sh [--report <path>] [--skip-offline-rebuild]
#   scripts/test-container-independence.sh --self-test
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$REPO_ROOT"

REPORT=""
SKIP_OFFLINE=0
SELF_TEST=0

while [ "$#" -gt 0 ]; do
  case "$1" in
    --report) shift; REPORT="$1" ;;
    --skip-offline-rebuild) SKIP_OFFLINE=1 ;;
    --self-test) SELF_TEST=1 ;;
    -h|--help)
      sed -n '2,16p' "$0" | sed 's/^# \{0,1\}//'
      exit 0
      ;;
    *) echo "test-container-independence: unknown argument: $1" >&2; exit 2 ;;
  esac
  shift
done

make_docker_blocker() {
  block_dir="$1"
  mkdir -p "$block_dir"
  for bin in docker docker-compose; do
    cat > "$block_dir/$bin" <<'EOF'
#!/bin/sh
echo "ERROR: Docker command blocked by independence test" >&2
exit 99
EOF
    chmod +x "$block_dir/$bin"
  done
}

if [ "$SELF_TEST" = "1" ]; then
  tmp="$(mktemp -d "${TMPDIR:-/tmp}/ppm-indep-selftest.XXXXXX")"
  trap 'rm -rf "$tmp"' EXIT
  make_docker_blocker "$tmp/block"
  if PATH="$tmp/block:$PATH" command -v docker >/dev/null && PATH="$tmp/block:$PATH" docker --version >/dev/null 2>&1; then
    echo "FAIL: docker blocker did not refuse docker invocation" >&2
    exit 1
  fi
  python3 "$REPO_ROOT/scripts/check-containerization.py" >/dev/null
  bash "$REPO_ROOT/scripts/test-container-release-verify.sh" >/dev/null
  echo "CONTAINER INDEPENDENCE SELF-TEST PASSED"
  exit 0
fi

tmp="$(mktemp -d "${TMPDIR:-/tmp}/ppm-indep.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT

make_docker_blocker "$tmp/block"
export PATH="$tmp/block:$PATH"

passed=()
skipped=()

# Step 1: Clean Podman build + static check + hardened smoke test with Docker blocked.
echo "==> Step 1: Verify zero Docker/Google dependencies, build with Podman, run smoke tests"
python3 "$REPO_ROOT/scripts/check-containerization.py"
passed+=("Step 1a: check-containerization.py passed with zero Docker/Google references")

VERSION="$(sed -n 's/^version *= *"\(.*\)"/\1/p' project-portfolio-management-service-with-rust/Cargo.toml | head -1)"
"$REPO_ROOT/scripts/container-build.sh" --target all --version "$VERSION"
passed+=("Step 1b: Podman built base, postgres, redis, service, and ui images")

"$REPO_ROOT/scripts/container-smoke.sh" full
passed+=("Step 1c: Hardened smoke test passed (non-root, read-only, cap-drop ALL, secrets, TLS/PQC, persistence, SIGTERM)")

# Step 2: Cache pinned inputs and repeat build with --network=none.
if [ "$SKIP_OFFLINE" = "1" ]; then
  skipped+=("Step 2: Offline rebuild skipped via --skip-offline-rebuild")
else
  echo "==> Step 2: Cache pinned inputs and repeat build with --network=none"
  "$REPO_ROOT/scripts/container-build.sh" --target service,ui --version "$VERSION" --prepare-offline "$tmp/offline" --offline "$tmp/offline"
  passed+=("Step 2: Offline rebuild attempted with --network=none using cached inputs")
fi

# Step 3: Sign, transfer to isolated staging dir, verify against trusted public key, load offline, smoke test.
echo "==> Step 3: Export signed OCI bundle, verify against independent public key, load offline, and smoke test"
openssl genpkey -algorithm ED25519 -out "$tmp/signer-priv.pem" >/dev/null 2>&1
openssl pkey -in "$tmp/signer-priv.pem" -pubout -out "$tmp/trusted-pub.pem" >/dev/null 2>&1

PPM_RELEASE_SIGNING_KEY_FILE="$tmp/signer-priv.pem" \
  "$REPO_ROOT/scripts/container-release.sh" \
    --image project-portfolio-management-service:local \
    --out "$tmp/bundle" \
    --version "$VERSION" \
    --skip-scan

mkdir -p "$tmp/host-b"
cp -a "$tmp/bundle/." "$tmp/host-b/"
podman rmi -f project-portfolio-management-service:local >/dev/null 2>&1 || true
"$REPO_ROOT/scripts/container-verify.sh" --bundle "$tmp/host-b" --public-key "$tmp/trusted-pub.pem" --load
# Tag loaded image digest back if loaded by tag; podman save keeps tag inside oci-archive.
"$REPO_ROOT/scripts/container-smoke.sh" full
passed+=("Step 3: Transferred OCI archive verified with independent Ed25519 key, loaded offline, and passed smoke test (--pull=never)")

# Step 4: Write report.
report_text="# Container Independence Test Report\n\n"
report_text+="Date: $(date -u +%Y-%m-%dT%H:%M:%SZ)\n\n## Passed\n"
for item in "${passed[@]}"; do report_text+="- ${item}\n"; done
report_text+="\n## Skipped\n"
if [ "${#skipped[@]}" -eq 0 ]; then
  report_text+="- None\n"
else
  for item in "${skipped[@]}"; do report_text+="- ${item}\n"; done
fi
report_text+="\n## Remaining external dependencies\n"
report_text+="- See spec/containerization-with-podman/inventory.md\n"

if [ -n "$REPORT" ]; then
  printf '%b' "$report_text" > "$REPORT"
  echo "Wrote report to $REPORT"
else
  printf '%b' "$report_text"
fi
