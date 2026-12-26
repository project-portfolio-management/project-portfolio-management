#!/usr/bin/env python3
"""Fail if a tracked lockfile is not in the vulnerability scan's list in ci.yml, or the list names one that is not tracked (AG-13).

The `osv` job names each lockfile, so a new one is not scanned until someone adds it.

    python3 scripts/check-lockfiles-scanned.py              # check
    python3 scripts/check-lockfiles-scanned.py --self-test  # leave one out and see it found
"""
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
NAMES = ("Cargo.lock", "pnpm-lock.yaml", "package-lock.json", "yarn.lock", "gradle.lockfile")


def problems(tracked: set[str], workflow: str) -> list[str]:
    scanned = set(re.findall(r"^\s*--lockfile=(\S+?)(?:\s+\\)?\s*$", workflow, re.MULTILINE))
    return [f"{f} is tracked and not scanned: add --lockfile={f} to the osv job in ci.yml" for f in sorted(tracked - scanned)] + [
        f"{f} is scanned and not tracked: remove it from the osv job in ci.yml" for f in sorted(scanned - tracked)
    ]


def main() -> int:
    if "--self-test" in sys.argv[1:]:
        listed = "            --lockfile=a/Cargo.lock\n"
        assert problems({"a/Cargo.lock"}, listed) == []
        assert len(problems({"a/Cargo.lock", "b/pnpm-lock.yaml"}, listed)) == 1
        assert len(problems(set(), listed)) == 1
        print("self-test passed")
        return 0
    files = subprocess.run(["git", "ls-files", "-z"], cwd=ROOT, capture_output=True, text=True, check=True).stdout.split("\0")
    tracked = {f for f in files if Path(f).name in NAMES}
    bad = problems(tracked, (ROOT / ".github/workflows/ci.yml").read_text())
    for line in bad:
        print(line)
    print(f"{len(bad)} problem(s)" if bad else f"all {len(tracked)} lockfiles are scanned")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
