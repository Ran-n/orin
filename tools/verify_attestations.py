#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/11/25 14:20:29.046634
Revised: 2026/11/26 15:30:47.232404

Check that the release workflow built each asset from one tag, under the name it has now. Run it before signing:

    python tools/verify_attestations.py vX.Y.Z <asset> [<asset> ...]

`gh attestation verify --repo` alone accepts any file the repository ever attested: an older release's, or another
system's, under a new name. Here the workflow and the tag are required too, and the attestation has to name the file.
It needs `gh`, logged in. Exits 1 when an asset fails, 2 for wrong arguments, 0 when every asset passes.
"""

import hashlib
import json
import logging
import re
import sys
from pathlib import Path

from gh_cli import Gh, GhError, run_gh

REPOSITORY = "Ran-n/orin"
SIGNER_WORKFLOW = f"{REPOSITORY}/.github/workflows/release.yml"
TAG = re.compile(r"v\d+\.\d+\.\d+(-[0-9A-Za-z.-]+)?")
USAGE = "usage: verify_attestations.py vX.Y.Z <asset> [<asset> ...]"

logger = logging.getLogger("verify_attestations")


def arguments_for(asset: Path, tag: str) -> list[str]:
    """What gh is asked for `asset`: attested by the release workflow, from `tag`."""
    return [
        "attestation",
        "verify",
        str(asset),
        "--repo",
        REPOSITORY,
        "--signer-workflow",
        SIGNER_WORKFLOW,
        "--source-ref",
        f"refs/tags/{tag}",
        "--format",
        "json",
    ]


def attested_names(report: str, digest: str) -> set[str]:
    """The names gh's report says files with this SHA-256 were attested under."""
    try:
        results = json.loads(report)
        if not isinstance(results, list):
            raise TypeError(
                f"a list of results was expected, not {type(results).__name__}"
            )
        return {
            subject["name"]
            for verified in results
            for subject in verified["verificationResult"]["statement"]["subject"]
            if subject["digest"].get("sha256") == digest
        }
    except (ValueError, KeyError, TypeError, AttributeError) as error:
        raise GhError(f"gh's answer couldn't be read: {error!r}") from error


def sha256_of(asset: Path) -> str:
    with asset.open("rb") as file:
        return hashlib.file_digest(file, "sha256").hexdigest()


def failure(asset: Path, tag: str, gh: Gh) -> str | None:
    """Why `asset` must not be signed as part of `tag`, or None when it may be."""
    try:
        digest = sha256_of(asset)
        names = attested_names(gh(arguments_for(asset, tag)), digest)
    except (OSError, GhError) as error:
        return str(error)
    if asset.name not in names:
        attested = ", ".join(sorted(names)) or "no name"
        return f"these bytes were attested as {attested}"
    return None


def verify(tag: str, assets: list[Path], gh: Gh) -> int:
    failed = False
    for asset in assets:
        reason = failure(asset, tag, gh)
        if reason is None:
            logger.info("%s: built from %s by the release workflow", asset.name, tag)
        else:
            logger.error("%s: don't sign it: %s", asset.name, reason)
            failed = True
    return 1 if failed else 0


def main(arguments: list[str], gh: Gh = run_gh) -> int:
    if len(arguments) < 2 or not TAG.fullmatch(arguments[0]):
        logger.error(USAGE)
        return 2
    return verify(arguments[0], [Path(asset) for asset in arguments[1:]], gh)


if __name__ == "__main__":
    logging.basicConfig(
        level=logging.INFO, format="%(levelname)s %(message)s", stream=sys.stdout
    )
    sys.exit(main(sys.argv[1:]))
