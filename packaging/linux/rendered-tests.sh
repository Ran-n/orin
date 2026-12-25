#!/usr/bin/env bash
# ------------------------------------------------------------------------------
#+ Authors: 	Ran# <ran.hash@proton.me>
#+ Created: 	2026/12/24 11:58:12.756858
#+ Revised: 	2026/12/24 13:44:48.988747
# ------------------------------------------------------------------------------


# The rendered UI tests on Linux, on a virtual display of their own, so no window ever shows and the real pointer and
# keyboard aren't touched: bash packaging/linux/rendered-tests.sh [test filter ...]
# ORIN_UPDATE_BASELINES=1 re-records the images that changed (docs/development.md, Tests).
#
# It needs Xvfb and a Vulkan driver; Mesa's software one draws the baselines, so they don't depend on the graphics card:
# apt-get install xvfb mesa-vulkan-drivers
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."

drivers=(/usr/share/vulkan/icd.d/lvp_icd*.json)
[ -e "${drivers[0]}" ] || { echo "Mesa's software Vulkan driver is missing: install mesa-vulkan-drivers" >&2; exit 1; }
export VK_DRIVER_FILES="${drivers[0]}" VK_ICD_FILENAMES="${drivers[0]}"
# With Wayland named, GPUI would open its window there: on the real desktop
unset WAYLAND_DISPLAY WAYLAND_SOCKET

# shellcheck disable=SC2016 # DISPLAY is the one xvfb-run gives the inner shell
exec xvfb-run --auto-servernum --server-args="-screen 0 2560x1440x24" bash -c 'ORIN_TEST_DISPLAY="$DISPLAY" exec "$@"' _ \
    cargo test --locked -p orin --all-features --test desktop -- --ignored --test-threads=1 "$@"
