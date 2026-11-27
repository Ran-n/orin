#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/11/18 18:09:50.898915
Revised: 2026/11/24 07:52:07.678634

Check the length of every source file against the clean-code limits (CONTRIBUTING.md "Code style").

A file over REVIEW_LINES is listed for review; one over HARD_STOP_LINES fails the check unless its first
FIRST_LINES_FOR_REASON lines carry a `size-exception:` comment giving the reason. Run from anywhere:

    python tools/code_size_check.py [folder ...]

With no folder it checks `crates/`, `packaging/` and `tools/`. Exits 1 when a file is over the hard stop without a
reason, 2 when a folder can't be read or holds no source file, 0 otherwise.
"""

import logging
import sys
from pathlib import Path

REVIEW_LINES = 200
HARD_STOP_LINES = 500
FIRST_LINES_FOR_REASON = 20
EXCEPTION_MARK = "size-exception:"
SOURCE_SUFFIXES = {".rs", ".py", ".sh", ".ps1"}
SKIPPED_PARTS = {"target", "dist", "baselines", "__pycache__", ".venv"}
ROOT = Path(__file__).resolve().parent.parent
DEFAULT_FOLDERS = ("crates", "packaging", "tools")

logger = logging.getLogger("code_size_check")


def source_files(folder: Path) -> list[Path]:
    """Every source file under `folder`, outside build output and test baselines."""
    return sorted(
        path
        for path in folder.rglob("*")
        if path.suffix in SOURCE_SUFFIXES
        and path.is_file()
        and not SKIPPED_PARTS.intersection(path.relative_to(folder).parts)
    )


def read_lines(path: Path) -> list[str]:
    return path.read_text(encoding="utf-8", errors="replace").splitlines()


def has_reason(lines: list[str]) -> bool:
    return any(EXCEPTION_MARK in line for line in lines[:FIRST_LINES_FOR_REASON])


def check(folders: list[Path]) -> int:
    failed = False
    for folder in folders:
        if not folder.is_dir():
            logger.error("not a folder: %s", folder)
            return 2
        files = source_files(folder)
        if not files:
            logger.error("no source file in %s", folder)
            return 2
        for path in files:
            lines = read_lines(path)
            shown = path.relative_to(ROOT) if path.is_relative_to(ROOT) else path
            if len(lines) > HARD_STOP_LINES and not has_reason(lines):
                logger.error(
                    "%s: %d lines, over the %d-line hard stop",
                    shown,
                    len(lines),
                    HARD_STOP_LINES,
                )
                failed = True
            elif len(lines) > REVIEW_LINES:
                logger.warning(
                    "%s: %d lines, over the %d-line review trigger",
                    shown,
                    len(lines),
                    REVIEW_LINES,
                )
    return 1 if failed else 0


def main() -> int:
    logging.basicConfig(
        level=logging.INFO, format="%(levelname)s %(message)s", stream=sys.stdout
    )
    folders = [Path(argument).resolve() for argument in sys.argv[1:]] or [
        ROOT / name for name in DEFAULT_FOLDERS
    ]
    return check(folders)


if __name__ == "__main__":
    sys.exit(main())
