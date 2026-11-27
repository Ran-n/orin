#!/usr/bin/env bash
# ------------------------------------------------------------------------------
#+ Authors: 	Ran# <ran.hash@proton.me>
#+ Created: 	2026/11/18 09:24:48.239581
#+ Revised: 	2026/11/24 07:52:07.540479
# ------------------------------------------------------------------------------

# Helpers shared by the Linux and macOS packaging scripts. Sourced by them, never run on its own.

fail() {
    echo "error: $*" >&2
    exit 1
}

# Prints the version in the workspace manifest's [workspace.package] table: the one number every
# package shares, so the installer's name and the binary's `--version` come from the same place.
orin_version() {
    local manifest="$1" version
    [ -f "$manifest" ] || fail "no manifest at $manifest"
    version="$(awk '
        /^\[/ { in_package = ($0 == "[workspace.package]"); next }
        in_package && /^version[[:space:]]*=/ {
            sub(/^version[[:space:]]*=[[:space:]]*"/, "")
            sub(/".*$/, "")
            print
            exit
        }
    ' "$manifest" | tr -d '\r')"
    [[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?$ ]] \
        || fail "no valid version under [workspace.package] in $manifest"
    printf '%s\n' "$version"
}

# Makes a scratch folder inside the build folder, named so that remove_scratch accepts it.
make_scratch() {
    mktemp -d "$1/installer-smoke.XXXXXX"
}

# Removes a scratch folder, and refuses anything that isn't one directly inside the build folder.
remove_scratch() {
    local scratch="$1" build="$2"
    if [ "$(dirname "$scratch")" != "$build" ] || [[ "$(basename "$scratch")" != installer-smoke.* ]]; then
        fail "refusing to remove $scratch: it is not a scratch folder inside $build"
    fi
    rm -rf -- "$scratch"
}

# Stops the test when a real installation (or one of its files) is already present, so the test
# never touches the user's own copy.
refuse_if_present() {
    local path
    for path in "$@"; do
        if [ -e "$path" ] || [ -L "$path" ]; then
            fail "an existing Orin installation prevents this test: $path. Remove it, or test on a machine without it."
        fi
    done
}

# An absolute path to a file, resolved through its folder.
absolute_path() {
    local folder
    folder="$(cd "$(dirname "$1")" && pwd)" || fail "no folder for $1"
    printf '%s/%s\n' "$folder" "$(basename "$1")"
}
