#!/usr/bin/env python3
"""Non-publishing unit tests for scripts/check-release-ci.py (PR-1).

Covers the required cases: successful, absent, pending, failed, cancelled and
different-commit runs, and a run that is not a push to main.
"""

from __future__ import annotations

import importlib.util
import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SCRIPT = ROOT / "scripts" / "check-release-ci.py"

spec = importlib.util.spec_from_file_location("check_release_ci", SCRIPT)
assert spec and spec.loader
mod = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mod)

SHA = "a" * 40
OTHER_SHA = "b" * 40


class CheckReleaseCiTests(unittest.TestCase):
    def test_successful_run_passes(self) -> None:
        runs = [
            {
                "run_number": 42,
                "event": "push",
                "head_branch": "main",
                "head_sha": SHA,
                "status": "completed",
                "conclusion": "success",
                "html_url": "https://github.com/org/repo/actions/runs/42",
            }
        ]
        winner, reason = mod.select_passing_run(runs, SHA)
        self.assertIsNotNone(winner)
        self.assertEqual(reason, "ok")
        self.assertEqual(
            winner["html_url"], "https://github.com/org/repo/actions/runs/42"
        )

    def test_absent_runs_refused(self) -> None:
        winner, reason = mod.select_passing_run([], SHA)
        self.assertIsNone(winner)
        self.assertIn("no CI workflow runs found", reason)

    def test_pending_and_in_progress_runs_refused(self) -> None:
        for status in ("queued", "in_progress", "pending"):
            runs = [
                {
                    "run_number": 10,
                    "event": "push",
                    "head_branch": "main",
                    "head_sha": SHA,
                    "status": status,
                    "conclusion": None,
                }
            ]
            winner, reason = mod.select_passing_run(runs, SHA)
            self.assertIsNone(winner, status)
            self.assertIn(status, reason)

    def test_failed_run_refused(self) -> None:
        runs = [
            {
                "run_number": 11,
                "event": "push",
                "head_branch": "main",
                "head_sha": SHA,
                "status": "completed",
                "conclusion": "failure",
            }
        ]
        winner, reason = mod.select_passing_run(runs, SHA)
        self.assertIsNone(winner)
        self.assertIn("failure", reason)

    def test_cancelled_run_refused(self) -> None:
        runs = [
            {
                "run_number": 12,
                "event": "push",
                "head_branch": "main",
                "head_sha": SHA,
                "status": "completed",
                "conclusion": "cancelled",
            }
        ]
        winner, reason = mod.select_passing_run(runs, SHA)
        self.assertIsNone(winner)
        self.assertIn("cancelled", reason)

    def test_different_commit_success_refused(self) -> None:
        runs = [
            {
                "run_number": 99,
                "event": "push",
                "head_branch": "main",
                "head_sha": OTHER_SHA,
                "status": "completed",
                "conclusion": "success",
                "html_url": "https://github.com/org/repo/actions/runs/99",
            }
        ]
        winner, reason = mod.select_passing_run(runs, SHA)
        self.assertIsNone(winner)
        self.assertIn("no CI run matches commit", reason)

    def test_only_a_push_run_on_main_counts(self) -> None:
        def run(event: str, branch: str) -> dict:
            return {"run_number": 5, "head_sha": SHA, "status": "completed", "conclusion": "success",
                    "event": event, "head_branch": branch}

        for event, branch in (("pull_request", "main"), ("workflow_dispatch", "main"), ("push", "feature")):
            winner, reason = mod.select_passing_run([run(event, branch)], SHA)
            self.assertIsNone(winner, f"{event} on {branch}")
            self.assertIn(f"no push run on main for commit {SHA[:12]} (found: {event} on {branch})", reason)
        winner, _ = mod.select_passing_run([run("pull_request", "x"), run("push", "main")], SHA)
        self.assertEqual(winner["event"], "push")

    def test_cli_offline_file_mode(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            p = Path(td) / "runs.json"
            p.write_text(
                json.dumps(
                    {
                        "workflow_runs": [
                            {
                                "run_number": 7,
                                "event": "push",
                                "head_branch": "main",
                                "head_sha": SHA,
                                "status": "completed",
                                "conclusion": "success",
                                "html_url": "https://github.com/org/repo/actions/runs/7",
                            }
                        ]
                    }
                ),
                encoding="utf-8",
            )
            ok = subprocess.run(
                [
                    sys.executable,
                    str(SCRIPT),
                    "--repo",
                    "org/repo",
                    "--sha",
                    SHA,
                    "--runs-json",
                    str(p),
                ],
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(ok.returncode, 0, ok.stderr)
            self.assertEqual(
                ok.stdout.strip(), "https://github.com/org/repo/actions/runs/7"
            )

            bad = subprocess.run(
                [
                    sys.executable,
                    str(SCRIPT),
                    "--repo",
                    "org/repo",
                    "--sha",
                    OTHER_SHA,
                    "--runs-json",
                    str(p),
                ],
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertNotEqual(bad.returncode, 0)
            self.assertIn("no CI run matches commit", bad.stderr)


if __name__ == "__main__":
    unittest.main()
