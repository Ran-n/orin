#!/usr/bin/env bash
# ------------------------------------------------------------------------------
#+ Authors: 	Ran# <ran.hash@proton.me>
#+ Created: 	2026/11/18 09:27:39.856698
#+ Revised: 	2026/11/25 19:51:12.888082
# ------------------------------------------------------------------------------

# Builds orin-<version>-linux-x86_64-setup.sh: a self-extracting installer for the current user.
# The file is a shell script followed by a gzipped tar of the program, the icon and install.sh.
#
# Usage: packaging/linux/build-installer.sh [--binary <orin>] [--output-directory <dir>]
# Prints the installer's path on stdout.
set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
root="$(cd "$script_dir/../.." && pwd)"
# shellcheck source=../unix-common.sh
source "$script_dir/../unix-common.sh"

binary="$root/target/release/orin"
output="$root/dist"
while [ "$#" -gt 0 ]; do
    case "$1" in
        --binary) binary="${2:?--binary needs a path}"; shift 2 ;;
        --output-directory) output="${2:?--output-directory needs a folder}"; shift 2 ;;
        -h|--help)
            echo "usage: $0 [--binary <orin>] [--output-directory <dir>]"
            exit 0
            ;;
        *) fail "unknown option: $1" ;;
    esac
done

version="$(orin_version "$root/Cargo.toml")"
[ -f "$binary" ] || fail "no binary at $binary; build it with: cargo build --locked --release --bin orin"
icon="$root/assets/branding/orin-mascot.png"
[ -f "$icon" ] || fail "no icon at $icon"

mkdir -p "$output"
output="$(cd "$output" && pwd)"
installer="$output/orin-$version-linux-x86_64-setup.sh"

stage="$(mktemp -d)"
trap 'rm -rf "$stage"' EXIT
cp "$binary" "$stage/orin"
chmod 755 "$stage/orin"
cp "$icon" "$stage/orin.png"
cp "$script_dir/install.sh" "$stage/install.sh"
tar --owner=0 --group=0 --numeric-owner -C "$stage" -czf "$stage/payload.tgz" orin orin.png install.sh

# The stub is the part a user reads and runs. Everything after its marker line is the payload.
sed "s/@VERSION@/$version/g" <<'STUB' > "$stage/stub.sh"
#!/bin/sh
# Orin @VERSION@ for Linux (64-bit): a per-user installer that needs no sudo.
#   sh orin-@VERSION@-linux-x86_64-setup.sh              install, or update in place
#   sh orin-@VERSION@-linux-x86_64-setup.sh --uninstall  remove Orin; your settings stay
set -eu
payload=$(awk '/^__ORIN_PAYLOAD__$/ { print NR + 1; exit }' "$0")
[ -n "$payload" ] || { echo "error: this installer has no payload; it is damaged" >&2; exit 1; }
work=$(mktemp -d "${TMPDIR:-/tmp}/orin-setup.XXXXXX")
trap 'rm -rf "$work"' EXIT
# Some shells (dash) skip the EXIT trap when a signal ends them, so each signal is made an exit.
trap 'exit 129' HUP
trap 'exit 130' INT
trap 'exit 143' TERM
tail -n +"$payload" "$0" > "$work/payload.tgz"
tar -xzf "$work/payload.tgz" -C "$work"
sh "$work/install.sh" "$@"
exit 0
__ORIN_PAYLOAD__
STUB

cat "$stage/stub.sh" "$stage/payload.tgz" > "$installer"
chmod 755 "$installer"
[ -s "$installer" ] || fail "the installer was not produced: $installer"
echo "$installer"
