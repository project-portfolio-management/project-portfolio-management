#!/bin/sh
# Local-first CI runner: cheap-first, fail-fast smoke checks or fuller fast checks.
#
# Usage:
#   scripts/ci-local.sh [--smoke | --fast] [--changed [base]] [--list] [--fail-fast | --keep-going]
#
# Environment:
#   PPM_CI_ONLY            Comma/space-separated targets (service matcher ui site swift kotlin docs)
#   PPM_CI_KEEP_CACHE=1    Keep kache/shims and RUSTC_WRAPPER/CC wrapper variables
#   PPM_CI_ALLOW_SKIP=1    Allow skipping UI checks when node_modules is absent
#   PPM_SMOKE_SCRIPT_TESTS=1  Run script test suites in docs even when scripts/ did not change
set -eu

mode="smoke"
changed=0
changed_base=""
changed_range=""
list_only=0
fail_fast=""

while [ "$#" -gt 0 ]; do
  case "$1" in
    --smoke) mode="smoke" ;;
    --fast) mode="fast" ;;
    --changed)
      changed=1
      if [ "$#" -gt 1 ]; then
        case "$2" in
          -*) ;;
          *)
            shift
            changed_base="$1"
            ;;
        esac
      fi
      ;;
    --base)
      shift
      [ "$#" -gt 0 ] || { echo "ci-local: --base requires an argument" >&2; exit 2; }
      changed=1
      changed_base="$1"
      ;;
    --range)
      shift
      [ "$#" -gt 0 ] || { echo "ci-local: --range requires an argument" >&2; exit 2; }
      changed=1
      changed_range="$1"
      ;;
    --list) list_only=1 ;;
    --fail-fast) fail_fast=1 ;;
    --keep-going) fail_fast=0 ;;
    -h|--help)
      sed -n '2,12p' "$0" | sed 's/^# \{0,1\}//'
      exit 0
      ;;
    *)
      echo "ci-local: unknown option: $1" >&2
      exit 2
      ;;
  esac
  shift
done

if [ -z "$fail_fast" ]; then
  if [ "$mode" = "smoke" ]; then
    fail_fast=1
  else
    fail_fast=0
  fi
fi

root="$(git rev-parse --show-toplevel)"
cd "$root"
# Not for the checks: some make a repository of their own (see scripts/pre-push.sh).
# shellcheck disable=SC2046
unset $(git rev-parse --local-env-vars)

strip_kache_env() {
  [ "${PPM_CI_KEEP_CACHE:-0}" = "1" ] && return 0
  new_path=""
  old_ifs="$IFS"
  IFS=':'
  for part in $PATH; do
    case "$part" in
      *kache/shims*) continue ;;
    esac
    new_path="${new_path:+$new_path:}$part"
  done
  IFS="$old_ifs"
  export PATH="$new_path"
  # Unsetting RUSTC_WRAPPER lets Cargo restore build.rustc-wrapper from config.toml.
  # Cached test binaries can embed CARGO_MANIFEST_DIR from a removed worktree.
  export RUSTC_WRAPPER=""
  unset CARGO_BUILD_RUSTC_WRAPPER CC_KNOWN_WRAPPER_CUSTOM
  for var in CC CXX HOST_CC HOST_CXX; do
    eval "val=\${$var:-}"
    case "$val" in
      *kache*) unset "$var" ;;
    esac
  done
}

strip_kache_env

all_targets="docs site matcher ui swift kotlin service"
selected=""
needs_script_tests="${PPM_SMOKE_SCRIPT_TESTS:-0}"
site_directly_changed=0

if [ -n "${PPM_CI_ONLY:-}" ]; then
  raw_only="$(printf '%s' "$PPM_CI_ONLY" | tr ',' ' ')"
  for t in $all_targets; do
    case " $raw_only " in
      *" $t "*) selected="${selected:+$selected }$t" ;;
    esac
  done
  for tok in $raw_only; do
    case " $all_targets " in
      *" $tok "*) ;;
      *) echo "ci-local: unknown target in PPM_CI_ONLY: $tok" >&2; exit 2 ;;
    esac
  done
  case " $selected " in
    *" site "*) site_directly_changed=1 ;;
  esac
