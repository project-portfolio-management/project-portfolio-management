#!/bin/sh
# Classify changed files into local CI targets and whether script tests are needed.
#
# Usage:
#   scripts/ci-changes.sh [--local-projects | --needs-script-tests] [--mode smoke|fast] [--base <ref> | --range <a..b> | --stdin | <base>]
#
# --local-projects outputs space-separated targets from:
#   service matcher ui site swift kotlin docs
# --needs-script-tests outputs "true" or "false".
set -eu

# Names as they are: git writes one that is not ASCII in quotes, and no rule below would know it (AU-153).
git() { command git -c core.quotePath=false "$@"; }

action="local-projects"
mode="smoke"
source_kind="auto"
source_ref=""

while [ "$#" -gt 0 ]; do
  case "$1" in
    --local-projects) action="local-projects" ;;
    --needs-script-tests) action="needs-script-tests" ;;
    --list-files) action="list-files" ;;
    --mode)
      shift
      [ "$#" -gt 0 ] || { echo "ci-changes: --mode requires an argument" >&2; exit 2; }
      mode="$1"
      ;;
    --mode=*) mode="${1#--mode=}" ;;
    --base)
      shift
      [ "$#" -gt 0 ] || { echo "ci-changes: --base requires an argument" >&2; exit 2; }
      source_kind="base"
      source_ref="$1"
      ;;
    --range)
      shift
      [ "$#" -gt 0 ] || { echo "ci-changes: --range requires an argument" >&2; exit 2; }
      source_kind="range"
      source_ref="$1"
      ;;
    --stdin)
      source_kind="stdin"
      ;;
    -h|--help)
      sed -n '2,10p' "$0" | sed 's/^# \{0,1\}//'
      exit 0
      ;;
    -*)
      echo "ci-changes: unknown option: $1" >&2
      exit 2
      ;;
    *)
      source_kind="base"
      source_ref="$1"
      ;;
  esac
  shift
done

case "$mode" in
  smoke|fast) ;;
  *) echo "ci-changes: unknown mode: $mode (expected smoke or fast)" >&2; exit 2 ;;
esac

root="$(git rev-parse --show-toplevel)"
cd "$root"

resolve_base_for_commit() {
  commit="$1"
  for cand in origin/HEAD origin/main origin/mobile-apps main mobile-apps; do
    if git rev-parse --verify --quiet "$cand^{commit}" >/dev/null 2>&1; then
      mb="$(git merge-base "$commit" "$cand" 2>/dev/null || true)"
      if [ -n "$mb" ] && [ "$mb" != "$commit" ]; then
        printf '%s\n' "$mb"
        return 0
      fi
    fi
  done
  if git rev-parse --verify --quiet "${commit}^^{commit}" >/dev/null 2>&1; then
    git rev-parse "${commit}^"
    return 0
  fi
  return 1
}

collect_files() {
  case "$source_kind" in
    stdin)
      cat
      ;;
    base)
      git diff --name-only "$source_ref"
      git ls-files --others --exclude-standard
      ;;
    range)
      case "$source_ref" in
        *..*)
          left="${source_ref%%..*}"
          right="${source_ref#*..}"
          right="${right#.}"
          case "$left" in
            *[!0]*)
              git diff --name-only "$source_ref"
              ;;
            *)
              if base="$(resolve_base_for_commit "$right")"; then
                git diff --name-only "${base}..${right}"
              else
                git diff-tree --no-commit-id --name-only -r --root "$right"
              fi
              ;;
          esac
          ;;
        *)
          git diff-tree --no-commit-id --name-only -r --root "$source_ref"
          ;;
      esac
      ;;
    auto)
      wt="$( { git diff --name-only HEAD 2>/dev/null || true; git ls-files --others --exclude-standard 2>/dev/null || true; } )"
      if [ -n "$wt" ]; then
        printf '%s\n' "$wt"
      else
        head_sha="$(git rev-parse HEAD)"
        upstream="$(git rev-parse --abbrev-ref --symbolic-full-name '@{upstream}' 2>/dev/null || true)"
        base=""
        if [ -n "$upstream" ]; then
          mb="$(git merge-base "$head_sha" "$upstream" 2>/dev/null || true)"
          if [ -n "$mb" ] && [ "$mb" != "$head_sha" ]; then
            base="$mb"
          fi
        fi
        if [ -z "$base" ]; then
          base="$(resolve_base_for_commit "$head_sha" || true)"
        fi
        if [ -n "$base" ]; then
          git diff --name-only "${base}..${head_sha}"
        else
          git diff-tree --no-commit-id --name-only -r --root "$head_sha"
        fi
      fi
      ;;
  esac
}

