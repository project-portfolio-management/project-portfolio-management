#!/usr/bin/env python3
"""Fail unless one pnpm version, `packageManager` in the UI's and the site's package.json, is what everything uses (AG-15).

    python3 scripts/check-pnpm-version.py              # check
    python3 scripts/check-pnpm-version.py --self-test  # plant each fault and see it found
"""
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PACKAGES = ("project-portfolio-management-ui-with-svelte", "project-portfolio-management.github.io")


def problems(managers: dict[str, str | None], workflows: dict[str, str], containerfile: str) -> list[str]:
    bad = [f"{name}/package.json: packageManager is {m}, not an exact pnpm@x.y.z" for name, m in managers.items() if not re.fullmatch(r"pnpm@\d+\.\d+\.\d+", m or "")]
    if len(set(managers.values())) > 1:
        bad.append(f"packageManager differs: {managers}")
    for name, text in workflows.items():
        for step in re.split(r"\n(?=\s*- )", text):
            if "pnpm/action-setup@" in step and re.search(r"^\s+version:", step, re.MULTILINE):
                bad.append(f"{name}: pnpm/action-setup names its own version; use package_json_file")
    if re.search(r"pnpm@\d", containerfile) or "packageManager" not in containerfile:
        bad.append("the UI's Containerfile does not take pnpm's version from packageManager")
    return bad


def self_test() -> None:
    same = {"a": "pnpm@1.2.3", "b": "pnpm@1.2.3"}
    setup = "steps:\n      - uses: pnpm/action-setup@abc # v6\n        with:\n          {}\n      - run: x\n"
    ok = {"ci.yml": setup.format("package_json_file: a/package.json")}
    docker = "RUN npm install --global $(node -p packageManager)"
    assert problems(same, ok, docker) == []
    assert problems({"a": "pnpm@1.2.3", "b": "pnpm@1.2.4"}, ok, docker)
    assert problems({"a": "pnpm@1", "b": "pnpm@1"}, ok, docker)
    assert problems({"a": None}, ok, docker)
    assert problems(same, {"ci.yml": setup.format("version: 11")}, docker)
    assert problems(same, ok, "RUN npm install --global pnpm@1.2.3")
    print("self-test passed")


def main() -> int:
    if "--self-test" in sys.argv[1:]:
        self_test()
        return 0
    managers = {p: json.loads((ROOT / p / "package.json").read_text()).get("packageManager") for p in PACKAGES}
    folders = (ROOT / ".github" / "workflows", ROOT / PACKAGES[1] / ".github" / "workflows")
    workflows = {str(f.relative_to(ROOT)): f.read_text() for d in folders for f in sorted(d.glob("*.y*ml"))}
    bad = problems(managers, workflows, (ROOT / PACKAGES[0] / "Containerfile").read_text())
    for line in bad:
        print(line)
    print(f"{len(bad)} problem(s)" if bad else f"one pnpm version: {managers[PACKAGES[0]]}")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
