#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/11/25 14:25:02.196042
Revised: 2026/11/26 15:30:47.117102

Tests for tools/gh_cli.py, with gh itself replaced. Run: python -m unittest discover -s tools
"""

import re
import subprocess
import unittest
from pathlib import Path
from unittest import mock

import gh_cli


class RunGhTests(unittest.TestCase):
    def run_with(self, status: int, printed: str, complained: str) -> str:
        done = subprocess.CompletedProcess(["gh"], status, printed, complained)
        with mock.patch("gh_cli.subprocess.run", return_value=done) as run:
            answer = gh_cli.run_gh(["api", "x"])
        self.assertEqual(run.call_args.args[0], ["gh", "api", "x"])
        return answer

    def test_what_gh_prints_is_the_answer(self) -> None:
        self.assertEqual(self.run_with(0, "[]\n", "a notice"), "[]\n")

    def test_a_refusal_carries_ghs_own_words(self) -> None:
        with self.assertRaisesRegex(gh_cli.GhError, "no attestations found"):
            self.run_with(1, "", "no attestations found\n")

    def test_a_refusal_without_words_carries_the_status(self) -> None:
        with self.assertRaisesRegex(gh_cli.GhError, "status 4"):
            self.run_with(4, "", "")

    def test_a_missing_gh_is_a_refusal(self) -> None:
        missing = mock.patch("gh_cli.subprocess.run", side_effect=FileNotFoundError)
        with missing, self.assertRaisesRegex(gh_cli.GhError, "couldn't be started"):
            gh_cli.run_gh(["api"])

    def test_a_stalled_gh_is_a_refusal(self) -> None:
        stalled = mock.patch(
            "gh_cli.subprocess.run",
            side_effect=subprocess.TimeoutExpired(["gh"], gh_cli.GH_TIMEOUT_SECONDS),
        )
        with stalled, self.assertRaisesRegex(gh_cli.GhError, "didn't answer"):
            gh_cli.run_gh(["release", "upload"])


class TimeoutTests(unittest.TestCase):
    def test_a_stalled_gh_ends_before_the_job_that_runs_it(self) -> None:
        # The limit was 20 minutes in a 15-minute job, so the runner cancelled the job first and
        # the log never said why.
        workflow = (
            Path(__file__).resolve().parent.parent / ".github/workflows/release.yml"
        )
        publish = workflow.read_text(encoding="utf-8").split("\n  publish:", 1)[1]
        minutes = re.search(r"timeout-minutes: (\d+)", publish)
        self.assertIsNotNone(minutes)
        self.assertLess(gh_cli.GH_TIMEOUT_SECONDS, int(minutes.group(1)) * 60)


if __name__ == "__main__":
    unittest.main()
