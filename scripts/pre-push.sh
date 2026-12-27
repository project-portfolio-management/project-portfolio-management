#!/usr/bin/env bash
# The pre-push gate (LC-4, LC-11, spec/local-ci-cd.md): change-scoped smoke (or fast) checks via scripts/ci-local.sh,
# deduplicated across origin's pushurl mirrors using <git-common-dir>/pre-push.stamp.
#
# Usage: scripts/pre-push.sh [commit]           (default: HEAD; as a hook, pushed refs are read from stdin)
#   PPM_PRE_PUSH_MODE=smoke|fast                (default: smoke)
#   PPM_PRE_PUSH_STAGES="docs rust ui"          explicit stages/targets (none skips all; rust expands to matcher+service)
#   PPM_PRE_PUSH_DRY_RUN=1                      show resolved targets and cache status without running or writing stamp
#   PPM_PRE_PUSH_NO_CACHE=1                     ignore cached stamp and re-run checks
#   PPM_SKIP_PRE_PUSH="why"                     skip the gate; recorded in <git-common-dir>/pre-push-skips.log
#
# A push to the remote `github-pages` (`make publish-github-pages`) carries the site folder alone, so the scripts are not in it. It is
# refused unless each commit holds exactly the site folder of origin/main, and its history only site folders that origin/main has had;
# the docs stage then checks origin/main in its place. PPM_PRE_PUSH_STAGES does not apply to it.
#
# When `gitleaks` is installed, the `docs` stage also runs `gitleaks detect --log-opts=<commit>` in a detached worktree
# of each pushed commit so secrets committed with `--no-verify` are caught before push.
set -euo pipefail

root="$(git rev-parse --show-toplevel)"
cd "$root"
common_dir="$(git rev-parse --path-format=absolute --git-common-dir)"
# From a linked worktree git sets GIT_DIR for its hooks. What the gate runs makes repositories of its own, and must not be led to this one.
unset $(git rev-parse --local-env-vars)
# What is pushed is the real objects, whatever `git replace` shows in their place here.
export GIT_NO_REPLACE_OBJECTS=1
mode="${PPM_PRE_PUSH_MODE:-smoke}"
case "$mode" in
  smoke|fast) ;;
  *) echo "pre-push: invalid PPM_PRE_PUSH_MODE=$mode (expected smoke or fast)" >&2; exit 2 ;;
esac

# Collect pushed refs from stdin when invoked as a git hook (`pre-push <remote> <url>`, or piped with no args),
# else use the single positional commit argument (default: HEAD).
commits=()
ranges=()
from_hook=0
explicit_commit=""
if [ "$#" -eq 1 ]; then
  explicit_commit="$1"
elif [ ! -t 0 ] && { [ "$#" -eq 0 ] || [ "$#" -eq 2 ]; }; then
  from_hook=1
  while read -r _local_ref local_sha _remote_ref remote_sha; do
    [ -n "${local_sha:-}" ] || continue
    case "$local_sha" in
      *[!0]*)
        peeled_local="$(git rev-parse "${local_sha}^{commit}" 2>/dev/null || printf '%s' "$local_sha")"
        commits+=("$peeled_local")
        if [ -n "${remote_sha:-}" ]; then
          case "$remote_sha" in
            *[!0]*)
              peeled_remote="$(git rev-parse "${remote_sha}^{commit}" 2>/dev/null || printf '%s' "$remote_sha")"
              ranges+=("${peeled_remote}..${peeled_local}")
              ;;
            *)
              ranges+=("${remote_sha}..${peeled_local}")
              ;;
          esac
        fi
        ;;
    esac
  done
elif [ "$#" -gt 2 ]; then
  echo "usage: $0 [commit]" >&2
  exit 2
fi
if [ "${#commits[@]}" -eq 0 ]; then
  if [ "$from_hook" -eq 1 ]; then
    # Deletion-only push (every ref had an all-zero local sha) or empty stdin.
    commits=("$(git rev-parse HEAD)")
    deletion_only=1
  else
    commits=("$(git rev-parse "${explicit_commit:-HEAD}")")
    deletion_only=0
  fi
else
  deletion_only=0
fi

if [ -n "${PPM_SKIP_PRE_PUSH:-}" ]; then
  log="$common_dir/pre-push-skips.log"
  for c in "${commits[@]}"; do
    printf '%s\t%s\t%s\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$c" "$PPM_SKIP_PRE_PUSH" >> "$log"
  done
  echo "pre-push: skipped (${PPM_SKIP_PRE_PUSH}); recorded in $log" >&2
  exit 0
