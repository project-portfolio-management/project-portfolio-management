#!/usr/bin/env bash
# A slow worker and an infinite loop both look like a timeout. Require a conclusive run: a timeout fails, unless it is a
# mutant listed as an endless loop, with its reason, in the workspace's .cargo/mutants-loops.txt (AU-278). A survivor
# always fails. Usage, from a Cargo workspace: ../scripts/run-mutants.sh <cargo mutants arguments>
set -uo pipefail
known=.cargo/mutants-loops.txt
[ -f "$known" ] || known=/dev/null

# Print each timeout as known or unlisted; succeed only if there is one at least and every one is listed. An entry is the
# timeout's file and mutant, the text of the source line it changes (without its indent), and the reason:
#   <file>: <mutant> @ `<source line>` # <reason>
# No line number, so an edit above the loop does not undo it; the source text, because a function can hold the same
# mutant on a line where it ends. An entry accepts one mutant: a second one like it is unlisted.
judge_timeouts() {
  awk '
    # The nth line of a file, without its indent; empty if there is none.
    function source_line(file, n,    line, i) {
      while (i < n && (getline line < file) > 0) i++
      close(file)
      if (i != n) return ""
      sub(/^[[:space:]]+/, "", line)
      sub(/[[:space:]]+$/, "", line)
      return line
    }
    FILENAME == ARGV[1] {
      if ($0 ~ /^[[:space:]]*(#|$)/) next
      if (index($0, " # ") == 0) { print "::error::Loop entry with no reason: " $0; bad = 1; next }
      from = index($0, " @ `")
      to = index($0, "` # ")
      if (from == 0 || to < from + 4) { print "::error::Loop entry with no source line: " $0; bad = 1; next }
      allowed[substr($0, 1, from - 1), substr($0, from + 4, to - from - 4)]++
      next
    }
    $0 == "" { next }
    {
      seen++
      name = $0
      text = ""
      if (match($0, /:[0-9]+:[0-9]+: /)) {
        split(substr($0, RSTART + 1), at, ":")
        text = source_line(substr($0, 1, RSTART - 1), at[1] + 0)
        name = substr($0, 1, RSTART - 1) ": " substr($0, RSTART + RLENGTH)
      }
      if (text != "" && allowed[name, text] > 0) { allowed[name, text]--; print "known endless loop: " $0 }
      else { print "unlisted timeout: " $0; bad = 1 }
    }
    END { exit (bad || !seen) ? 1 : 0 }
  ' "$known" mutants.out/timeout.txt
}

cargo mutants "$@"
status=$?
if [ "$status" -eq 3 ]; then
  # cargo-mutants also returns 3 for a mix of missed and timed-out mutants.
  if [ ! -f mutants.out/missed.txt ] || [ -s mutants.out/missed.txt ]; then
    echo "::error::Mutants survived, or their list is missing, in a run that also timed out."
    if [ -f mutants.out/timeout.txt ]; then cat mutants.out/timeout.txt; fi
    exit 2
  fi
  if [ -f mutants.out/timeout.txt ] && judge_timeouts; then
    echo "Every timeout is a listed endless loop, and no mutant survived."
    exit 0
  fi
  echo "::error::Mutation tests timed out. Review the logs and rerun to confirm detection."
fi
exit "$status"
