#!/usr/bin/env bash
# `cargo mutants` with the arguments given, in the current directory, failing on a mutant that no test noticed.
# A mutant that makes the tests run past the time limit was noticed, and BENCHMARKS.md counts it so; but cargo-mutants then
# answers 3, with or without missed ones. So the list of missed mutants decides, and the hung ones are printed.
set -uo pipefail
cargo mutants "$@"
status=$?
[ "$status" -eq 3 ] || exit "$status"
if [ ! -f mutants.out/missed.txt ] || [ -s mutants.out/missed.txt ]; then exit 2; fi
echo "::notice::No mutant was missed. These made the tests run past the time limit:"
cat mutants.out/timeout.txt