fi

# The site's export (TO-HOOK-6): the commit whose site folder was exported, or empty for any other push.
site_dir="project-portfolio-management.github.io"
site_source=""
refuse_export() { echo "pre-push: $*" >&2; exit 1; }
if [ "$from_hook" -eq 1 ] && [ "${1:-}" = "github-pages" ] && [ "$deletion_only" -eq 0 ]; then
  site_source="$(git rev-parse --verify --quiet 'refs/remotes/origin/main^{commit}')" || refuse_export "origin/main is not known here; fetch it first"
  site_tree="$(git rev-parse --verify --quiet "$site_source:$site_dir")" || refuse_export "origin/main has no $site_dir/"
  # Every site folder that main has had. What the export's history holds becomes public too, so it must all be on origin.
  site_trees="$(git rev-list "$site_source" | sed "s|\$|:$site_dir|" | git cat-file --batch-check='%(objectname)' | sort -u)" || refuse_export "could not read the history of origin/main"
  for c in "${commits[@]}"; do
    [ "$(git rev-parse "$c^{tree}")" = "$site_tree" ] || refuse_export "${c:0:8} is not the $site_dir/ of origin/main; push main to origin first, then publish"
    foreign="$(git log --format=%T "$c" | sort -u | comm -23 - <(printf '%s\n' "$site_trees"))" || refuse_export "could not read the history of ${c:0:8}"
    [ -z "$foreign" ] || refuse_export "the history of ${c:0:8} holds what no commit of origin/main has in $site_dir/ (trees: $(printf '%s' "$foreign" | tr '\n' ' '))"
  done
  # The site stage reads the working tree, so that must hold the same site.
  git diff --quiet "$site_source" -- "$site_dir" || refuse_export "$site_dir/ in the working tree is not the one of origin/main; publish from a clean main"
fi

all_targets="docs site matcher ui swift kotlin service"
needed_targets=""
needs_script_tests="${PPM_SMOKE_SCRIPT_TESTS:-0}"

add_target() {
  local t="$1"
  case " $needed_targets " in
    *" $t "*) ;;
    *) needed_targets="${needed_targets:+$needed_targets }$t" ;;
  esac
}

order_targets() {
  local raw="$1" ordered=""
  for t in $all_targets; do
    case " $raw " in
      *" $t "*) ordered="${ordered:+$ordered }$t" ;;
    esac
  done
  printf '%s' "$ordered"
}

if [ -n "$site_source" ]; then
  needed_targets="docs site"
elif [ -n "${PPM_PRE_PUSH_STAGES+x}" ]; then
  raw_stages="${PPM_PRE_PUSH_STAGES}"
  for tok in $raw_stages; do
    case "$tok" in
      none) ;;
      rust) add_target matcher; add_target service ;;
      docs|site|matcher|ui|swift|kotlin|service) add_target "$tok" ;;
      *) echo "pre-push: unknown stage '$tok'" >&2; exit 2 ;;
    esac
  done
elif [ "$deletion_only" -eq 1 ]; then
  needed_targets=""
elif [ -x "$root/scripts/ci-changes.sh" ]; then
  if [ "${#ranges[@]}" -gt 0 ]; then
    for r in "${ranges[@]}"; do
      classified="$(sh "$root/scripts/ci-changes.sh" --local-projects --mode "$mode" --range "$r")"
      for t in $classified; do add_target "$t"; done
      if [ "$needs_script_tests" != "1" ] && [ "$(sh "$root/scripts/ci-changes.sh" --needs-script-tests --mode "$mode" --range "$r")" = "true" ]; then
        needs_script_tests=1
      fi
    done
  elif [ -n "$explicit_commit" ]; then
    classified="$(sh "$root/scripts/ci-changes.sh" --local-projects --mode "$mode" --range "$explicit_commit")"
    for t in $classified; do add_target "$t"; done
    if [ "$needs_script_tests" != "1" ] && [ "$(sh "$root/scripts/ci-changes.sh" --needs-script-tests --mode "$mode" --range "$explicit_commit")" = "true" ]; then
      needs_script_tests=1
    fi
  else
    classified="$(sh "$root/scripts/ci-changes.sh" --local-projects --mode "$mode")"
    for t in $classified; do add_target "$t"; done
    if [ "$needs_script_tests" != "1" ] && [ "$(sh "$root/scripts/ci-changes.sh" --needs-script-tests --mode "$mode")" = "true" ]; then
      needs_script_tests=1
    fi
  fi
  # Always run docs whenever commits are pushed.
  add_target "docs"
