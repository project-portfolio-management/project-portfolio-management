#!/usr/bin/env bash
# Tests for scripts/ci-local.sh: target selection, cheap-first ordering,
# --smoke vs --fast plans, --changed scoping, kache env stripping, fail-fast vs keep-going,
# and clean mobile skips. Runs in a throwaway repository.
# Usage: bash scripts/test-ci-local.sh
set -euo pipefail
# Git tells a hook which repository it serves (GIT_DIR and the like), and from a linked worktree always does. Left set, the
# "throwaway repository" below would be the real one.
unset $(git rev-parse --local-env-vars)

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
root="$(cd "$here/.." && pwd)"
fail() { echo "FAIL: $*" >&2; exit 1; }

tmp="$(mktemp -d "${TMPDIR:-/tmp}/ppm-ci-local-test.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT

# 1. --list plans in the real repo (safe, executes nothing)
export PPM_CI_LOCAL_IN_SELF_TEST=1
unset PPM_CI_ONLY PPM_CI_KEEP_CACHE PPM_CI_ALLOW_SKIP PPM_SMOKE_SCRIPT_TESTS

out_smoke="$(sh "$root/scripts/ci-local.sh" --smoke --list)"
grep -q "mode=smoke targets=\[docs site matcher ui swift kotlin service\]" <<< "$out_smoke" || fail "smoke target order: $out_smoke"
grep -q "service clippy: cd project-portfolio-management-service-with-rust && cargo clippy --workspace --lib --bins" <<< "$out_smoke" || fail "smoke service clippy: $out_smoke"
if grep -q "service docs:" <<< "$out_smoke"; then fail "smoke must defer service docs: $out_smoke"; fi
if grep -q "service DB-free integration tests:" <<< "$out_smoke"; then fail "smoke must defer --test main: $out_smoke"; fi

out_fast="$(sh "$root/scripts/ci-local.sh" --fast --list)"
grep -q "mode=fast targets=\[docs site matcher ui swift kotlin service\] fail_fast=0" <<< "$out_fast" || fail "fast target plan: $out_fast"
grep -q "service docs:" <<< "$out_fast" || fail "fast must include service docs: $out_fast"
grep -q "service DB-free integration tests:" <<< "$out_fast" || fail "fast must include --test main: $out_fast"

# 2. PPM_CI_ONLY ordering and validation
out_only="$(PPM_CI_ONLY="service,docs" sh "$root/scripts/ci-local.sh" --smoke --list)"
grep -q "targets=\[docs service\]" <<< "$out_only" || fail "cheap-first order broken: $out_only"
if PPM_CI_ONLY="bogus" sh "$root/scripts/ci-local.sh" --smoke --list >/dev/null 2>&1; then
  fail "unknown target in PPM_CI_ONLY was accepted"
fi

# 3. --changed scoping and kache stripping in a throwaway repo
cd "$tmp"
git init --quiet -b main repo && cd repo
git config user.email test@example.invalid && git config user.name test
mkdir -p scripts project-portfolio-management-ui-with-svelte/src project-portfolio-management-mobile-app-with-swift/PortfolioKit
cp "$root/scripts/ci-local.sh" "$root/scripts/ci-changes.sh" scripts/
echo "hello" > README.md
git add README.md scripts && git commit --quiet -m init

# UI change only -> docs + ui (not service)
echo "export const x = 1;" > project-portfolio-management-ui-with-svelte/src/a.ts
out_changed="$(sh scripts/ci-local.sh --changed --list)"
grep -q "targets=\[docs ui\]" <<< "$out_changed" || fail "ui change targets: $out_changed"

# Mobile swift skips cleanly when Lily/swift is absent
out_swift="$(PPM_CI_ONLY=swift LILY_DESIGN_SYSTEM_DIR=/nonexistent sh scripts/ci-local.sh --smoke)"
grep -q "SKIP  swift unit tests" <<< "$out_swift" || fail "swift did not skip cleanly: $out_swift"

# kache env stripping (and CC left unset when unset; preserved when non-kache)
mkdir -p "$tmp/kache/shims" "$tmp/bin"
cat > "$tmp/bin/check_env" <<'EOF'
#!/bin/sh
echo "PATH=$PATH"
echo "RUSTC_WRAPPER=${RUSTC_WRAPPER:-__UNSET__}"
echo "CARGO_BUILD_RUSTC_WRAPPER=${CARGO_BUILD_RUSTC_WRAPPER:-__UNSET__}"
echo "CC_KNOWN_WRAPPER_CUSTOM=${CC_KNOWN_WRAPPER_CUSTOM:-__UNSET__}"
echo "CC=${CC:-__UNSET__}"
echo "CXX=${CXX:-__UNSET__}"
echo "HOST_CC=${HOST_CC:-__UNSET__}"
echo "HOST_CXX=${HOST_CXX:-__UNSET__}"
EOF
chmod +x "$tmp/bin/check_env"