if [ "$action" = "list-files" ]; then
  collect_files | awk '!seen[$0]++'
  exit 0
fi

need_service=0
need_matcher=0
need_ui=0
need_site=0
need_swift=0
need_kotlin=0
need_docs=0
need_scripts=0

while IFS= read -r path; do
  path="${path#./}"
  [ -n "$path" ] || continue
  need_docs=1

  case "$path" in
    scripts/*)
      need_scripts=1
      case "$path" in
        scripts/demo/token.mjs) need_ui=1 ;;
        scripts/fetch-lily.sh) need_swift=1; need_kotlin=1 ;;
      esac
      ;;
    project-portfolio-management-service-with-rust/*)
      need_service=1
      case "$path" in
        project-portfolio-management-service-with-rust/domain/src/currency.rs|\
        project-portfolio-management-service-with-rust/domain/src/canvas.rs|\
        project-portfolio-management-service-with-rust/domain/src/delivery_confidence.rs|\
        project-portfolio-management-service-with-rust/domain/src/benefit_validation.rs|\
        project-portfolio-management-service-with-rust/domain/src/governance.rs|\
        project-portfolio-management-service-with-rust/domain/src/director_pack.rs|\
        project-portfolio-management-service-with-rust/domain/src/schedule_health.rs|\
        project-portfolio-management-service-with-rust/domain/src/lifecycle.rs|\
        project-portfolio-management-service-with-rust/domain/src/fever.rs|\
        project-portfolio-management-service-with-rust/domain/src/evm.rs|\
        project-portfolio-management-service-with-rust/src/controllers/drum.rs|\
        project-portfolio-management-service-with-rust/domain/src/mspdi.rs|\
        project-portfolio-management-service-with-rust/domain/src/tracker_import.rs|\
        project-portfolio-management-service-with-rust/src/controllers/mspdi_import.rs|\
        project-portfolio-management-service-with-rust/src/controllers/tracker_import.rs|\
        project-portfolio-management-service-with-rust/domain/src/earned_value.rs|\
        project-portfolio-management-service-with-rust/domain/src/strategy.rs|\
        project-portfolio-management-service-with-rust/src/workflow.rs|\
        project-portfolio-management-service-with-rust/src/controllers/automation.rs|\
        project-portfolio-management-service-with-rust/src/controllers/email_deliveries.rs|\
        project-portfolio-management-service-with-rust/src/controllers/mod.rs|\
        project-portfolio-management-service-with-rust/src/controllers/paging.rs|\
        project-portfolio-management-service-with-rust/src/controllers/issues.rs|\
        project-portfolio-management-service-with-rust/src/controllers/strategy.rs|\
        project-portfolio-management-service-with-rust/src/controllers/bulk.rs|\
        project-portfolio-management-service-with-rust/src/controllers/approvals.rs|\
        project-portfolio-management-service-with-rust/domain/src/notification_prefs.rs|\
        project-portfolio-management-service-with-rust/domain/src/okr.rs|\
        project-portfolio-management-service-with-rust/domain/src/leveling.rs|\
        project-portfolio-management-service-with-rust/domain/src/cpm.rs|\
        project-portfolio-management-service-with-rust/domain/src/task_rollup.rs|\
        project-portfolio-management-service-with-rust/src/controllers/schedule_risk.rs|\
        project-portfolio-management-service-with-rust/src/controllers/cost_risk.rs|\
        project-portfolio-management-service-with-rust/src/controllers/insights.rs|\
        project-portfolio-management-service-with-rust/tests/fixtures/merge-cases.json|\
        project-portfolio-management-service-with-rust/openapi.json|\
        project-portfolio-management-service-with-rust/api-routes.txt)
          need_ui=1
          ;;
      esac
      ;;
    project-portfolio-management-matcher-with-rust/*)
      need_matcher=1
      case "$path" in
        project-portfolio-management-matcher-with-rust/Cargo.toml|\
        project-portfolio-management-matcher-with-rust/Cargo.lock)
          need_service=1
          ;;
      esac
      ;;
    project-portfolio-management-ui-with-svelte/*)
      need_ui=1
      case "$path" in
        project-portfolio-management-ui-with-svelte/package.json)
          need_service=1
          ;;
        project-portfolio-management-ui-with-svelte/src/*)
          if [ "$mode" = "fast" ]; then
            need_service=1
          fi
          ;;
      esac
      ;;
    .github/dependabot.yml)
      need_ui=1
      ;;
    project-portfolio-management.github.io/*)
      need_site=1
      case "$path" in
        project-portfolio-management.github.io/package.json) need_ui=1 ;;
      esac
      ;;
    project-portfolio-management-mobile-app-with-swift/*)
      need_swift=1
      ;;
    project-portfolio-management-mobile-app-with-kotlin/*)
      need_kotlin=1
      ;;
    rust-toolchain.toml)
      need_service=1
      need_matcher=1
      ;;
    compose.yaml)
      need_ui=1
      ;;
    operations/prometheus/alerts.yml)
      need_service=1
      ;;
    operations/deployment.md|operations/audit-feed.md)
      need_service=1
      ;;
    operations/wpm-bridge.md)
      need_site=1
      ;;
    spec/post-quantum-cryptography/inventory.md)
      need_service=1
      ;;
    spec/index.md|skills/project-portfolio-management-skill/SKILL.md|docs/faq/index.md|locales/*|index.md|PRIVACY.md)
      need_site=1
      ;;
    governance/personal-data-inventory.csv|governance/retention-schedule.md)
      need_service=1
      ;;
    governance/welsh-translation-review.md|governance/translation-reviews/*)
      need_ui=1
      ;;
    LICENSES/*|LICENSE.md)
      need_service=1
      ;;
    README.md|INSTALL.md)
      need_site=1
      if [ "$mode" = "fast" ]; then
        need_service=1
      fi
      ;;
    SECURITY.md)
      need_site=1
      if [ "$mode" = "fast" ]; then
        need_service=1
      fi
      ;;
    CITATION.cff|NEWS.md|COMPARISONS.md|BENCHMARKS.md|CONTRIBUTING.md|RFC.md|CODEOWNERS|MAINTAINERS.md|CHANGELOG.md|AI_STATEMENT.md|GOVERNANCE.md)
      if [ "$mode" = "fast" ]; then
        need_service=1
      fi
      ;;
  esac
done <<EOF
$(collect_files | awk '!seen[$0]++')
EOF

if [ "$action" = "needs-script-tests" ]; then
  if [ "$need_scripts" -eq 1 ]; then
    echo "true"
  else
    echo "false"
  fi
  exit 0
fi

out=""
add_target() {
  out="${out:+$out }$1"
}
[ "$need_service" -eq 1 ] && add_target "service"
[ "$need_matcher" -eq 1 ] && add_target "matcher"
[ "$need_ui" -eq 1 ] && add_target "ui"
[ "$need_site" -eq 1 ] && add_target "site"
[ "$need_swift" -eq 1 ] && add_target "swift"
[ "$need_kotlin" -eq 1 ] && add_target "kotlin"
[ "$need_docs" -eq 1 ] && add_target "docs"

printf '%s\n' "$out"
