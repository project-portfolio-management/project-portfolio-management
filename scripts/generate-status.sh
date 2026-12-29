#!/bin/sh
# Regenerate the GENERATED block in spec/14-implementation-status.md.
#
#   scripts/generate-status.sh           rewrite the block in place
#   scripts/generate-status.sh --check   regenerate to a temp file, diff against
#                                        the committed file, exit 1 (printing the
#                                        diff) if they differ
#
# Everything is derived from the source tree with grep/find/awk: no network, no
# database, no compilation. Output is deterministic (sorted, no timestamps), so
# running it twice changes nothing. Works with POSIX sh, BSD (macOS) and GNU tools.
set -eu
LC_ALL=C
export LC_ALL

ROOT=$(cd "$(dirname "$0")/.." && pwd)
STATUS="$ROOT/spec/14-implementation-status.md"
API="$ROOT/project-portfolio-management-service-with-rust"
MATCHER="$ROOT/project-portfolio-management-matcher-with-rust"
UI="$ROOT/project-portfolio-management-ui-with-svelte"
TASKS="$ROOT/tasks.md"
START='<!-- generated:start -->'
END='<!-- generated:end -->'

# count_in <ERE> <dir>... : matching lines across every *.rs under the dirs (target/ excluded)
count_rs() {
  pat=$1; shift
  find "$@" -name '*.rs' -not -path '*/target/*' -print0 | xargs -0 cat | grep -cE "$pat" || true
}
# count_ts <ERE> <dir>... : matching lines across *.ts under the dirs
count_ts() {
  pat=$1; shift
  find "$@" -name '*.ts' -not -path '*/node_modules/*' -not -path '*/.svelte-kit/*' -print0 | xargs -0 cat | grep -cE "$pat" || true
}
cargo_version() { sed -n 's/^version *= *"\([^"]*\)".*/\1/p' "$1" | sed -n 1p; }

generate() {
  migrations=$(find "$API/migration/migrations" -name '*.sql' ! -name '*.down.sql' | wc -l | tr -d ' ')
  # api-routes.txt is written from the router by a unit test (src/openapi.rs), one `METHOD /path` per line.
  mounted=$(grep -cE '^[A-Z]+ /' "$API/api-routes.txt" || true)
  # openapi.json is written by a test with sorted keys and two-space indent: a path key sits four spaces in.
  documented=$(grep -cE '^    "/' "$API/openapi.json" || true)
  svc_tests=$(count_rs '^[[:space:]]*#\[(tokio::)?test' "$API/src" "$API/tests" "$API/migration/src" "$API/domain/src" "$API/datetime/src")
  svc_ignored=$(count_rs '^[[:space:]]*#\[ignore' "$API/src" "$API/tests" "$API/migration/src" "$API/domain/src" "$API/datetime/src")
  mat_tests=$(count_rs '^[[:space:]]*#\[(tokio::)?test' "$MATCHER/src" "$MATCHER/tests")
  mat_ignored=$(count_rs '^[[:space:]]*#\[ignore' "$MATCHER/src" "$MATCHER/tests")
  vitest=$(count_ts '^[[:space:]]*(it|test)(\.each)?[(`]' "$UI/tests/unit")
  playwright=$(count_ts '^[[:space:]]*test(\.each)?\(' "$UI/tests/e2e")
  locales=$(awk '/^export const LOCALES = \[/{f=1;next} f&&/\] as const/{exit} f&&/"/{n++} END{print n+0}' "$UI/src/lib/locales.ts")
  ui_version=$(sed -n 's/^  "version": *"\([^"]*\)".*/\1/p' "$UI/package.json" | sed -n 1p)

  echo "$START"
  echo "<!-- This block is written by scripts/generate-status.sh; do not edit it by hand. -->"
  echo
  echo "**Generated facts** (counted from the source tree by \`scripts/generate-status.sh\`;"
  echo "no network, database or compilation; counts are source lines, not test runs):"
  echo
  echo "| Fact | Value | Method |"
  echo "|---|---|---|"
  echo "| Service version | $(cargo_version "$API/Cargo.toml") | \`version\` in the service \`Cargo.toml\` |"
  echo "| Matcher version | $(cargo_version "$MATCHER/Cargo.toml") | \`version\` in the matcher \`Cargo.toml\` |"
  echo "| Front-end version | $ui_version | \`version\` in the front-end \`package.json\` |"
  echo "| Migrations | $migrations | files in \`migration/migrations\` (a \`.sql\` or \`.up.sql\` each) |"
  echo "| Mounted routes | $mounted | \`METHOD /path\` lines in the service's \`api-routes.txt\` (one per method, so this exceeds the path count) |"
  echo "| Documented API paths | $documented | path keys in the service's \`openapi.json\` |"
  echo "| Service tests | $svc_tests (including $svc_ignored \`#[ignore]\`d, database or container gated) | \`#[test]\` and \`#[tokio::test]\` lines; \`#[ignore]\` lines, in \`src\`, \`tests\`, \`migration/src\`, \`domain/src\`, \`datetime/src\` |"
  echo "| Matcher tests | $mat_tests (including $mat_ignored \`#[ignore]\`d) | the same patterns in the matcher \`src\` and \`tests\` |"
  echo "| Front-end unit tests (vitest) | $vitest | \`it(\` / \`test(\` lines in \`tests/unit\` |"
  echo "| Front-end end-to-end tests (Playwright) | $playwright | \`test(\` lines in \`tests/e2e\` |"
  echo "| Locales | $locales | entries of \`LOCALES\` in \`src/lib/locales.ts\` |"
  echo
  echo "**Task boxes in [\`tasks.md\`](../tasks.md)** (ticked / open, by prefix):"
  echo
  echo "| Prefix | Ticked | Open |"
  echo "|---|---|---|"
  # Every prefix that heads a task box (`- [x] **XX-n`), counted in one pass in order of first appearance.
  awk '
    /^- \[[x ]\] \*\*[A-Z]+-[0-9]/ {
      state = substr($0, 4, 1)
      rest = substr($0, 9)
      p = substr(rest, 1, index(rest, "-") - 1)
      if (!(p in seen)) {
        seen[p] = 1
        order[++n] = p
      }
      if (state == "x") {
        ticked[p]++
        tt++
      } else {
        open[p]++
        to++
      }
    }
    END {
      for (i = 1; i <= n; i++) {
        p = order[i]
        printf "| %s | %d | %d |\n", p, ticked[p] + 0, open[p] + 0
      }
      printf "| **Total** | **%d** | **%d** |\n", tt + 0, to + 0
    }
  ' "$TASKS"
  echo
  echo "$END"
}

splice() { # <status file> <block file> -> stdout
  awk -v s="$START" -v e="$END" -v blk="$2" '
    $0==s { while ((getline line < blk) > 0) print line; skip=1; next }
    $0==e { skip=0; next }
    !skip { print }' "$1"
}

grep -qF "$START" "$STATUS" && grep -qF "$END" "$STATUS" || { echo "markers missing in $STATUS" >&2; exit 2; }
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
generate > "$tmp/block"
splice "$STATUS" "$tmp/block" > "$tmp/new"

case "${1:-}" in
  --check)
    if diff -u "$STATUS" "$tmp/new"; then echo "status block is up to date"; else
      echo "spec/14-implementation-status.md is stale: run scripts/generate-status.sh" >&2; exit 1; fi ;;
  "") cat "$tmp/new" > "$STATUS" ;;
  *) echo "usage: $0 [--check]" >&2; exit 2 ;;
esac
