#!/bin/sh
# Run the wrapper and the real CI helper with stand-ins for Podman, cargo and the service.
set -eu
HERE="$(cd "$(dirname "$0")" && pwd)"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
export calls="$work/calls"
fail() { echo "FAILED: $1" >&2; cat "$calls" >&2; exit 1; }

SVC=project-portfolio-management-service-with-rust
mkdir -p "$work/bin" "$work/repo/scripts" "$work/repo/$SVC/target/debug"
cp "$HERE/chaos-test.sh" "$HERE/ci-service.sh" "$work/repo/scripts/"
printf '#!/bin/sh\nexit 0\n' > "$work/bin/cargo"
cat > "$work/bin/node" <<'STUB'
#!/bin/sh
echo "index $PROJECT_PORTFOLIO_MANAGEMENT_SEARCH_INDEX_PATH" >> "$calls"
echo "node $*" >> "$calls"
exit "${NODE_STATUS:-0}"
STUB
cat > "$work/bin/podman" <<'STUB'
#!/bin/sh
echo "$*" >> "$calls"
case "$1" in
  image|exec) exit 0 ;;
  rm) exit "${REMOVE_STATUS:-0}" ;;
  run) exit "${UP_STATUS:-0}" ;;
  *) exit 2 ;;
esac
STUB
cat > "$work/repo/$SVC/target/debug/project-portfolio-management" <<'STUB'
#!/bin/sh
echo "service $*" >> "$calls"
exit "${MIGRATE_STATUS:-0}"
STUB
chmod +x "$work/bin"/* "$work/repo/$SVC/target/debug/project-portfolio-management"

run() {
  : > "$calls"
  env TMPDIR="$work" PATH="$work/bin:$PATH" CI_PG_CONTAINER=unrelated TEST_DB_PORT=55432 "$@" sh "$work/repo/scripts/chaos-test.sh" --db-container unrelated --database-url unrelated
}
own() {
  name=$(sed -n 's/^run -d --name \(ppm-chaos-[a-zA-Z0-9]*\) .*127.0.0.1:55432:5432 .*/\1/p' "$calls")
  [ -n "$name" ] || fail "$1: wrong database"
  if grep -E '^(rm|exec|run) ' "$calls" | grep -vE " $name( |$)"; then fail "$1: another container"; fi
  [ "$(tail -1 "$calls")" = "rm --ignore -fv $name" ] || fail "$1: missing cleanup"
  [ ! -e "$work/$name" ] || fail "$1: leftover index"
}
run || fail "the script stopped"
own "a run"
grep -q "^exec $name pg_isready -h 127.0.0.1 " "$calls" || fail "no TCP readiness check"
grep -q "^node .*--db-container unrelated --database-url unrelated .*--database-url .*:55432/.*--db-container $name$" "$calls" || fail "wrong fault target"
grep -Fxq "index $work/$name/search-index" "$calls" || fail "shared index"
if run REMOVE_STATUS=1; then fail "a failed cleanup passed"; fi
own "a failed cleanup"
if run NODE_STATUS=1; then fail "a failed chaos test passed"; fi
own "a failed run"
if run MIGRATE_STATUS=1; then fail "a failed migration passed"; fi
own "a failed migration"
if run UP_STATUS=1; then fail "a database that did not start passed"; fi
own "a database that did not start"
if grep -Eq '^(node|service) ' "$calls"; then fail "continued after startup failed"; fi
echo "CHAOS ISOLATION TEST PASSED"
