#!/bin/sh
# Chaos test of the service against a real Postgres: see scripts/chaos-test.mjs for what it breaks and checks.
#
#   scripts/chaos-test.sh [--seconds 60] [--workers 8] [--seed N]
#
# Needs Node 22+, Rust and Podman. Use a disposable CI database separate from any Compose project.
set -eu
cd "$(dirname "$0")/.."
TEST_DB_PORT="${TEST_DB_PORT:-5439}"
SVC=project-portfolio-management-service-with-rust
export DB_URL="postgres://postgres:postgres@127.0.0.1:${TEST_DB_PORT}/project_portfolio_management_test"

( cd "$SVC" && cargo build --quiet )
BIN="$PWD/$SVC/target/debug/project-portfolio-management"

scratch=$(mktemp -d "${TMPDIR:-/tmp}/ppm-chaos-XXXXXXXXXX")
export CI_PG_CONTAINER="${scratch##*/}"
export PROJECT_PORTFOLIO_MANAGEMENT_SEARCH_INDEX_PATH="$scratch/search-index"
cleanup() {
  status=$?
  trap - EXIT HUP INT TERM
  podman rm --ignore -fv "$CI_PG_CONTAINER" >&2 || status=1
  rm -rf "$scratch" || status=1
  exit "$status"
}
trap cleanup EXIT
trap 'exit 1' HUP INT TERM
scripts/ci-service.sh postgres-up project_portfolio_management_test "$TEST_DB_PORT" >&2

( cd "$SVC" && APP_ENV=container-dev "$BIN" db migrate >/dev/null )
# Fixed targets come last because the command parser uses the last value of each option.
node scripts/chaos-test.mjs --report "${CHAOS_REPORT:-chaos-report.json}" "$@" \
  --runtime podman --service "$BIN" --service-dir "$SVC" --database-url "$DB_URL" --db-container "$CI_PG_CONTAINER"

