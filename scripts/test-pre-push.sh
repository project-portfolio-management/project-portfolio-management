#!/usr/bin/env bash
# Tests for the pre-push gate (LC-4, LC-11): installer safety, skip log, failure handling,
# deleted ref, change-scoped selection, 4-mirror deduplication, lagged-mirror delta,
# fail-retry, mode invalidation, dry-run, and no-cache. Runs in a throwaway repository.
# Usage: bash scripts/test-pre-push.sh
set -euo pipefail
# First of all: git tells a hook which repository it serves (GIT_DIR and the like), and from a linked worktree always does. Left
# set, every `git init` below would work on the real one.
unset $(git rev-parse --local-env-vars)
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
tmp="$(mktemp -d "${TMPDIR:-/tmp}/ppm-pre-push-test.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT
fail() { echo "FAIL: $*" >&2; exit 1; }

# Started from a hook of a linked worktree, as on 2026-12-23: the tests, this part included, leave that repository alone.
# They run again in the environment of a decoy's worktree, this part (level 1) and the rest (level 2).
level="${PPM_TEST_LEVEL:-0}"
# The gate, and every shell script that makes a repository, clears them too, and before it makes one.
for s in "$here/pre-push.sh" "$here/ci-local.sh" $(grep -lE '^[[:space:]]*git init' "$here"/*.sh); do
  awk 'index($0, "unset $(git rev-parse --local-env-vars)") == 1 { ok = 1; exit } /^[[:space:]]*git init/ { exit } END { exit !ok }' "$s" \
    || fail "$s does not clear git's variables first"
done
if [ "$level" -lt 2 ]; then
  git init --quiet -b main "$tmp/real"
  git -C "$tmp/real" -c user.email=test@example.invalid -c user.name=test commit --quiet --allow-empty -m decoy
  git -C "$tmp/real" worktree add --quiet --detach "$tmp/linked"
  echo '#!/bin/sh' > "$tmp/real/.git/hooks/pre-push"
  state() { cat "$tmp/real/.git/config"; ls -A "$tmp/real/.git" "$tmp/real/.git/hooks"; git -C "$tmp/real" for-each-ref; git -C "$tmp/linked" rev-parse HEAD; }
  before="$(state)"
  (cd "$tmp/linked" && PPM_TEST_LEVEL=$((level + 1)) GIT_DIR="$tmp/real/.git/worktrees/linked" bash "$here/test-pre-push.sh" >/dev/null) \
    || fail "the tests fail when git names a repository"
  [ "$before" = "$(state)" ] || fail "the tests changed the repository that git named"
  if [ "$level" -eq 1 ]; then exit 0; fi
fi

cd "$tmp"
git init --quiet -b main repo && cd repo
git config user.email test@example.invalid && git config user.name test
mkdir scripts && cp "$here/pre-push.sh" "$here/install-pre-push.sh" scripts/
git add scripts && git commit --quiet -m init
hook="$(git rev-parse --git-path hooks)/pre-push"

# A hook someone else wrote is never replaced.
mkdir -p "$(dirname "$hook")" && printf '#!/bin/sh\necho theirs\n' > "$hook"
if scripts/install-pre-push.sh >/dev/null 2>&1; then fail "replaced a foreign hook"; fi
grep -q theirs "$hook" || fail "the foreign hook was changed"
rm "$hook"

# Ours installs, reinstalls over itself, and uninstalls.
scripts/install-pre-push.sh >/dev/null || fail "install"
[ -x "$hook" ] || fail "hook not executable"
grep -q 'scripts/pre-push.sh' "$hook" || fail "hook does not call the gate"
scripts/install-pre-push.sh >/dev/null || fail "reinstall over our own hook"
scripts/install-pre-push.sh --uninstall >/dev/null && [ ! -e "$hook" ] || fail "uninstall"

# A skip is recorded with the commit and the reason, and passes.
PPM_SKIP_PRE_PUSH="hotfix, checked by hand" scripts/pre-push.sh </dev/null 2>/dev/null || fail "a skip failed"
log="$(git rev-parse --git-common-dir)/pre-push-skips.log"
grep -q "$(git rev-parse HEAD).*hotfix, checked by hand" "$log" || fail "the skip was not recorded"

# A stage that fails fails the gate (this repository has none of the scripts the docs stage runs) and names it.
if out="$(PPM_PRE_PUSH_STAGES=docs scripts/pre-push.sh HEAD </dev/null 2>&1)"; then fail "a failing stage passed"; fi
grep -q "FAIL  generated status block" <<< "$out" || fail "the failing check is not named: $out"
[ "$(git worktree list | wc -l)" -eq 1 ] || fail "the worktree was left behind"

# As a hook: a deleted ref (all-zero local sha) is not checked; with nothing else, HEAD is.
zero=0000000000000000000000000000000000000000
out="$(printf 'refs/heads/gone %s refs/heads/gone %s\n' "$zero" "$(git rev-parse HEAD)" | PPM_PRE_PUSH_STAGES=none scripts/pre-push.sh 2>&1)" || fail "a deletion failed: $out"
grep -q "all checks passed" <<< "$out" || fail "unexpected: $out"

# --- LC-11 tests: change-scoped selection, 4-mirror dedup, lagged delta, fail-retry, mode invalidation ---
cd "$tmp"
git init --quiet -b main dedup && cd dedup
git config user.email test@example.invalid && git config user.name test
mkdir -p scripts project-portfolio-management-ui-with-svelte/src docs
cp "$here/pre-push.sh" "$here/ci-changes.sh" scripts/
cat > scripts/ci-local.sh <<'EOF'
#!/bin/sh
set -eu
mode="smoke"
for arg in "$@"; do
  case "$arg" in
    --smoke) mode="smoke" ;;
    --fast) mode="fast" ;;
  esac
done
printf '%s\t%s\t%s\n' "$mode" "${PPM_CI_ONLY:-all}" "$PWD" >> "$PPM_TEST_RUN_LOG"
if [ "${PPM_TEST_FAIL:-0}" = "1" ]; then
  echo "  FAIL  stubbed failure"
  exit 1
fi
echo "  ok    stubbed ($mode ${PPM_CI_ONLY:-all})"
EOF
chmod +x scripts/ci-local.sh
echo "base" > README.md
git add scripts README.md && git commit --quiet -m "c0"
c0="$(git rev-parse HEAD)"

# c1 changes UI only
echo "export const ui = 1;" > project-portfolio-management-ui-with-svelte/src/a.ts
git add project-portfolio-management-ui-with-svelte/src/a.ts && git commit --quiet -m "c1 ui"
c1="$(git rev-parse HEAD)"

# c2 changes docs only
echo "doc" > docs/note.md
git add docs/note.md && git commit --quiet -m "c2 docs"
c2="$(git rev-parse HEAD)"

stamp="$(git rev-parse --git-common-dir)/pre-push.stamp"
export PPM_TEST_RUN_LOG="$tmp/runs.log"

# Dry-run writes no stamp and logs no runs.
: > "$PPM_TEST_RUN_LOG"
dry_out="$(printf 'refs/heads/main %s refs/heads/main %s\n' "$c2" "$c1" | PPM_PRE_PUSH_DRY_RUN=1 scripts/pre-push.sh)"
grep -q "dry-run mode=smoke" <<< "$dry_out" || fail "dry-run output: $dry_out"
[ ! -s "$PPM_TEST_RUN_LOG" ] || fail "dry-run executed ci-local.sh"
[ ! -e "$stamp" ] || fail "dry-run wrote stamp"

# Fail-retry: failure never writes stamp, next run re-executes and succeeds.
: > "$PPM_TEST_RUN_LOG"
if printf 'refs/heads/main %s refs/heads/main %s\n' "$c2" "$c1" | PPM_TEST_FAIL=1 scripts/pre-push.sh >/dev/null 2>&1; then
  fail "failing stub passed"
fi
[ ! -e "$stamp" ] || fail "failure wrote stamp"

# 4-mirror deduplication on c1..c2 (docs-only push -> selects docs only, not service/ui).
: > "$PPM_TEST_RUN_LOG"
for mirror in 1 2 3 4; do
  out="$(printf 'refs/heads/main %s refs/heads/main %s\n' "$c2" "$c1" | scripts/pre-push.sh 2>&1)"
  if [ "$mirror" -gt 1 ]; then
    grep -q "skipping duplicate run" <<< "$out" || fail "mirror $mirror did not hit stamp: $out"
  fi
done
[ "$(wc -l < "$PPM_TEST_RUN_LOG" | tr -d ' ')" -eq 1 ] || fail "expected 1 run across 4 mirrors, got: $(cat "$PPM_TEST_RUN_LOG")"
grep -q '^smoke	docs	' "$PPM_TEST_RUN_LOG" || fail "docs-only push did not scope to docs: $(cat "$PPM_TEST_RUN_LOG")"

# Lagged mirror delta: mirror 5 lags at c0, pushing c0..c2 (needs docs + ui, not service).
# docs already passed for c2, so ONLY missing delta 'ui' runs!
: > "$PPM_TEST_RUN_LOG"
out_delta="$(printf 'refs/heads/main %s refs/heads/main %s\n' "$c2" "$c0" | scripts/pre-push.sh 2>&1)"
[ "$(wc -l < "$PPM_TEST_RUN_LOG" | tr -d ' ')" -eq 1 ] || fail "lagged mirror ran wrong count: $(cat "$PPM_TEST_RUN_LOG")"
grep -q '^smoke	ui	' "$PPM_TEST_RUN_LOG" || fail "lagged mirror did not run only delta ui: $(cat "$PPM_TEST_RUN_LOG")"

# Another lagged mirror at c0 pushing c0..c2 now hits stamp for both docs + ui!
: > "$PPM_TEST_RUN_LOG"
out_cached="$(printf 'refs/heads/main %s refs/heads/main %s\n' "$c2" "$c0" | scripts/pre-push.sh 2>&1)"
grep -q "skipping duplicate run" <<< "$out_cached" || fail "second lagged mirror did not hit merged stamp: $out_cached"
[ ! -s "$PPM_TEST_RUN_LOG" ] || fail "second lagged mirror re-ran ci-local"

# Mode-change invalidation: fast mode does not reuse smoke stamp.
: > "$PPM_TEST_RUN_LOG"
printf 'refs/heads/main %s refs/heads/main %s\n' "$c2" "$c1" | PPM_PRE_PUSH_MODE=fast scripts/pre-push.sh >/dev/null
grep -q '^fast	docs	' "$PPM_TEST_RUN_LOG" || fail "fast mode reused smoke stamp"

# No-cache bypasses stamp.
: > "$PPM_TEST_RUN_LOG"
printf 'refs/heads/main %s refs/heads/main %s\n' "$c2" "$c1" | PPM_PRE_PUSH_NO_CACHE=1 scripts/pre-push.sh >/dev/null
grep -q '^smoke	docs	' "$PPM_TEST_RUN_LOG" || fail "PPM_PRE_PUSH_NO_CACHE=1 did not bypass stamp"

# Working tree diff state change invalidates stamp.
: > "$PPM_TEST_RUN_LOG"
echo "dirty" > project-portfolio-management-ui-with-svelte/src/dirty.ts
printf 'refs/heads/main %s refs/heads/main %s\n' "$c2" "$c1" | scripts/pre-push.sh >/dev/null
grep -q '^smoke	docs	' "$PPM_TEST_RUN_LOG" || fail "dirty working tree did not invalidate stamp"
rm -f project-portfolio-management-ui-with-svelte/src/dirty.ts

# Real git hook invocation passes <remote> <url> as $1/$2; stdin refs must be used instead of resolving origin.
git update-ref refs/remotes/origin/main "$c0"
hook_out="$(printf 'refs/heads/main %s refs/heads/main %s\n' "$c2" "$c1" | PPM_PRE_PUSH_DRY_RUN=1 scripts/pre-push.sh origin git@github.com:example/repo.git)"
grep -q "commits=\[$c2\]" <<< "$hook_out" || fail "two-arg hook did not read stdin local sha: $hook_out"
grep -q "needed=\[docs\]" <<< "$hook_out" || fail "two-arg hook did not scope to c1..c2: $hook_out"

# Annotated tag push via hook args peels the tag object to its commit.
git tag -a v0.0.1 -m "tag" "$c2"
tag_sha="$(git rev-parse refs/tags/v0.0.1)"
tag_out="$(printf 'refs/tags/v0.0.1 %s refs/tags/v0.0.1 %s\n' "$tag_sha" "$zero" | PPM_PRE_PUSH_DRY_RUN=1 scripts/pre-push.sh origin git@github.com:example/repo.git)"
grep -q "commits=\[$c2\]" <<< "$tag_out" || fail "annotated tag was not peeled to commit: $tag_out"

echo "pre-push gate: all tests passed"
