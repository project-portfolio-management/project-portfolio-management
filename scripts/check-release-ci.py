#!/usr/bin/env python3
"""Gate release publication on a passing CI run for the tagged commit (PR-1).

Queries GitHub's workflow-runs API for `workflow` filtered by `head_sha` and
verifies that at least one completed run for the exact commit concluded with
`success`. Only a push run on `main` counts (AU-155): a pull request's run tests
a merge that may never have been made, and may come from a fork.

Exits 0 and prints the winning run's `html_url` to stdout on pass; exits 1 with
a clear reason on stderr otherwise.
"""

from __future__ import annotations

import argparse
import json
import os
import sys
import urllib.error
import urllib.parse
import urllib.request
from typing import Any


def select_passing_run(
    runs: list[dict[str, Any]],
    expected_sha: str,
) -> tuple[dict[str, Any] | None, str]:
    """Return `(run, reason)` for the first completed successful run matching `expected_sha`."""
    expected = expected_sha.strip().lower()
    if not expected:
        return None, "expected commit SHA is empty"

    matching = [
        r for r in runs if str(r.get("head_sha", "")).strip().lower() == expected
    ]
    if not matching:
        if runs:
            seen = sorted({str(r.get("head_sha", ""))[:12] for r in runs})
            return (
                None,
                f"no CI run matches commit {expected[:12]} (found runs only for: {', '.join(seen)})",
            )
        return None, f"no CI workflow runs found for commit {expected[:12]}"

    filtered = [
        r for r in matching if r.get("event") == "push" and r.get("head_branch") == "main"
    ]
    if not filtered:
        kinds = sorted({f"{r.get('event')} on {r.get('head_branch')}" for r in matching})
        return None, f"no push run on main for commit {expected[:12]} (found: {', '.join(kinds)})"

    for run in filtered:
        if run.get("status") == "completed" and run.get("conclusion") == "success":
            return run, "ok"

    states = [
        f"#{r.get('run_number', '?')}({r.get('status')}/{r.get('conclusion')})"
        for r in filtered[:5]
    ]
    return (
        None,
        f"commit {expected[:12]} has no completed successful CI run: {', '.join(states)}",
    )


def fetch_runs(
    api_base: str, repo: str, workflow: str, sha: str, token: str
) -> list[dict[str, Any]]:
    query = urllib.parse.urlencode({"head_sha": sha, "per_page": 50})
    url = f"{api_base.rstrip('/')}/repos/{repo}/actions/workflows/{urllib.parse.quote(workflow, safe='')}/runs?{query}"
    headers = {
        "Accept": "application/vnd.github+json",
        "X-GitHub-Api-Version": "2022-11-28",
        "User-Agent": "ppm-release-ci-gate",
    }
    if token:
        headers["Authorization"] = f"Bearer {token}"
    req = urllib.request.Request(url, headers=headers)
    with urllib.request.urlopen(req, timeout=30) as resp:
        data = json.loads(resp.read().decode("utf-8"))
    runs = data.get("workflow_runs")
    if not isinstance(runs, list):
        raise ValueError("GitHub API response missing workflow_runs list")
    return runs


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo", required=True, help="owner/repo")
    parser.add_argument("--sha", required=True, help="40-char commit SHA of the tag")
    parser.add_argument(
        "--workflow", default="ci.yml", help="workflow file name (default: ci.yml)"
    )
    parser.add_argument(
        "--api-base",
        default=os.environ.get("GITHUB_API_URL", "https://api.github.com"),
        help="GitHub REST API base URL",
    )
    parser.add_argument(
        "--runs-json",
        help="Optional local JSON file (for offline/non-publishing tests)",
    )
    args = parser.parse_args(argv)

    try:
        if args.runs_json:
            with open(args.runs_json, "r", encoding="utf-8") as fh:
                payload = json.load(fh)
            runs = payload.get("workflow_runs", [])
        else:
            token = os.environ.get("GH_TOKEN") or os.environ.get("GITHUB_TOKEN") or ""
            runs = fetch_runs(args.api_base, args.repo, args.workflow, args.sha, token)
    except (urllib.error.URLError, OSError, ValueError, json.JSONDecodeError) as exc:
        print(f"release CI gate error: {exc}", file=sys.stderr)
        return 1

    winner, reason = select_passing_run(runs, args.sha)
    if winner is None:
        print(f"release CI gate refused: {reason}", file=sys.stderr)
        return 1

    url = winner.get("html_url") or ""
    print(url)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
