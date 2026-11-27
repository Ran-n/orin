#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/11/25 14:20:32.354259
Revised: 2026/11/27 02:04:48.838280

Create the draft GitHub release of a tag with every built file, so that exactly one draft holds all of them:

    python tools/draft_release.py vX.Y.Z --notes <notes.md> <folder of files>

GitHub keeps a draft whose upload broke off, and lets a second one be made for the same tag; the signatures could then
be added to the wrong one. So a tag that already has a release is refused, and what was made is looked at afterwards,
also when gh fails, so the log says a half-filled draft may be left.
Run by `release.yml`, in a checkout, with `gh` allowed to write releases. Exits 1 when the draft can't be vouched for.
"""

import argparse
import json
import logging
import sys
import time
from collections.abc import Callable
from dataclasses import dataclass
from pathlib import Path

from gh_cli import Gh, GhError, run_gh

# Per target a portable build, its older-named copy and an installer, each with a `.b3`: 3 x 6 files.
EXPECTED_FILES = 18
# The list of releases may lag behind what was just made.
LOOKS = 5
SECONDS_BETWEEN_LOOKS = 5.0
LIST_RELEASES = [
    "api",
    "--paginate",
    "repos/{owner}/{repo}/releases?per_page=100",
    "--jq",
    '.[] | {tag: .tag_name, draft, files: [.assets[] | select(.state == "uploaded") | .name]}',
]

logger = logging.getLogger("draft_release")


class DraftError(Exception):
    """The draft wasn't made, or isn't what it should be."""


@dataclass(frozen=True)
class Release:
    """A release on GitHub: whether it is a draft, and the files that arrived whole."""

    draft: bool
    files: tuple[str, ...]


def releases_of(tag: str, gh: Gh) -> list[Release]:
    """Every release of `tag`, drafts included. `gh` prints one JSON object after another; a list
    that can't be read is gh's failure, so it is a `GhError` like any other."""
    found = []
    decoder = json.JSONDecoder()
    rest = gh(LIST_RELEASES).strip()
    try:
        while rest:
            listed, end = decoder.raw_decode(rest)
            rest = rest[end:].lstrip()
            if listed["tag"] == tag:
                found.append(Release(listed["draft"], tuple(listed["files"])))
    except (ValueError, KeyError, TypeError) as error:
        raise GhError(
            f"gh listed the releases in a form that couldn't be read: {error!r}"
        ) from error
    return found


def built_files(folder: Path) -> list[Path]:
    files = sorted(path for path in folder.iterdir() if path.is_file())
    if len(files) != EXPECTED_FILES:
        raise DraftError(f"{folder} holds {len(files)} files, not {EXPECTED_FILES}")
    return files


def creation(tag: str, notes: Path, files: list[Path]) -> list[str]:
    """What gh is asked to make. A version like 1.2.0-rc.1 is a pre-release: GitHub's "latest", which the updater
    asks for, must stay the newest stable one."""
    kind = ["--prerelease"] if "-" in tag else []
    title = f"Orin {tag.removeprefix('v')}"
    made = ["release", "create", tag, "--draft", *kind, "--title", title]
    return [*made, "--notes-file", str(notes), *map(str, files)]


def fault(releases: list[Release], files: list[Path]) -> str | None:
    """What is wrong with the releases of a tag that should be one draft with `files`."""
    if len(releases) != 1:
        return f"the tag has {len(releases)} releases, not one"
    [release] = releases
    if not release.draft:
        return "the release is already published"
    missing = {path.name for path in files}.symmetric_difference(release.files)
    if missing:
        return f"the draft's files aren't the built ones: {', '.join(sorted(missing))}"
    return None


@dataclass(frozen=True)
class Request:
    """The draft asked for: its tag, the notes file, and the folder of built files."""

    tag: str
    notes: Path
    folder: Path


def make(tag: str, arguments: list[str], gh: Gh) -> None:
    """Ask gh for the draft. One that fails may have made a half-filled draft anyway: say so."""
    try:
        gh(arguments)
    except GhError as error:
        try:
            made = releases_of(tag, gh)
        except GhError as listing:
            raise DraftError(
                f"{error}; the releases couldn't be listed ({listing}): a draft of {tag} may exist, "
                "so delete it, then run this again"
            ) from error
        if made:
            raise DraftError(
                f"{error}; a draft of {tag} may exist now: delete it, then run this again"
            ) from error
        raise


def create(request: Request, gh: Gh, wait: Callable[[float], None]) -> None:
    """Make the draft, or say why there is none to sign."""
    tag = request.tag
    files = built_files(request.folder)
    if releases_of(tag, gh):
        raise DraftError(
            f"{tag} already has a release, perhaps from a run that broke off: delete that draft, then run this again"
        )
    make(tag, creation(tag, request.notes, files), gh)
    for look in range(LOOKS):
        if look:
            wait(SECONDS_BETWEEN_LOOKS)
        wrong = fault(releases_of(tag, gh), files)
        if wrong is None:
            logger.info("%s: one draft with %d files", tag, len(files))
            return
    raise DraftError(
        f"{wrong}; delete every draft of {tag}, then run this again, and sign nothing before"
    )


def main(
    arguments: list[str], gh: Gh = run_gh, wait: Callable[[float], None] = time.sleep
) -> int:
    parser = argparse.ArgumentParser(description="Create a tag's draft GitHub release.")
    parser.add_argument("tag")
    parser.add_argument("--notes", type=Path, required=True)
    parser.add_argument("folder", type=Path)
    given = parser.parse_args(arguments)
    try:
        create(Request(given.tag, given.notes, given.folder), gh, wait)
    except (DraftError, GhError, OSError, ValueError, KeyError, TypeError) as error:
        logger.error("%s", error)
        return 1
    return 0


if __name__ == "__main__":
    logging.basicConfig(
        level=logging.INFO, format="%(levelname)s %(message)s", stream=sys.stdout
    )
    sys.exit(main(sys.argv[1:]))