else
  needed_targets="docs"
fi

needed_targets="$(order_targets "$needed_targets")"

if [ -z "$needed_targets" ]; then
  echo "pre-push: all checks passed"
  exit 0
fi

starting_head="$(git rev-parse HEAD)"
commit_key="$(printf '%s\n' "${commits[@]}" | sort -u | paste -sd ',' -)"
worktree_sig="$({ git status --porcelain=v1 --untracked-files=normal 2>/dev/null || true; git diff HEAD 2>/dev/null || true; } | git hash-object --stdin)"
# An export is checked otherwise, so its pass counts for that remote and that main only.
cache_key="${mode}|${commit_key}|${worktree_sig}${site_source:+|the site of $site_source}"
stamp_file="$common_dir/pre-push.stamp"

cached_targets=""
cached_scripts="0"
if [ "${PPM_PRE_PUSH_NO_CACHE:-0}" != "1" ] && [ -f "$stamp_file" ]; then
  IFS=$'\t' read -r s_key s_targets s_scripts < "$stamp_file" || true
  if [ "${s_key:-}" = "$cache_key" ]; then
    cached_targets="${s_targets:-}"
    cached_scripts="${s_scripts:-0}"
  fi
fi

missing_targets=""
for t in $needed_targets; do
  case " $cached_targets " in
    *" $t "*)
      if [ "$t" = "docs" ] && [ "$needs_script_tests" = "1" ] && [ "$cached_scripts" != "1" ]; then
        missing_targets="${missing_targets:+$missing_targets }$t"
      fi
      ;;
    *)
      missing_targets="${missing_targets:+$missing_targets }$t"
      ;;
  esac
done

if [ "${PPM_PRE_PUSH_DRY_RUN:-0}" = "1" ]; then
  echo "pre-push: dry-run mode=$mode commits=[$commit_key] needed=[$needed_targets] cached=[$cached_targets] missing=[$missing_targets] script_tests=$needs_script_tests"
  exit 0
fi

if [ -z "$missing_targets" ]; then
  echo "pre-push: cached (mode=$mode targets=$needed_targets); skipping duplicate run"
  exit 0
fi

failed=()
step() { # step <label> <command...>: fallback helper when scripts/ci-local.sh is absent in minimal repos
  local label="$1"; shift
  local out; out="$(mktemp "${TMPDIR:-/tmp}/ppm-pre-push-step.XXXXXX")"
  if "$@" > "$out" 2>&1; then
    echo "  ok    $label"
  else
    echo "  FAIL  $label"; sed 's/^/        /' "$out" | tail -20
    failed+=("$label")
  fi
  rm -f "$out"
}

wt=""
cleanup() { [ -z "$wt" ] || git worktree remove --force "$wt" >/dev/null 2>&1 || true; }
trap cleanup EXIT

has_missing() { case " $missing_targets " in *" $1 "*) return 0 ;; *) return 1 ;; esac; }

