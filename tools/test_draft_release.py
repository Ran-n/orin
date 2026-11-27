#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/11/25 14:20:39.685808
Revised: 2026/11/27 02:04:48.900790

Tests for tools/draft_release.py, with a stand-in for gh. Run: python -m unittest discover -s tools
"""

import json
import tempfile
import unittest
from pathlib import Path

import draft_release
from gh_cli import GhError

ROOT = Path(__file__).resolve().parent.parent
TAG = "v0.4.0"


def drafted(tag: str, files: list[str]) -> dict[str, object]:
    return {"tag": tag, "draft": True, "files": files}


def published(tag: str, files: list[str]) -> dict[str, object]:
    return {"tag": tag, "draft": False, "files": files}


class GitHub:
    """A gh over releases in memory: `lose` of the files never arrive, and lists lag by `lag` answers."""

    def __init__(self, releases: list[dict[str, object]] | None = None) -> None:
        self.releases = releases or []
        self.created: list[list[str]] = []
        self.lose = 0
        self.lag = 0
        self.create_fails = False

    def __call__(self, arguments: list[str]) -> str:
        if arguments[:2] == ["release", "create"]:
            return self.create(arguments)
        if arguments != draft_release.LIST_RELEASES:
            raise AssertionError(arguments)
        shown = self.releases
        if self.created and self.lag:
            self.lag -= 1
            shown = self.releases[:-1]
        return "".join(f"{json.dumps(release)}\n" for release in shown)

    def create(self, arguments: list[str]) -> str:
        self.created.append(arguments)
        notes = arguments.index("--notes-file")
        files = [Path(file).name for file in arguments[notes + 2 :]]
        self.releases.append(drafted(arguments[2], files[self.lose :]))
        if self.create_fails:
            raise GhError("the upload broke off")
        return ""


class DraftReleaseTests(unittest.TestCase):
    def setUp(self) -> None:
        self.scratch = tempfile.TemporaryDirectory()
        folder = Path(self.scratch.name)
        self.notes = folder / "notes.md"
        self.notes.write_text("notes", encoding="utf-8")
        self.dist = folder / "dist"
        self.dist.mkdir()
        for number in range(draft_release.EXPECTED_FILES):
            (self.dist / f"orin-{number:02}").write_bytes(b"x")
        self.waits: list[float] = []

    def tearDown(self) -> None:
        self.scratch.cleanup()

    def status(self, gh: GitHub, tag: str = TAG) -> int:
        arguments = [tag, "--notes", str(self.notes), str(self.dist)]
        return draft_release.main(arguments, gh, self.waits.append)

    def assert_refused(self, gh: GitHub, reason: str) -> None:
        with self.assertLogs("draft_release", level="ERROR") as logs:
            self.assertEqual(self.status(gh), 1)
        self.assertIn(reason, logs.output[0])

    def test_a_tag_without_a_release_gets_one_draft_with_every_file(self) -> None:
        gh = GitHub([published("v0.3.0", ["orin"])])
        self.assertEqual(self.status(gh), 0)
        [made] = gh.created
        self.assertEqual(made[:4], ["release", "create", TAG, "--draft"])
        self.assertNotIn("--prerelease", made)
        self.assertIn("Orin 0.4.0", made)
        self.assertEqual(len(gh.releases[-1]["files"]), draft_release.EXPECTED_FILES)

    def test_a_version_with_a_hyphen_is_a_pre_release(self) -> None:
        gh = GitHub()
        self.assertEqual(self.status(gh, "v0.4.0-rc.1"), 0)
        self.assertIn("--prerelease", gh.created[0])

    def test_a_run_after_one_that_broke_off_makes_no_second_draft(self) -> None:
        # GitHub keeps the half-filled draft and lets a second one be made beside it.
        gh = GitHub()
        gh.lose = 9
        gh.create_fails = True
        self.assert_refused(gh, "a draft of v0.4.0 may exist now")
        gh.lose = 0
        gh.create_fails = False
        self.assert_refused(gh, "already has a release")
        self.assertEqual(len(gh.created), 1)

    def test_a_failed_create_whose_listing_fails_too_still_names_the_draft(
        self,
    ) -> None:
        # The listing's failure replaced the create's, and nothing said a draft may be left.
        gh = GitHub()
        gh.create_fails = True

        def unlisted(arguments: list[str]) -> str:
            if gh.created:
                raise GhError("the list broke off")
            return gh(arguments)

        with self.assertLogs("draft_release", level="ERROR") as logs:
            arguments = [TAG, "--notes", str(self.notes), str(self.dist)]
            self.assertEqual(
                draft_release.main(arguments, unlisted, self.waits.append), 1
            )
        self.assertIn("the upload broke off", logs.output[0])
        self.assertIn("a draft of v0.4.0 may exist", logs.output[0])

    def test_a_failed_create_whose_listing_is_unreadable_still_names_the_draft(
        self,
    ) -> None:
        # A list gh printed half of raised a parse error, which lost the warning.
        gh = GitHub()
        gh.create_fails = True

        def garbled(arguments: list[str]) -> str:
            if gh.created:
                return '{"tag": "v0.4.0", "dra'
            return gh(arguments)

        with self.assertLogs("draft_release", level="ERROR") as logs:
            arguments = [TAG, "--notes", str(self.notes), str(self.dist)]
            self.assertEqual(
                draft_release.main(arguments, garbled, self.waits.append), 1
            )
        self.assertIn("couldn't be read", logs.output[0])
        self.assertIn("a draft of v0.4.0 may exist", logs.output[0])

    def test_a_published_release_is_refused(self) -> None:
        gh = GitHub([published(TAG, [])])
        self.assert_refused(gh, "already has a release")
        self.assertEqual(gh.created, [])

    def test_a_draft_that_lacks_a_file_is_refused(self) -> None:
        gh = GitHub()
        gh.lose = 1
        self.assert_refused(gh, "orin-00")

    def test_a_second_draft_made_meanwhile_is_refused(self) -> None:
        gh = GitHub()

        def with_another(arguments: list[str]) -> str:
            answer = gh(arguments)
            if arguments[0] == "release":
                gh.releases.append(drafted(TAG, []))
            return answer

        with self.assertLogs("draft_release", level="ERROR") as logs:
            arguments = [TAG, "--notes", str(self.notes), str(self.dist)]
            status = draft_release.main(arguments, with_another, self.waits.append)
        self.assertEqual(status, 1)
        self.assertIn("2 releases", logs.output[0])

    def test_a_list_that_lags_behind_is_asked_again(self) -> None:
        gh = GitHub()
        gh.lag = 2
        self.assertEqual(self.status(gh), 0)
        self.assertEqual(len(self.waits), 2)

    def test_a_missing_file_stops_before_anything_is_made(self) -> None:
        (self.dist / "orin-00").unlink()
        gh = GitHub()
        self.assert_refused(gh, "17 files, not 18")
        self.assertEqual(gh.created, [])

    def test_a_list_that_cannot_be_read_stops_before_anything_is_made(self) -> None:
        made: list[list[str]] = []

        def broken(arguments: list[str]) -> str:
            made.extend([arguments] if arguments[0] == "release" else [])
            return "<html>"

        with self.assertLogs("draft_release", level="ERROR"):
            arguments = [TAG, "--notes", str(self.notes), str(self.dist)]
            self.assertEqual(draft_release.main(arguments, broken), 1)
        self.assertEqual(made, [])

    def test_the_release_workflow_makes_its_draft_with_the_script(self) -> None:
        workflow = ROOT / ".github" / "workflows" / "release.yml"
        text = workflow.read_text(encoding="utf-8")
        self.assertIn("python3 tools/draft_release.py ", text)
        self.assertNotIn("gh release create", text)


if __name__ == "__main__":
    unittest.main()
