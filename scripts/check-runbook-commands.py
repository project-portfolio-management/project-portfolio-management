#!/usr/bin/env python3
"""Fail if a document runs a command in the `api` container of the Compose stack without `--no-deps` (AU-184).

`api` depends on the one-shot `migrate` job, so `podman compose run --rm api ...` applies every pending migration before the
command itself starts, even when the command only looks (`db status`, `doctor`, a dry run). With `--no-deps` it does not. Where the
migrations are wanted, a document says so by name: `podman compose run --rm migrate`.

    python3 scripts/check-runbook-commands.py              # check every document in the repository
    python3 scripts/check-runbook-commands.py --self-test  # plant such a command and see it found
"""
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
# Records of what was done or found, not instructions.
HISTORY = re.compile(r"(^|/)(CHANGELOG|tasks|plan)\.md$|^docs/audits/")
# `compose run`, its options (some take a value; a line may end in a backslash or simply wrap), then the service.
VALUE = r"(?:-[evuwp]|--(?:env|volume|user|workdir|publish|entrypoint|name|label))"
RUN = re.compile(rf"compose\s+(?:(?:-f|--profile|-p|--env-file)\s+\S+\s+)*run((?:\s+(?:{VALUE}\s+\S+|-\S+|\\))*)\s+(api(?:-[a-z-]+)?)(?=[\s`]|$)")


def problems(text: str) -> list[int]:
    """The line numbers of the commands that would run the migrations first."""
    return [text.count("\n", 0, m.start()) + 1 for m in RUN.finditer(text) if "--no-deps" not in m.group(1).split()]


def self_test() -> int:
    for bad in (
        "podman compose run --rm api /app/x db status",
        "in the image, `podman compose run --rm api\n/app/x task retention_purge`",
        "docker compose -f compose.yaml run --rm -v \"$PWD:/exports\" \\\n  api /app/x",
        "podman compose run --rm migrate\npodman compose run --rm api-dev-insecure /app/x",
    ):
        assert len(problems(bad)) == 1, f"not found: {bad!r}"
    for good in (
        "podman compose run --rm --no-deps api /app/x db status",
        "podman compose run --rm --no-deps -v \"$PWD:/exports\" api /app/x",
        "podman compose run --rm migrate   # then start the api",
        "podman compose up -d --wait api",
    ):
        assert problems(good) == [], f"wrongly found: {good!r}"
    assert problems("one\ntwo\npodman compose run --rm api x") == [3], "the line number is wrong"
    print("self-test: ok (planted commands without --no-deps and they were found)")
    return 0


def main() -> int:
    if "--self-test" in sys.argv:
        return self_test()
    listed = subprocess.run(["git", "ls-files", "-z", "*.md"], cwd=ROOT, check=True, capture_output=True, text=True).stdout
    bad = 0
    for name in filter(None, listed.split("\0")):
        if HISTORY.search(name) or not (ROOT / name).is_file():
            continue
        for line in problems((ROOT / name).read_text(encoding="utf-8")):
            print(f"{name}:{line}: `compose run` of the api service without --no-deps applies the migrations first")
            bad += 1
    if bad:
        return 1
    print("no document runs the migrations by looking")
    return 0


if __name__ == "__main__":
    sys.exit(main())