if has_missing docs; then
  unique_commits="$(printf '%s\n' "${commits[@]}" | sort -u)"
  for c in $unique_commits; do
    checked="${site_source:-$c}"
    echo "pre-push: docs ($mode) at ${checked:0:8}${site_source:+, whose site folder is ${c:0:8}}"
    cleanup
    wt="$(mktemp -d "${TMPDIR:-/tmp}/ppm-pre-push.XXXXXX")"
    git worktree add --detach --quiet "$wt" "$checked"
    if [ -f "$wt/scripts/ci-local.sh" ]; then
      if ! (cd "$wt" && PPM_CI_ONLY=docs PPM_SMOKE_SCRIPT_TESTS="$needs_script_tests" PPM_CI_KEEP_CACHE="${PPM_CI_KEEP_CACHE:-0}" sh scripts/ci-local.sh "--$mode"); then
        failed+=("docs")
      fi
    else
      step "generated status block" bash -c "cd '$wt' && bash scripts/generate-status.sh --check"
      step "OpenAPI bodies" bash -c "cd '$wt' && python3 scripts/generate-openapi-bodies.py --check"
      step "llms.txt and llms.json" bash -c "cd '$wt' && python3 scripts/generate-llms.py --check"
      step "translation review exports" bash -c "cd '$wt' && python3 scripts/export-translation-review.py --check"
      step "site translation review exports" bash -c "cd '$wt' && python3 scripts/export-site-translation-review.py --check"
      step "release gate tests" bash -c "cd '$wt' && python3 scripts/test-check-release-ci.py"
      step "agent guides" bash -c "cd '$wt' && python3 scripts/check-agent-guides.py"
      step "job timeouts" bash -c "cd '$wt' && python3 scripts/check-job-timeouts.py"
      step "pnpm version" bash -c "cd '$wt' && python3 scripts/check-pnpm-version.py"
      step "lockfiles scanned" bash -c "cd '$wt' && python3 scripts/check-lockfiles-scanned.py"
      step "mobile minimums" bash -c "cd '$wt' && python3 scripts/check-mobile-minimums.py"
      step "locale peers" bash -c "cd '$wt' && python3 scripts/check-locale-peers.py"
      step "locale sitemaps" bash -c "cd '$wt' && python3 scripts/generate-locale-sitemaps.py --check"
      step "public identifiers" bash -c "cd '$wt' && python3 scripts/check-public-identifiers.py"
      step "relative links" bash -c "cd '$wt' && python3 scripts/check-links.py ."
      step "locale README.md links" bash -c "cd '$wt' && ! find locales -name README.md -type f -exec sh -c 'test -e \"\$(dirname \"\$1\")/index.md\" && echo \"\$1 is a copy, not a link to index.md\"' _ {} \\; | grep ."
      if [ -d "$wt/project-portfolio-management.github.io" ]; then
        step "site content copy" bash -c "cd '$wt/project-portfolio-management.github.io' && node scripts/sync-content.mjs --check"
      fi
      if command -v rumdl >/dev/null 2>&1; then
        step "Markdown lint (rumdl)" bash -c "cd '$wt' && rumdl check ."
      fi
    fi
    if command -v gitleaks >/dev/null 2>&1; then
      # The history of the commit, as CI's secrets job reads it: a finding stays in the history, so it is found before it is pushed.
      step "secret scan (gitleaks)" bash -c "cd '$wt' && gitleaks detect --source . --redact --no-banner --verbose --log-opts='$c'"
    fi
    cleanup
    wt=""
  done
fi

if [ "$mode" = "smoke" ] && [ "${#failed[@]}" -gt 0 ]; then
  echo "pre-push: ${#failed[@]} check(s) failed: ${failed[*]}" >&2
  echo "pre-push: fix them, or push anyway with PPM_SKIP_PRE_PUSH=\"<why>\" (recorded in $common_dir/pre-push-skips.log)" >&2
  exit 1
fi

non_docs=""
for t in $missing_targets; do
  [ "$t" = "docs" ] || non_docs="${non_docs:+$non_docs }$t"
done

if [ -n "$non_docs" ]; then
  if [ -f "$root/scripts/ci-local.sh" ]; then
    if ! PPM_CI_ONLY="$non_docs" PPM_CI_KEEP_CACHE="${PPM_CI_KEEP_CACHE:-0}" PPM_CI_ALLOW_SKIP="${PPM_CI_ALLOW_SKIP:-1}" sh "$root/scripts/ci-local.sh" "--$mode"; then
      failed+=("$non_docs")
    fi
  else
    echo "pre-push: scripts/ci-local.sh missing for targets: $non_docs" >&2
    failed+=("$non_docs")
  fi
fi

if [ "${#failed[@]}" -gt 0 ]; then
  echo "pre-push: ${#failed[@]} check(s) failed: ${failed[*]}" >&2
  echo "pre-push: fix them, or push anyway with PPM_SKIP_PRE_PUSH=\"<why>\" (recorded in $common_dir/pre-push-skips.log)" >&2
  exit 1
fi

if [ "$(git rev-parse HEAD)" != "$starting_head" ]; then
  echo "pre-push: HEAD changed during checks. Inspect the outgoing diff and hook before retrying." >&2
  exit 1
fi

# Never write a stamp on failure; merge passed targets for this cache key.
merged_targets="$(order_targets "$cached_targets $missing_targets")"
merged_scripts="$cached_scripts"
[ "$needs_script_tests" = "1" ] && merged_scripts="1"
stamp_tmp="$(mktemp "${TMPDIR:-/tmp}/ppm-pre-push-stamp.XXXXXX")"
printf '%s\t%s\t%s\n' "$cache_key" "$merged_targets" "$merged_scripts" > "$stamp_tmp"
mv -f "$stamp_tmp" "$stamp_file"

echo "pre-push: all checks passed"
