#!/usr/bin/env bash
# Tests for scripts/run-mutants.sh, with a stand-in for cargo. Usage: bash scripts/test-run-mutants.sh
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
tmp="$(mktemp -d "${TMPDIR:-/tmp}/ppm-run-mutants-test.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT
printf '#!/bin/sh\necho "$*" > args\nexit "$ANSWER"\n' > "$tmp/cargo" && chmod +x "$tmp/cargo"
cd "$tmp" && mkdir mutants.out && echo "a.rs:1:1: hung" > mutants.out/timeout.txt

expect() { # expected exit, cargo's answer, what is tested
  local got=0
  ANSWER=$2 PATH="$tmp:$PATH" bash "$here/run-mutants.sh" --shard 0/6 > out || got=$?
  [ "$got" -eq "$1" ] || { echo "FAIL: $3: exit $got, expected $1" >&2; exit 1; }
}
: > mutants.out/missed.txt
expect 0 0 "all caught"
[ "$(cat args)" = "mutants --shard 0/6" ] || { echo "FAIL: the arguments are not passed on" >&2; exit 1; }
expect 3 3 "timeouts alone are inconclusive"
grep -q "a.rs:1:1: hung" out || { echo "FAIL: the hung mutant is not named" >&2; exit 1; }
expect 2 2 "missed"
expect 4 4 "the tests fail without a mutant"
echo "a.rs:2:1: missed" > mutants.out/missed.txt
expect 2 3 "missed and hung"
rm mutants.out/missed.txt
expect 2 3 "no list of missed mutants"
echo "run-mutants: all tests passed"
