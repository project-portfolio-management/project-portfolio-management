#!/bin/sh
# scripts/chaos-test.sh touches only its own database container (AU-187): the Compose project and the container's name are its own,
# also when it fails. The container runtime, cargo and node are stand-ins that write down how they were called; nothing is started.
#
#   sh scripts/test-chaos-isolation.sh
set -eu
HERE="$(cd "$(dirname "$0")" && pwd)"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
fail() { echo "FAILED: $1" >&2; cat "$work/calls" >&2; exit 1; }

mkdir "$work/bin"
printf '#!/bin/sh\nexit 0\n' > "$work/bin/cargo"
printf '#!/bin/sh\necho "node $*" >> "%s/calls"\nexit "${NODE_STATUS:-0}"\n' "$work" > "$work/bin/node"
printf '#!/bin/sh\necho "$TEST_DB_CONTAINER: $*" >> "%s/calls"\n[ "${UP_FAILS:-0}" = 0 ] || case "$*" in *" up "*) exit 1 ;; esac\n' "$work" > "$work/bin/runtime"
chmod +x "$work/bin"/*
# The built service is called by its path; a copy of the scripts beside a stand-in keeps the real build out of it.
SVC=project-portfolio-management-service-with-rust
mkdir -p "$work/repo/scripts" "$work/repo/$SVC/target/debug"
cp "$HERE/chaos-test.sh" "$work/repo/scripts/"
printf '#!/bin/sh\nexit 0\n' > "$work/repo/$SVC/target/debug/project-portfolio-management"
chmod +x "$work/repo/$SVC/target/debug/project-portfolio-management"

run() { : > "$work/calls"; env PATH="$work/bin:$PATH" RUNTIME=runtime "$@" sh "$work/repo/scripts/chaos-test.sh" > /dev/null 2>&1; }
own() {
  name="$(sed -n 's/^\(ppm-chaos-[0-9]*\)-db: .*/\1/p' "$work/calls" | sort -u)"
  [ "$(printf '%s\n' "$name" | grep -c .)" = 1 ] || fail "$1: not one name of its own"
  ! grep ' compose ' "$work/calls" | grep -vq -- "-p $name " || fail "$1: a Compose command on another project"
  grep -q -- "-p $name .* down -v" "$work/calls" || fail "$1: its container was left behind"
}
run || fail "the script stopped"
own "a run"
grep -q "^node .*--db-container $name-db" "$work/calls" || fail "the faults go to another container"
if run NODE_STATUS=1; then fail "a failed chaos test passed"; fi
own "a failed run"
if run UP_FAILS=1; then fail "a database that did not start passed"; fi
own "a database that did not start"
grep -q 'container_name: ${TEST_DB_CONTAINER:-' "$HERE/../$SVC/compose.test.yaml" || fail "compose.test.yaml does not take the name"
echo "CHAOS ISOLATION TEST PASSED"
