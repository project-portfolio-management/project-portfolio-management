#!/usr/bin/env python3
"""Print the commit that CI's mutation jobs compare with (AU-155): what has changed since a commit that passed.

- A pull request: its base branch.
- A push: the newest commit on `main` whose push run of ci.yml passed and that is an ancestor of HEAD. Comparing with the push
  before, as until 2026-12-23, let the next push forget a surviving mutant, and a run cancelled by the next push was never made up.
- No such run in the last 100: the commit before the push, or HEAD's parent. This is said on stderr.

A question that GitHub does not answer after three tries fails the job: a guess would hide what the check is for.

    BASE_REF= BEFORE= GITHUB_REPOSITORY=owner/repo GH_TOKEN=… python3 scripts/mutation-base.py
    python3 scripts/mutation-base.py --self-test
"""
import json
import os
import subprocess
import sys
import time
import urllib.request
from collections.abc import Callable

ZERO = "0" * 40


def git(*args: str) -> bool:
    return subprocess.run(["git", *args], capture_output=True, check=False).returncode == 0


def is_ancestor(sha: str) -> bool:
    return git("cat-file", "-e", f"{sha}^{{commit}}") and git("merge-base", "--is-ancestor", sha, "HEAD")


def passed_runs(repo: str, token: str) -> list[dict]:
    api = os.environ.get("GITHUB_API_URL", "https://api.github.com").rstrip("/")
    url = f"{api}/repos/{repo}/actions/workflows/ci.yml/runs?branch=main&event=push&status=success&per_page=100"
    headers = {"Accept": "application/vnd.github+json", "User-Agent": "ppm-mutation-base"}
    if token:
        headers["Authorization"] = f"Bearer {token}"
    for wait in (5, 20, None):
        try:
            with urllib.request.urlopen(urllib.request.Request(url, headers=headers), timeout=30) as answer:
                return json.loads(answer.read())["workflow_runs"]
        except (OSError, ValueError, KeyError) as error:
            if wait is None:
                raise SystemExit(f"mutation-base: GitHub did not say which runs passed: {error}") from error
            time.sleep(wait)
    raise AssertionError("not reached")


def base_of(base_ref: str, before: str, runs: Callable[[], list[dict]], ancestor: Callable[[str], bool]) -> tuple[str, str]:
    """(the commit or branch to compare with, why)."""
    if base_ref:
        return f"origin/{base_ref}", "the base of the pull request"
    for run in runs():
        # The query asks for these already; an answer that ignores a filter must not widen the choice.
        passed = run.get("conclusion") == "success" and run.get("event") == "push" and run.get("head_branch") == "main"
        if passed and ancestor(run["head_sha"]):
            return run["head_sha"], "the last commit that passed CI"
    if before and before != ZERO and ancestor(before):
        return before, "no passed run found: the commit before the push"
    return "HEAD^", "no passed run found: the parent"


def self_test() -> int:
    def run(sha: str, **other: str) -> dict:
        return {"head_sha": sha, "conclusion": "success", "event": "push", "head_branch": "main", **other}

    here = {"passed", "older", "before"}.__contains__
    never = lambda: (_ for _ in ()).throw(AssertionError("asked GitHub for a pull request"))
    cases = [
        (("main", "before", never), "origin/main"),
        # The push before failed: its changes are still compared.
        (("", "before", lambda: [run("passed"), run("older")]), "passed"),
        # A run of another branch, another event, a failed one, and one that is not in this history.
        (("", "before", lambda: [run("older", head_branch="x"), run("older", event="pull_request"),
                                 run("older", conclusion="failure"), run("elsewhere"), run("passed")]), "passed"),
        (("", "before", lambda: []), "before"),
        (("", ZERO, lambda: []), "HEAD^"),
        (("", "", lambda: []), "HEAD^"),
    ]
    for (base_ref, before, runs), want in cases:
        got, why = base_of(base_ref, before, runs, here)
        assert got == want, f"got {got} ({why}), want {want}"
    print(f"self-test: ok ({len(cases)} cases)")
    return 0


def main() -> int:
    if "--self-test" in sys.argv[1:]:
        return self_test()
    env = os.environ.get
    runs = lambda: passed_runs(env("GITHUB_REPOSITORY", ""), env("GH_TOKEN", ""))
    base, why = base_of(env("BASE_REF", ""), env("BEFORE", ""), runs, is_ancestor)
    print(f"mutation-base: {base} ({why})", file=sys.stderr)
    print(base)
    return 0


if __name__ == "__main__":
    sys.exit(main())