elif [ "$changed" -eq 1 ]; then
  if [ -n "$changed_range" ]; then
    raw_changed="$(sh scripts/ci-changes.sh --local-projects --mode "$mode" --range "$changed_range")"
    if [ "$needs_script_tests" != "1" ] && [ "$(sh scripts/ci-changes.sh --needs-script-tests --mode "$mode" --range "$changed_range")" = "true" ]; then
      needs_script_tests=1
    fi
    changed_files="$(sh scripts/ci-changes.sh --list-files --range "$changed_range")"
  elif [ -n "$changed_base" ]; then
    raw_changed="$(sh scripts/ci-changes.sh --local-projects --mode "$mode" --base "$changed_base")"
    if [ "$needs_script_tests" != "1" ] && [ "$(sh scripts/ci-changes.sh --needs-script-tests --mode "$mode" --base "$changed_base")" = "true" ]; then
      needs_script_tests=1
    fi
    changed_files="$(sh scripts/ci-changes.sh --list-files --base "$changed_base")"
  else
    raw_changed="$(sh scripts/ci-changes.sh --local-projects --mode "$mode")"
    if [ "$needs_script_tests" != "1" ] && [ "$(sh scripts/ci-changes.sh --needs-script-tests --mode "$mode")" = "true" ]; then
      needs_script_tests=1
    fi
    changed_files="$(sh scripts/ci-changes.sh --list-files)"
  fi
  for t in $all_targets; do
    case " $raw_changed " in
      *" $t "*) selected="${selected:+$selected }$t" ;;
    esac
  done
  case "$changed_files" in
    *project-portfolio-management.github.io/*) site_directly_changed=1 ;;
  esac
else
  selected="$all_targets"
  site_directly_changed=1
  if [ "$mode" = "fast" ]; then
    needs_script_tests=1
  fi
fi

if [ -z "$selected" ]; then
  echo "ci-local ($mode): no matching targets; nothing to run"
  exit 0
fi

failed_count=0
failed_labels=""
step_ran=0

run_step() {
  label="$1"
  cmd="$2"
  step_ran=$((step_ran + 1))
  if [ "$list_only" -eq 1 ]; then
    printf '  plan  %s: %s\n' "$label" "$cmd"
    return 0
  fi
  out="$(mktemp "${TMPDIR:-/tmp}/ppm-ci-local.XXXXXX")"
  if sh -c "$cmd" > "$out" 2>&1; then
    printf '  ok    %s\n' "$label"
    rm -f "$out"
    return 0
  else
    rc=$?
    printf '  FAIL  %s\n' "$label"
    sed 's/^/        /' "$out" | tail -30
    rm -f "$out"
    failed_count=$((failed_count + 1))
    failed_labels="${failed_labels:+$failed_labels, }$label"
    if [ "$fail_fast" -eq 1 ]; then
      exit "$rc"
    fi
    return 0
  fi
}

skip_step() {
  label="$1"
  why="$2"
  if [ "$list_only" -eq 1 ]; then
    printf '  skip  %s (%s)\n' "$label" "$why"
  else
    printf '  SKIP  %s (%s)\n' "$label" "$why"
  fi
}

run_docs() {
  echo "ci-local: docs ($mode)"
  run_step "generated status block" "bash scripts/generate-status.sh --check"
  run_step "OpenAPI bodies" "python3 scripts/generate-openapi-bodies.py --check"
  run_step "llms.txt and llms.json" "python3 scripts/generate-llms.py --check"
  run_step "translation review exports" "python3 scripts/export-translation-review.py --check"
  run_step "site translation review exports" "python3 scripts/export-site-translation-review.py --check"
  run_step "agent guides" "python3 scripts/check-agent-guides.py"
  run_step "job timeouts" "python3 scripts/check-job-timeouts.py"
  run_step "pnpm version" "python3 scripts/check-pnpm-version.py"
  run_step "lockfiles scanned" "python3 scripts/check-lockfiles-scanned.py"
  run_step "mobile minimums" "python3 scripts/check-mobile-minimums.py"
  run_step "locale peers" "python3 scripts/check-locale-peers.py"
  run_step "runbook commands" "python3 scripts/check-runbook-commands.py"
  run_step "settings documented" "python3 scripts/check-settings-documented.py"
  run_step "containerization rules" "python3 scripts/check-containerization.py --self-test && python3 scripts/check-containerization.py"
  run_step "vulnerability scanner self-test" "python3 scripts/scan-vulnerabilities.py --self-test"
  run_step "digest updater self-test" "python3 scripts/update-image-digests.py --self-test"
  run_step "locale sitemaps" "python3 scripts/generate-locale-sitemaps.py --check"
  run_step "public identifiers" "python3 scripts/check-public-identifiers.py --self-test && python3 scripts/check-public-identifiers.py"
  run_step "relative links" "python3 scripts/check-links.py ."
  run_step "locale README.md links" '! find locales -name README.md -type f -exec sh -c '\''test -e "$(dirname "$1")/index.md" && echo "$1 is a copy, not a link to index.md"'\'' _ {} \; | grep .'
  if [ -d "project-portfolio-management.github.io" ]; then
    run_step "site content copy" "cd project-portfolio-management.github.io && node scripts/sync-content.mjs --check"
  fi
  if command -v rumdl >/dev/null 2>&1; then
    run_step "Markdown lint (rumdl)" "rumdl check ."
  else
    skip_step "Markdown lint (rumdl)" "rumdl not installed"
  fi
  if [ "$needs_script_tests" = "1" ] || [ "$mode" = "fast" ]; then
    run_step "release gate tests" "python3 scripts/test-check-release-ci.py"
    run_step "pre-push gate tests" "bash scripts/test-pre-push.sh"
    run_step "ci-changes tests" "bash scripts/test-ci-changes.sh"
    run_step "container release verification tests" "bash scripts/test-container-release-verify.sh"
    run_step "container independence self-test" "bash scripts/test-container-independence.sh --self-test"
    if [ "${PPM_CI_LOCAL_IN_SELF_TEST:-0}" != "1" ]; then
      run_step "ci-local tests" "bash scripts/test-ci-local.sh"
    fi
  fi
}

run_site() {
  site_dir="project-portfolio-management.github.io"
  [ -d "$site_dir" ] || { skip_step "site" "$site_dir absent"; return 0; }
  echo "ci-local: site ($mode)"
  run_step "site content copy" "cd $site_dir && node scripts/sync-content.mjs --check"
  if [ "$mode" = "fast" ]; then
    if [ -d "$site_dir/node_modules" ]; then
      run_step "site check" "cd $site_dir && pnpm run check"
      run_step "site unit tests" "cd $site_dir && pnpm run test:unit"
    else
      skip_step "site check/unit" "no $site_dir/node_modules"
    fi
    if [ -d "node_modules" ]; then
      run_step "syncpack lint" "pnpm exec syncpack lint"
    fi
  elif [ "$site_directly_changed" -eq 1 ] && [ -d "$site_dir/node_modules" ]; then
    run_step "site check" "cd $site_dir && pnpm run check"
  fi
}

run_matcher() {
  matcher="project-portfolio-management-matcher-with-rust"
  echo "ci-local: matcher ($mode)"
  run_step "matcher fmt" "cd $matcher && cargo fmt --check"
  run_step "matcher fuzz lockfile" "cd $matcher && { cargo metadata --locked --offline --format-version 1 --manifest-path fuzz/Cargo.toml >/dev/null 2>&1 || cargo metadata --locked --format-version 1 --manifest-path fuzz/Cargo.toml >/dev/null; }"
  if [ "$mode" = "smoke" ]; then
    run_step "matcher clippy" "cd $matcher && cargo clippy --lib --bins --all-features -- -D warnings"
    run_step "matcher lib tests" "cd $matcher && if cargo nextest --version >/dev/null 2>&1; then cargo nextest run --lib; else cargo test --lib; fi"
  else
    run_step "matcher clippy" "cd $matcher && cargo clippy --all-targets --all-features -- -D warnings"
    run_step "matcher docs" "cd $matcher && RUSTDOCFLAGS='-D warnings' cargo doc --no-deps"
    run_step "matcher tests" "cd $matcher && cargo test --locked"
    if command -v cargo-deny >/dev/null 2>&1 || cargo deny --version >/dev/null 2>&1; then
      run_step "matcher advisories (cargo deny)" "cd $matcher && cargo deny check advisories"
    fi
  fi
}

run_ui() {
  ui="project-portfolio-management-ui-with-svelte"
  echo "ci-local: ui ($mode)"
  if [ ! -d "$ui/node_modules" ]; then
    if [ "${PPM_CI_ALLOW_SKIP:-0}" = "1" ]; then
      skip_step "ui" "no $ui/node_modules"
      return 0
    fi
    run_step "ui dependencies" "echo 'missing $ui/node_modules (run pnpm install in $ui or set PPM_CI_ALLOW_SKIP=1)' >&2; exit 1"
    return 0
  fi
  run_step "UI lint" "cd $ui && pnpm run lint"
  run_step "UI check" "cd $ui && pnpm run check"
  run_step "UI unit tests" "cd $ui && pnpm exec vitest run"
  if [ "$mode" = "fast" ]; then
    run_step "UI build" "cd $ui && pnpm run build"
  fi
}

lily_dir() {
  if [ -n "${LILY_DESIGN_SYSTEM_DIR:-}" ] && [ -d "$LILY_DESIGN_SYSTEM_DIR" ]; then
    printf '%s\n' "$LILY_DESIGN_SYSTEM_DIR"
    return 0
  fi
  if [ -d "$root/vendor/lily-design-system" ]; then
    printf '%s\n' "$root/vendor/lily-design-system"
    return 0
  fi
  return 1
}

run_swift() {
  swift_dir="project-portfolio-management-mobile-app-with-swift"
  echo "ci-local: swift ($mode)"
  if ! command -v swift >/dev/null 2>&1; then
    skip_step "swift unit tests" "swift not installed"
    return 0
  fi
  if ! lily="$(lily_dir)"; then
    skip_step "swift unit tests" "Lily checkout not present (scripts/fetch-lily.sh)"
    return 0
  fi
  if [ ! -d "$lily/lily-design-system-swift" ]; then
    skip_step "swift unit tests" "lily-design-system-swift absent in $lily"
    return 0
  fi
  run_step "swift unit tests" "cd $swift_dir/PortfolioKit && swift test"
}

run_kotlin() {
  kotlin_dir="project-portfolio-management-mobile-app-with-kotlin"
  echo "ci-local: kotlin ($mode)"
  if ! command -v java >/dev/null 2>&1; then
    skip_step "kotlin unit tests" "java not installed"
    return 0
  fi
  android_sdk="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-$HOME/Library/Android/sdk}}"
  if [ ! -d "$android_sdk" ]; then
    skip_step "kotlin unit tests" "Android SDK not found at $android_sdk"
    return 0
  fi
  if ! lily="$(lily_dir)"; then
    skip_step "kotlin unit tests" "Lily checkout not present (scripts/fetch-lily.sh)"
    return 0
  fi
  if [ ! -d "$lily/lily-design-system-kotlin" ]; then
    skip_step "kotlin unit tests" "lily-design-system-kotlin absent in $lily"
    return 0
  fi
  if [ "$mode" = "fast" ]; then
    run_step "kotlin assemble/test/lint" "cd $kotlin_dir && ANDROID_HOME='$android_sdk' ./gradlew assembleDebug test lint"
  else
    run_step "kotlin unit tests" "cd $kotlin_dir && ANDROID_HOME='$android_sdk' ./gradlew test"
  fi
}

run_service() {
  api="project-portfolio-management-service-with-rust"
  echo "ci-local: service ($mode)"
  run_step "service fmt" "cd $api && cargo fmt --all --check"
  run_step "service arithmetic (RCA-ENF-5)" "cd $api && ! grep -rnwE '(saturating|wrapping|overflowing)_[a-z0-9_]+' --include='*.rs' src domain/src datetime/src migration"
  run_step "service fuzz lockfile" "cd $api && { cargo metadata --locked --offline --format-version 1 --manifest-path fuzz/Cargo.toml >/dev/null 2>&1 || cargo metadata --locked --format-version 1 --manifest-path fuzz/Cargo.toml >/dev/null; }"
  if [ "$mode" = "smoke" ]; then
    run_step "service clippy" "cd $api && cargo clippy --workspace --lib --bins --all-features -- -D warnings"
    run_step "service lib tests" "cd $api && if cargo nextest --version >/dev/null 2>&1; then cargo nextest run --workspace --lib; else cargo test --workspace --lib; fi"
  else
    run_step "service clippy" "cd $api && cargo clippy --workspace --all-targets --all-features -- -D warnings"
    run_step "service docs" "cd $api && RUSTDOCFLAGS='-D warnings' cargo doc --workspace --no-deps --document-private-items"
    run_step "service lib tests" "cd $api && if cargo nextest --version >/dev/null 2>&1; then cargo nextest run --workspace --lib; else cargo test --workspace --lib; fi"
    run_step "migration clippy" "cd $api && cargo clippy -p project-portfolio-management-migration --all-targets -- -D warnings"
    run_step "migration tests" "cd $api && if cargo nextest --version >/dev/null 2>&1; then cargo nextest run -p project-portfolio-management-migration; else cargo test -p project-portfolio-management-migration; fi"
    run_step "service DB-free integration tests" "cd $api && if cargo nextest --version >/dev/null 2>&1; then cargo nextest run --test main; else cargo test --test main; fi"
    if command -v cargo-deny >/dev/null 2>&1 || cargo deny --version >/dev/null 2>&1; then
      run_step "service advisories (cargo deny)" "cd $api && cargo deny check advisories"
    fi
  fi
}

echo "ci-local: mode=$mode targets=[$selected] fail_fast=$fail_fast"
for target in $selected; do
  case "$target" in
    docs) run_docs ;;
    site) run_site ;;
    matcher) run_matcher ;;
    ui) run_ui ;;
    swift) run_swift ;;
    kotlin) run_kotlin ;;
    service) run_service ;;
  esac
done

if [ "$failed_count" -gt 0 ]; then
  echo "ci-local: $failed_count step(s) failed: $failed_labels" >&2
  exit 1
fi
if [ "$list_only" -eq 1 ]; then
  echo "ci-local: listed $step_ran step(s)"
else
  echo "ci-local: all checks passed ($mode)"
fi
