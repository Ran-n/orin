#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/11/18 18:09:50.997319
Revised: 2026/11/24 07:52:07.806125

Tests for tools/code_size_check.py. Run: python -m unittest discover -s tools
"""

import tempfile
import unittest
from pathlib import Path

import code_size_check


def write_lines(folder: Path, name: str, count: int, first: str = "// line") -> Path:
    path = folder / name
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(
        "\n".join([first] + ["// line"] * (count - 1)) + "\n", encoding="utf-8"
    )
    return path


class CodeSizeCheckTests(unittest.TestCase):
    def setUp(self) -> None:
        self.scratch = tempfile.TemporaryDirectory()
        self.folder = Path(self.scratch.name)

    def tearDown(self) -> None:
        self.scratch.cleanup()

    def test_files_within_the_hard_stop_pass(self) -> None:
        write_lines(self.folder, "short.rs", 10)
        write_lines(self.folder, "long.rs", 300)
        with self.assertLogs("code_size_check", level="WARNING") as logs:
            self.assertEqual(code_size_check.check([self.folder]), 0)
        self.assertEqual(
            len(logs.records), 1, "only the 300-line file is listed for review"
        )
        self.assertIn("long.rs: 300 lines", logs.output[0])

    def test_a_file_over_the_hard_stop_fails(self) -> None:
        write_lines(self.folder, "huge.py", 501)
        with self.assertLogs("code_size_check", level="ERROR"):
            self.assertEqual(code_size_check.check([self.folder]), 1)

    def test_a_written_reason_excuses_a_file_over_the_hard_stop(self) -> None:
        write_lines(
            self.folder, "table.rs", 600, first="// size-exception: one generated table"
        )
        with self.assertLogs("code_size_check", level="WARNING") as logs:
            self.assertEqual(code_size_check.check([self.folder]), 0)
        self.assertIn("review trigger", logs.output[0])

    def test_build_output_and_other_files_are_skipped(self) -> None:
        write_lines(self.folder, "lib.rs", 10)
        write_lines(self.folder, "target/debug/build.rs", 900)
        write_lines(self.folder, "notes.md", 900)
        self.assertEqual(code_size_check.check([self.folder]), 0)

    def test_a_folder_under_one_named_like_build_output_is_still_checked(self) -> None:
        write_lines(self.folder, "dist/repository/huge.rs", 501)
        with self.assertLogs("code_size_check", level="ERROR"):
            repository = self.folder / "dist" / "repository"
            self.assertEqual(code_size_check.check([repository]), 1)

    def test_the_packaging_scripts_are_checked(self) -> None:
        self.assertIn("packaging", code_size_check.DEFAULT_FOLDERS)

    def test_a_folder_without_source_files_is_an_error(self) -> None:
        with self.assertLogs("code_size_check", level="ERROR"):
            self.assertEqual(code_size_check.check([self.folder]), 2)

    def test_a_missing_folder_is_an_error(self) -> None:
        with self.assertLogs("code_size_check", level="ERROR"):
            self.assertEqual(code_size_check.check([self.folder / "missing"]), 2)


if __name__ == "__main__":
    unittest.main()
