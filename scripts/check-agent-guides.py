#!/usr/bin/env python3
"""Fail if an agent guide is not a short rulebook that Claude Code can load (RE-25, lesson 25 of the DHCW readings).

Three checks over every tracked `AGENTS.md` outside `vendor/`:

1. a sibling `CLAUDE.md` whose only content is `@AGENTS.md` (Claude Code reads `CLAUDE.md`, not `AGENTS.md`);
2. a size limit, from today's sizes with room to spare: 12 KB for the root guide (every task reads it), 32 KB for the rest;
3. every backticked path that starts with a top-level directory or file of this repository exists.

    python3 scripts/check-agent-guides.py              # check the repository
    python3 scripts/check-agent-guides.py --self-test  # plant each fault in a temporary tree and show it is refused

Not covered: a path on a line that says it is "not in this repository"; whether a rule belongs in a guide (a review decides), a path written without backticks, or one that names a file
in a link target (the link checker has those).
"""
import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
ROOT_LIMIT = 12 * 1024
OTHER_LIMIT = 32 * 1024
PATH = re.compile(r"`([A-Za-z0-9_.-]+(?:/[A-Za-z0-9_.*<>{}-]+)+/?)`")


def guides(root: Path) -> list[Path]:
    out = subprocess.run(["git", "ls-files", "-z", "*AGENTS.md"], cwd=root, capture_output=True, text=True, check=True).stdout
    return [root / f for f in out.split("\0") if f and not f.startswith("vendor/") and Path(f).name == "AGENTS.md"]


def problems(root: Path, files: list[Path]) -> list[str]:
    tops = {p.name for p in root.iterdir() if not p.name.startswith(".") and p.name not in {"target", "node_modules", "vendor"}}
    found = []
    for guide in files:
        rel = guide.relative_to(root)
        sibling = guide.with_name("CLAUDE.md")
        if not sibling.exists() or sibling.read_text().strip() != "@AGENTS.md":
            found.append(f"{rel}: no sibling CLAUDE.md that only holds @AGENTS.md")
        limit = ROOT_LIMIT if guide.parent == root else OTHER_LIMIT
        size = guide.stat().st_size
        if size > limit:
            found.append(f"{rel}: {size} bytes, over the {limit} limit")
        for n, line in enumerate(guide.read_text().splitlines(), 1):
            if "not in this repository" in line:
                continue  # a guide may name a path it says is elsewhere
            for path in PATH.findall(line):
                if path.split("/")[0] not in tops or any(c in path for c in "*<>{}"):
                    continue  # not a path of this repository, or a pattern
                if not (guide.parent / path).exists() and not (root / path).exists():
                    found.append(f"{rel}:{n}: `{path}` does not exist")
    return found


def self_test() -> int:
    # A hook's GIT_DIR would lead these commands, and guides(), to the real repository.
    for name in [name for name in os.environ if name.startswith("GIT_")]:
        del os.environ[name]
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        subprocess.run(["git", "init", "-q"], cwd=root, check=True)
        (root / "spec").mkdir()
        (root / "spec" / "index.md").write_text("x")
        (root / "AGENTS.md").write_text("See `spec/index.md`.\n")
        (root / "CLAUDE.md").write_text("@AGENTS.md\n")
        sub = root / "sub"
        sub.mkdir()
        (sub / "AGENTS.md").write_text("ok\n")
        (sub / "CLAUDE.md").write_text("@AGENTS.md\n")
        subprocess.run(["git", "add", "-A"], cwd=root, check=True)
        files = guides(root)
        assert problems(root, files) == [], problems(root, files)
        faults = {
            "missing sibling": lambda: (sub / "CLAUDE.md").unlink(),
            "sibling with more": lambda: (sub / "CLAUDE.md").write_text("@AGENTS.md\nmore\n"),
            "too big": lambda: (sub / "AGENTS.md").write_text("x" * (OTHER_LIMIT + 1)),
            "dead path": lambda: (root / "AGENTS.md").write_text("See `spec/gone.md`.\n"),
        }
        for name, plant in faults.items():
            plant()
            if not problems(root, files):
                print(f"self-test: fault not refused: {name}")
                return 1
            (sub / "CLAUDE.md").write_text("@AGENTS.md\n")
            (sub / "AGENTS.md").write_text("ok\n")
            (root / "AGENTS.md").write_text("See `spec/index.md`.\n")
    print("self-test: every planted fault was refused")
    return 0


def main() -> int:
    if "--self-test" in sys.argv:
        return self_test()
    found = problems(ROOT, guides(ROOT))
    for line in found:
        print(line)
    print(f"{len(found)} problem(s) in {len(guides(ROOT))} guide(s)")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
