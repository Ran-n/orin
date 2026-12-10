#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/11/23 17:01:15.463198
Revised: 2026/12/10 00:19:47.188411

Tests for tools/module_docs_check.py. Run: python -m unittest discover -s tools
"""

import tempfile
import unittest
from pathlib import Path

import module_docs_check

WITH_SUMMARY = "// header\n\n//! What this module does.\n\nfn main() {}\n"
WITHOUT_SUMMARY = "// header\n\n/// What this function does.\nfn main() {}\n"


class ModuleDocsCheckTests(unittest.TestCase):
    def setUp(self) -> None:
        self.scratch = tempfile.TemporaryDirectory()
        self.folder = Path(self.scratch.name)

    def tearDown(self) -> None:
        self.scratch.cleanup()

    def write(self, name: str, text: str) -> None:
        path = self.folder / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")

    def test_files_with_a_summary_pass(self) -> None:
        self.write("a/src/lib.rs", WITH_SUMMARY)
        self.assertEqual(module_docs_check.check([self.folder]), 0)

    def test_a_file_without_a_summary_fails_and_is_named(self) -> None:
        self.write("a/src/lib.rs", WITH_SUMMARY)
        self.write("a/src/bare.rs", WITHOUT_SUMMARY)
        with self.assertLogs("module_docs_check", level="ERROR") as logs:
            self.assertEqual(module_docs_check.check([self.folder]), 1)
        self.assertEqual(len(logs.records), 1)
        self.assertIn("bare.rs", logs.output[0])

    def test_a_summary_inside_an_inner_module_or_comment_does_not_count(self) -> None:
        self.write("lib.rs", "mod inner {\n    //! Inner.\n}\n// //! Quoted.\n")
        with self.assertLogs("module_docs_check", level="ERROR"):
            self.assertEqual(module_docs_check.check([self.folder]), 1)

    def test_a_summary_inside_a_block_comment_or_after_an_item_does_not_count(
        self,
    ) -> None:
        self.write("lib.rs", "/*\n//! Hidden.\n*/\n")
        self.write("later.rs", "use std::fs;\n//! Too late.\n")
        with self.assertLogs("module_docs_check", level="ERROR") as logs:
            self.assertEqual(module_docs_check.check([self.folder]), 1)
        self.assertEqual(len(logs.records), 2)

    def test_a_summary_after_a_block_comment_header_counts(self) -> None:
        self.write(
            "lib.rs", "/*\n+ Authors: \tSomeone\n*/\n\n//! What this module does.\n"
        )
        self.write("one_line.rs", "/* header */\n//! What this one does.\n")
        self.assertEqual(module_docs_check.check([self.folder]), 0)

    def test_build_output_and_other_files_are_skipped(self) -> None:
        self.write("lib.rs", WITH_SUMMARY)
        self.write("target/debug/generated.rs", WITHOUT_SUMMARY)
        self.write("notes.md", WITHOUT_SUMMARY)
        self.assertEqual(module_docs_check.check([self.folder]), 0)

    def test_a_folder_under_one_named_like_build_output_is_still_checked(self) -> None:
        self.write("target/repository/lib.rs", WITHOUT_SUMMARY)
        with self.assertLogs("module_docs_check", level="ERROR"):
            repository = self.folder / "target" / "repository"
            self.assertEqual(module_docs_check.check([repository]), 1)

    def test_a_missing_or_empty_folder_is_an_error(self) -> None:
        with self.assertLogs("module_docs_check", level="ERROR"):
            self.assertEqual(module_docs_check.check([self.folder / "missing"]), 2)
        with self.assertLogs("module_docs_check", level="ERROR"):
            self.assertEqual(module_docs_check.check([self.folder]), 2)


if __name__ == "__main__":
    unittest.main()
