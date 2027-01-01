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

# AU-278: endless loops that were read in the code and listed with their reasons are accepted; nothing else is. An entry
# names the text of the source line too: the same mutant on another line of the same function may well end.
: > mutants.out/missed.txt
mkdir .cargo
printf '%s\n' 'fn step() {' '    let mut head = 0;' '    *indegree += 1;' '}' '' '' '' '' '    head += 1;' '' '    head += 1;' > a.rs
cat > .cargo/mutants-loops.txt <<'LIST'
# comment lines and blank lines are not entries

a.rs: replace += with *= in step @ `head += 1;` # the counter stays 0
LIST
echo "a.rs:9:10: replace += with *= in step" > mutants.out/timeout.txt
expect 0 3 "a listed endless loop passes, wherever its line is now"
grep -q "a.rs:9:10: replace" out || { echo "FAIL: the accepted loop is not named" >&2; exit 1; }
echo "a.rs:3:15: replace += with *= in step" > mutants.out/timeout.txt
expect 3 3 "the same mutant on another source line is not the listed one"
grep -q "unlisted timeout: a.rs:3:15" out || { echo "FAIL: the other line is not named" >&2; exit 1; }
echo "a.rs:99:1: replace += with *= in step" > mutants.out/timeout.txt
expect 3 3 "a line that is not there matches no entry"
printf '%s\n' "a.rs:9:10: replace += with *= in step" "a.rs:9:1: replace < with > in step" > mutants.out/timeout.txt
expect 3 3 "an unlisted timeout fails, beside a listed one"
grep -q "unlisted timeout: a.rs:9:1: replace < with > in step" out || { echo "FAIL: the unlisted timeout is not named" >&2; exit 1; }
printf '%s\n' "a.rs:9:10: replace += with *= in step" "a.rs:11:10: replace += with *= in step" > mutants.out/timeout.txt
expect 3 3 "one entry accepts one mutant, not every mutant of that name and text"
echo "a.rs:9:10: replace += with *= in step" > mutants.out/timeout.txt
echo "a.rs:2:1: missed" > mutants.out/missed.txt
expect 2 3 "a survivor fails, beside a listed loop"
: > mutants.out/missed.txt
: > mutants.out/timeout.txt
expect 3 3 "a timeout answer that names no mutant fails"
echo "a.rs:9:10: replace += with *= in step" > mutants.out/timeout.txt
echo 'a.rs: replace += with *= in step @ `head += 1;`' > .cargo/mutants-loops.txt
expect 3 3 "an entry without a reason is refused"
grep -q "no reason" out || { echo "FAIL: the missing reason is not said" >&2; exit 1; }
echo 'a.rs: replace += with *= in step # the counter stays 0' > .cargo/mutants-loops.txt
expect 3 3 "an entry without its source line is refused"
grep -q "no source line" out || { echo "FAIL: the missing source line is not said" >&2; exit 1; }

# The service's own list: every entry names a line that is in its file, and is accepted.
service="$here/../project-portfolio-management-service-with-rust"
cp "$service/.cargo/mutants-loops.txt" .cargo/mutants-loops.txt
ln -s "$service/domain" domain
: > mutants.out/timeout.txt
while IFS= read -r entry; do
  case "$entry" in '' | '#'*) continue ;; esac
  name="${entry%% @ \`*}" text="${entry#* @ \`}"
  text="${text%%\` # *}" path="${name%%: *}"
  line="$(TEXT="$text" awk '{ sub(/^[[:space:]]+/, ""); sub(/[[:space:]]+$/, "") } $0 == ENVIRON["TEXT"] { print NR; exit }' "$path")"
  [ -n "$line" ] || { echo "FAIL: $path has no line \`$text\` (a stale entry)" >&2; exit 1; }
  echo "$path:$line:1: ${name#*: }" >> mutants.out/timeout.txt
done < .cargo/mutants-loops.txt
[ -s mutants.out/timeout.txt ] || { echo "FAIL: the service's list has no entry" >&2; exit 1; }
expect 0 3 "every entry of the service's list"
echo "run-mutants: all tests passed"
