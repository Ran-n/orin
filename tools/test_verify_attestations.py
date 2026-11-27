#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/11/25 14:20:30.586368
Revised: 2026/11/26 15:30:47.175610

Tests for tools/verify_attestations.py, with a stand-in for gh. Run: python -m unittest discover -s tools
"""

import hashlib
import json
import re
import tempfile
import unittest
from pathlib import Path

import verify_attestations
from gh_cli import GhError

ROOT = Path(__file__).resolve().parent.parent
TAG = "v0.4.0"
BYTES = b"a release binary"


def report(*subjects: tuple[str, bytes]) -> str:
    """gh's report of one attestation of files with these names and bytes."""
    listed = [
        {"name": name, "digest": {"sha256": hashlib.sha256(content).hexdigest()}}
        for name, content in subjects
    ]
    return json.dumps([{"verificationResult": {"statement": {"subject": listed}}}])


class StandIn:
    """A gh that records what it was asked and prints `answer`, or fails with it."""

    def __init__(self, answer: str | GhError) -> None:
        self.answer = answer
        self.asked: list[list[str]] = []

    def __call__(self, arguments: list[str]) -> str:
        self.asked.append(arguments)
        if isinstance(self.answer, GhError):
            raise self.answer
        return self.answer


class VerifyAttestationsTests(unittest.TestCase):
    def setUp(self) -> None:
        self.scratch = tempfile.TemporaryDirectory()
        self.asset = Path(self.scratch.name) / "orin-0.4.0-linux-x86_64-portable"
        self.asset.write_bytes(BYTES)

    def tearDown(self) -> None:
        self.scratch.cleanup()

    def status(self, gh: StandIn) -> int:
        return verify_attestations.main([TAG, str(self.asset)], gh)

    def assert_refused(self, gh: StandIn, reason: str) -> None:
        with self.assertLogs("verify_attestations", level="ERROR") as logs:
            self.assertEqual(self.status(gh), 1)
        self.assertIn(reason, logs.output[0])

    def test_an_asset_attested_under_its_own_name_passes(self) -> None:
        self.assertEqual(self.status(StandIn(report((self.asset.name, BYTES)))), 0)

    def test_gh_is_asked_for_the_workflow_and_the_tag(self) -> None:
        # With only `--repo`, any file of any release passed.
        gh = StandIn(report((self.asset.name, BYTES)))
        self.status(gh)
        asked = " ".join(gh.asked[0])
        self.assertIn("--repo Ran-n/orin ", asked)
        self.assertIn(
            "--signer-workflow Ran-n/orin/.github/workflows/release.yml ", asked
        )
        self.assertIn("--source-ref refs/tags/v0.4.0 ", asked)

    def test_bytes_attested_under_another_name_are_refused(self) -> None:
        # Another system's asset of the same tag passes gh, which compares only the bytes.
        gh = StandIn(report(("orin-0.4.0-macos-aarch64-portable", BYTES)))
        self.assert_refused(gh, "orin-0.4.0-macos-aarch64-portable")

    def test_a_name_attested_for_other_bytes_is_refused(self) -> None:
        # One attestation lists every file of its build.
        gh = StandIn(
            report((self.asset.name, b"other"), ("orin-0.4.0-linux-x86_64", BYTES))
        )
        self.assert_refused(gh, "attested as orin-0.4.0-linux-x86_64")

    def test_both_names_of_the_same_bytes_pass(self) -> None:
        gh = StandIn(
            report(("orin-0.4.0-linux-x86_64", BYTES), (self.asset.name, BYTES))
        )
        self.assertEqual(self.status(gh), 0)

    def test_an_attestation_gh_refuses_is_refused(self) -> None:
        self.assert_refused(StandIn(GhError("no attestations found")), "no attest")

    def test_an_answer_that_cannot_be_read_is_refused(self) -> None:
        for answer in ["", "{}", "[1]", '[{"verificationResult": {}}]']:
            with self.subTest(answer=answer):
                self.assert_refused(StandIn(answer), "couldn't be read")

    def test_one_bad_asset_fails_the_run_and_the_rest_are_still_checked(self) -> None:
        other = self.asset.with_name("orin-0.4.0-other")
        other.write_bytes(BYTES)
        gh = StandIn(report((self.asset.name, BYTES)))
        with self.assertLogs("verify_attestations", level="INFO") as logs:
            status = verify_attestations.main([TAG, str(other), str(self.asset)], gh)
        self.assertEqual(status, 1)
        self.assertEqual(len(logs.output), 2)

    def test_a_missing_asset_is_refused_without_asking_gh(self) -> None:
        self.asset.unlink()
        gh = StandIn("[]")
        with self.assertLogs("verify_attestations", level="ERROR"):
            self.assertEqual(self.status(gh), 1)
        self.assertEqual(gh.asked, [])

    def test_wrong_arguments_are_refused(self) -> None:
        for arguments in [[], [TAG], ["0.4.0", "asset"], ["v0.4", "asset"]]:
            with self.subTest(arguments=arguments), self.assertLogs(level="ERROR"):
                gh = StandIn("[]")
                self.assertEqual(verify_attestations.main(arguments, gh), 2)
                self.assertEqual(gh.asked, [])


class DocumentationTests(unittest.TestCase):
    def test_the_release_steps_use_the_script(self) -> None:
        # A bare `gh attestation verify --repo` there would let an older build be signed again.
        steps = (ROOT / "docs" / "development.md").read_text(encoding="utf-8")
        self.assertIn("python tools/verify_attestations.py vX.Y.Z", steps)
        self.assertNotIn("gh attestation verify", steps)

    def test_the_readme_command_asks_for_the_workflow_and_the_tag(self) -> None:
        readme = (ROOT / "README.md").read_text(encoding="utf-8")
        commands = re.findall(r"gh attestation verify[^`\n]*", readme)
        asset = Path("<file>")
        expected = verify_attestations.arguments_for(asset, "v<version>")
        self.assertEqual(commands, [" ".join(["gh", *expected[:-2]])])


if __name__ == "__main__":
    unittest.main()
