#!/usr/bin/env python3
"""Fail if a job in `.github/workflows/ci.yml`, `mobile.yml` or `release.yml` has no `timeout-minutes` (RE-29).

GitHub's default is 360 minutes, so a hung test or a stuck download can hold a runner, and a green result, for six hours. Each
job states how long it may take, a few times its real duration (see the figures in tasks.md, RE-29).

    python3 scripts/check-job-timeouts.py              # check the three workflows
    python3 scripts/check-job-timeouts.py --self-test  # plant a job with no timeout and see it found
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
WORKFLOWS = [ROOT / ".github" / "workflows" / name for name in ("ci.yml", "mobile.yml", "release.yml", "container-rescan.yml")]


def jobs_without_timeout(text: str) -> list[str]:
    """Names of the jobs under `jobs:` that have no `timeout-minutes:` at the job level."""
    lines = text.split("\n")
    try:
        start = lines.index("jobs:")
    except ValueError:
        return ["(no `jobs:` section)"]
    heads = [(m.group(1), n) for n, l in enumerate(lines) if n > start and (m := re.match(r"^  ([A-Za-z0-9_-]+):\s*$", l))]
    ends = [n for _, n in heads[1:]] + [len(lines)]
    missing = []
    for (name, begin), end in zip(heads, ends):
        if not any(re.match(r"^    timeout-minutes:\s*\S", l) for l in lines[begin:end]):
            missing.append(name)
    return missing


def self_test() -> int:
    good = "jobs:\n  a:\n    runs-on: x\n    timeout-minutes: 5\n    steps: []\n"
    bad = good + "  b:\n    runs-on: x\n    steps: []\n"
    assert jobs_without_timeout(good) == [], "a job with a timeout was reported"
    assert jobs_without_timeout(bad) == ["b"], "a job with no timeout was not reported"
    print("self-test: ok (planted a job with no timeout and it was found)")
    return 0


def main() -> int:
    if "--self-test" in sys.argv:
        return self_test()
    bad = False
    for workflow in WORKFLOWS:
        missing = jobs_without_timeout(workflow.read_text())
        if missing:
            print(f"{workflow.relative_to(ROOT)}: no timeout-minutes on: {', '.join(missing)}")
            bad = True
    if bad:
        return 1
    print("every job in ci.yml and release.yml has a timeout")
    return 0


if __name__ == "__main__":
    sys.exit(main())