# Verify strip_kache_env by testing a subshell sourcing the function or running ci-local with a fake cargo
mkdir -p "$tmp/fakebin"
cat > "$tmp/fakebin/cargo" <<'EOF'
#!/bin/sh
case "$PATH" in *kache/shims*) echo "kache/shims still in PATH" >&2; exit 1 ;; esac
# An absent variable would let Cargo fall back to build.rustc-wrapper in config.toml.
[ "${RUSTC_WRAPPER-unset}" = "" ] || { echo "expected an explicit empty RUSTC_WRAPPER" >&2; exit 1; }
[ -z "${CARGO_BUILD_RUSTC_WRAPPER:-}" ] || { echo "CARGO_BUILD_RUSTC_WRAPPER not unset" >&2; exit 1; }
[ -z "${CC_KNOWN_WRAPPER_CUSTOM:-}" ] || { echo "CC_KNOWN_WRAPPER_CUSTOM not unset" >&2; exit 1; }
[ -z "${CC:-}" ] || { echo "CC unexpectedly set: $CC" >&2; exit 1; }
[ "${CXX:-}" = "/usr/bin/clang++" ] || { echo "non-kache CXX lost: ${CXX:-}" >&2; exit 1; }
[ -z "${HOST_CC:-}" ] || { echo "kache HOST_CC not unset" >&2; exit 1; }
[ -z "${HOST_CXX:-}" ] || { echo "kache HOST_CXX not unset" >&2; exit 1; }
exit 0
EOF
chmod +x "$tmp/fakebin/cargo"

mkdir -p project-portfolio-management-matcher-with-rust/fuzz
out_kache="$(
  PATH="$tmp/kache/shims:$tmp/fakebin:$PATH" \
  RUSTC_WRAPPER=kache \
  CARGO_BUILD_RUSTC_WRAPPER=kache \
  CC_KNOWN_WRAPPER_CUSTOM=kache \
  CC=/opt/kache/cc \
  CXX=/usr/bin/clang++ \
  HOST_CC=/opt/kache/cc \
  HOST_CXX=/opt/kache/c++ \
  PPM_CI_ONLY=matcher \
  sh scripts/ci-local.sh --smoke 2>&1
)" || fail "kache strip failed: $out_kache"
grep -q "all checks passed" <<< "$out_kache" || fail "unexpected kache output: $out_kache"

# PPM_CI_KEEP_CACHE=1 keeps RUSTC_WRAPPER
cat > "$tmp/fakebin/cargo" <<'EOF'
#!/bin/sh
[ "${RUSTC_WRAPPER:-}" = "kache" ] || { echo "RUSTC_WRAPPER was stripped despite PPM_CI_KEEP_CACHE=1" >&2; exit 1; }
exit 0
EOF
chmod +x "$tmp/fakebin/cargo"
PATH="$tmp/kache/shims:$tmp/fakebin:$PATH" \
RUSTC_WRAPPER=kache \
PPM_CI_KEEP_CACHE=1 \
PPM_CI_ONLY=matcher \
sh scripts/ci-local.sh --smoke >/dev/null || fail "PPM_CI_KEEP_CACHE=1 did not preserve RUSTC_WRAPPER"

# 4. fail-fast stops on first failing step; keep-going continues
cat > "$tmp/fakebin/cargo" <<'EOF'
#!/bin/sh
echo "step_called $*" >> "$STEP_LOG"
exit 1
EOF
chmod +x "$tmp/fakebin/cargo"
export STEP_LOG="$tmp/steps.log"
: > "$STEP_LOG"
if PATH="$tmp/fakebin:$PATH" PPM_CI_ONLY=matcher sh scripts/ci-local.sh --smoke --fail-fast >/dev/null 2>&1; then
  fail "fail-fast did not fail"
fi
[ "$(wc -l < "$STEP_LOG" | tr -d ' ')" -eq 1 ] || fail "fail-fast ran more than 1 step"

: > "$STEP_LOG"
if PATH="$tmp/fakebin:$PATH" PPM_CI_ONLY=matcher sh scripts/ci-local.sh --smoke --keep-going >/dev/null 2>&1; then
  fail "keep-going did not fail"
fi
[ "$(wc -l < "$STEP_LOG" | tr -d ' ')" -gt 1 ] || fail "keep-going stopped on first step"

echo "ci-local: all tests passed"
