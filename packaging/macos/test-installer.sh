#!/usr/bin/env bash
# ------------------------------------------------------------------------------
#+ Authors: 	Ran# <ran.hash@proton.me>
#+ Created: 	2026/11/18 09:27:25.693779
#+ Revised: 	2026/11/26 15:30:46.950070
# ------------------------------------------------------------------------------

# Tests a macOS installer disk image in a scratch folder inside the build folder: mounts it, copies
# Orin.app into a scratch Applications folder (what dragging it does), checks the bundle, its icon
# and `orin --version`, reinstalls, and uninstalls. It refuses to run when a real Orin.app is in
# ~/Applications, detaches the image and removes its scratch folder.
# Needs macOS (hdiutil, ditto, plutil).
#
# Usage: packaging/macos/test-installer.sh --installer <orin-<version>-macos-aarch64-setup.dmg>
set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=../unix-common.sh
source "$script_dir/../unix-common.sh"

installer=""
while [ "$#" -gt 0 ]; do
    case "$1" in
        --installer) installer="${2:?--installer needs a path}"; shift 2 ;;
        -h|--help)
            echo "usage: $0 --installer <orin-<version>-macos-aarch64-setup.dmg>"
            exit 0
            ;;
        *) fail "unknown option: $1" ;;
    esac
done
[ -n "$installer" ] || fail "usage: $0 --installer <orin-<version>-macos-aarch64-setup.dmg>"
[ -f "$installer" ] || fail "no installer at $installer"
for tool in hdiutil ditto plutil; do
    command -v "$tool" >/dev/null 2>&1 || fail "$tool is missing; this test runs on macOS"
done
installer="$(absolute_path "$installer")"
build_folder="$(dirname "$installer")"
version="$(basename "$installer" | sed -n 's/^orin-\(.*\)-macos-aarch64-setup\.dmg$/\1/p')"
[ -n "$version" ] || fail "the file name isn't orin-<version>-macos-aarch64-setup.dmg: $installer"

refuse_if_present "$HOME/Applications/Orin.app"

scratch="$(make_scratch "$build_folder")"
mount="$scratch/volume"
attached=no
cleanup() {
    if [ "$attached" = yes ] && ! { hdiutil detach -quiet "$mount" || hdiutil detach -quiet -force "$mount"; }; then
        echo "error: could not detach $mount; only it is left in $scratch" >&2
        # Everything else goes; removing the still attached image's mount point would reach into it.
        find "$scratch" -mindepth 1 -maxdepth 1 ! -path "$mount" -exec rm -rf -- {} +
        exit 1
    fi
    remove_scratch "$scratch" "$build_folder"
}
trap cleanup EXIT

mkdir "$mount"
hdiutil attach -quiet -readonly -nobrowse -noautoopen -mountpoint "$mount" "$installer"
attached=yes

apps="$scratch/Applications"
app="$apps/Orin.app"

check_installed() {
    local plist="$app/Contents/Info.plist"
    [ -x "$app/Contents/MacOS/orin" ] || fail "the program is missing or not executable: $app/Contents/MacOS/orin"
    [ -s "$app/Contents/Resources/orin.icns" ] || fail "the icon is missing: $app/Contents/Resources/orin.icns"
    plutil -lint "$plist" >/dev/null || fail "Info.plist is not valid: $plist"
    [ "$(plutil -extract CFBundleName raw -o - "$plist")" = Orin ] || fail "the app record doesn't name Orin"
    [ "$(plutil -extract CFBundleExecutable raw -o - "$plist")" = orin ] || fail "the app record names the wrong program"
    [ "$(plutil -extract CFBundleShortVersionString raw -o - "$plist")" = "$version" ] \
        || fail "the app record's version isn't $version"
    local output
    output="$(ORIN_LOG_DIR="$scratch/logs" "$app/Contents/MacOS/orin" --version)" || fail "the installed program failed to run"
    [ "$output" = "Orin $version" ] || fail "the installed program printed '$output', expected 'Orin $version'"
}

install_app() {
    mkdir -p "$apps"
    # Dragging over an existing copy replaces the whole bundle, so no file from the old one survives.
    rm -rf -- "$app"
    ditto "$mount/Orin.app" "$app"
}

install_app
check_installed
echo "PASS: install into a folder, app record, icon and orin --version"

stale="$app/Contents/Resources/stale-from-an-older-copy"
touch "$stale"
install_app
check_installed
[ ! -e "$stale" ] || fail "a file of the old copy survived the reinstall: $stale"
echo "PASS: reinstall over an existing copy leaves none of its files"

# Uninstalling is deleting the bundle: what is checked is that running Orin put nothing beside it.
rm -rf -- "$app"
rmdir "$apps" || fail "Orin left files beside its bundle in $apps"
echo "PASS: uninstall leaves nothing beside Orin.app"

echo "PASS: $(basename "$installer") installs and uninstalls for the current user"
