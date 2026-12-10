#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/11/23 17:01:15.143119
Revised: 2026/12/10 00:19:24.609279

Check that every Rust source file says what it is: a `//!` module summary. Run from anywhere:

    python tools/module_docs_check.py [folder ...]

With no folder it checks `crates/`. Exits 1 when a file has no summary, 2 when a folder can't be read or holds no
Rust file, 0 otherwise.
"""

import logging
import sys
from pathlib import Path

SUMMARY_MARK = "//!"
SKIPPED_PARTS = {"target"}
ROOT = Path(__file__).resolve().parent.parent
DEFAULT_FOLDERS = ("crates",)

logger = logging.getLogger("module_docs_check")


def rust_files(folder: Path) -> list[Path]:
    """Every Rust file under `folder`, outside build output."""
    return sorted(
        path
        for path in folder.rglob("*.rs")
        if path.is_file()
        and not SKIPPED_PARTS.intersection(path.relative_to(folder).parts)
    )


def has_summary(text: str) -> bool:
    """Whether `text` opens with a module summary. Rust takes one only at the head of a file, after blank lines,
    comments (the file header, a line or a `/* */` block) and inner attributes; inside a block comment or after an
    item it doesn't count."""
    in_block = False
    for line in text.splitlines():
        stripped = line.strip()
        if in_block:
            in_block = "*/" not in stripped
            continue
        if stripped.startswith("/*") and not stripped.startswith("/*!"):
            in_block = "*/" not in stripped[2:]
            continue
        if stripped.startswith(SUMMARY_MARK):
            return True
        if stripped and not stripped.startswith(("//", "#![")):
            return False
    return False


def check(folders: list[Path]) -> int:
    failed = False
    for folder in folders:
        if not folder.is_dir():
            logger.error("not a folder: %s", folder)
            return 2
        files = rust_files(folder)
        if not files:
            logger.error("no Rust file in %s", folder)
            return 2
        for path in files:
            if not has_summary(path.read_text(encoding="utf-8", errors="replace")):
                shown = path.relative_to(ROOT) if path.is_relative_to(ROOT) else path
                logger.error("%s: no module summary (//!)", shown)
                failed = True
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
