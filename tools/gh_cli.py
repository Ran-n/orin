#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/11/25 14:20:25.029440
Revised: 2026/11/26 15:30:47.061504

Run the GitHub command line (`gh`) for the release scripts, with one kind of failure to catch.
"""

import subprocess
from collections.abc import Callable

# How a script runs gh: the arguments after `gh`, to what it printed. Tests pass a stand-in.
Gh = Callable[[list[str]], str]

# Longer than the largest asset's upload takes, short of the publish job's 15 minutes
# (`.github/workflows/release.yml`): a gh stalled on the network ends the step with a reason
# instead of running out the job.
GH_TIMEOUT_SECONDS = 10 * 60


class GhError(Exception):
    """gh couldn't be started, or refused what it was asked."""


def run_gh(arguments: list[str]) -> str:
    """What `gh` prints for `arguments`."""
    try:
        done = subprocess.run(
            ["gh", *arguments],
            capture_output=True,
            check=False,
            encoding="utf-8",
            errors="replace",
            timeout=GH_TIMEOUT_SECONDS,
        )
    except subprocess.TimeoutExpired as error:
        raise GhError(
            f"gh didn't answer within {GH_TIMEOUT_SECONDS} s: {' '.join(arguments)}"
        ) from error
    except OSError as error:
        raise GhError(f"gh couldn't be started: {error}") from error
    if done.returncode != 0:
        reason = done.stderr.strip() or f"gh exited with status {done.returncode}"
        raise GhError(reason)
    return done.stdout
