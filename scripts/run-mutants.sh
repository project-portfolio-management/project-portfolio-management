#!/usr/bin/env bash
# A slow worker and an infinite loop both look like a timeout. Require a conclusive run.
set -uo pipefail
cargo mutants "$@"
status=$?
if [ "$status" -eq 3 ]; then
  echo "::error::Mutation tests timed out. Review the logs and rerun to confirm detection."
  if [ -f mutants.out/timeout.txt ]; then cat mutants.out/timeout.txt; fi
  # cargo-mutants also returns 3 for a mix of missed and timed-out mutants.
  if [ ! -f mutants.out/missed.txt ] || [ -s mutants.out/missed.txt ]; then exit 2; fi
fi
exit "$status"
