#!/usr/bin/env bash
# ------------------------------------------------------------------------------
#+ Authors: 	Ran# <ran.hash@proton.me>
#+ Created: 	2026/11/18 09:27:44.076164
#+ Revised: 	2026/11/25 19:51:13.053712
# ------------------------------------------------------------------------------

# Tests a Linux installer in a scratch home folder inside the build folder: install, menu entry,
# icon, `orin --version`, reinstall, and uninstall (which must keep settings and leave nothing else).
# It refuses to run when a real Orin installation is present, and removes its scratch folder.
#
# Usage: packaging/linux/test-installer.sh --installer <orin-<version>-linux-x86_64-setup.sh>
set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=../unix-common.sh
source "$script_dir/../unix-common.sh"

installer=""
while [ "$#" -gt 0 ]; do
    case "$1" in
        --installer) installer="${2:?--installer needs a path}"; shift 2 ;;
        -h|--help)
            echo "usage: $0 --installer <orin-<version>-linux-x86_64-setup.sh>"
            exit 0
            ;;
        *) fail "unknown option: $1" ;;
    esac
done
[ -n "$installer" ] || fail "usage: $0 --installer <orin-<version>-linux-x86_64-setup.sh>"
[ -f "$installer" ] || fail "no installer at $installer"
installer="$(absolute_path "$installer")"
build_folder="$(dirname "$installer")"
version="$(basename "$installer" | sed -n 's/^orin-\(.*\)-linux-x86_64-setup\.sh$/\1/p')"
[ -n "$version" ] || fail "the file name isn't orin-<version>-linux-x86_64-setup.sh: $installer"

# The real locations, read before the test points HOME at its scratch folder.
real_data_home="${XDG_DATA_HOME:-$HOME/.local/share}"
refuse_if_present \
    "$HOME/.local/bin/orin" \
    "$real_data_home/applications/orin.desktop" \
    "$real_data_home/icons/hicolor/1254x1254/apps/orin.png"

scratch="$(make_scratch "$build_folder")"
trap 'remove_scratch "$scratch" "$build_folder"' EXIT
home="$scratch/home"
mkdir -p "$home"

program="$home/.local/bin/orin"
entry="$home/.local/share/applications/orin.desktop"
icon="$home/.local/share/icons/hicolor/1254x1254/apps/orin.png"

run_installer() {
    env -u XDG_DATA_HOME -u XDG_CONFIG_HOME HOME="$home" sh "$installer" "$@"
}

check_installed() {
    [ -x "$program" ] || fail "the program is missing or not executable: $program"
    [ -f "$entry" ] || fail "the menu entry is missing: $entry"
    grep -qxF "Name=Orin" "$entry" || fail "the menu entry doesn't name Orin"
    grep -qxF "Exec=\"$program\"" "$entry" || fail "the menu entry doesn't start the installed program"
    grep -qxF "Icon=$icon" "$entry" || fail "the menu entry doesn't point at the installed icon"
    [ -s "$icon" ] || fail "the icon is missing: $icon"
    if command -v desktop-file-validate >/dev/null 2>&1; then
        desktop-file-validate "$entry" || fail "desktop-file-validate rejects the menu entry"
    fi
    local output
    output="$(env -u XDG_DATA_HOME -u XDG_CONFIG_HOME HOME="$home" "$program" --version)" || fail "the installed program failed to run"
    [ "$output" = "Orin $version" ] || fail "the installed program printed '$output', expected 'Orin $version'"
}

run_installer
check_installed
echo "PASS: install, menu entry, icon and orin --version"

run_installer
check_installed
echo "PASS: reinstall over an existing installation"

# Settings and a log the uninstall must keep, as a user would have after running Orin.
settings="$home/.config/orin/workspace.json"
log="$home/.local/share/orin/orin.log"
mkdir -p "$(dirname "$settings")" "$(dirname "$log")"
echo '{}' > "$settings"
echo '{}' > "$log"

# What an update that was stopped half-way leaves beside the program.
update_backup="$(dirname "$program")/orin.orin-update-backup-aB3dE9"
update_staged="$(dirname "$program")/.orin.__temp__aB3dE9"
touch "$update_backup" "$update_staged"

run_installer --uninstall
for path in "$program" "$program.new" "$entry" "$entry.new" "$icon" "$icon.new" "$update_backup" "$update_staged"; do
    if [ -e "$path" ] || [ -L "$path" ]; then fail "uninstall left $path"; fi
done
[ -f "$settings" ] || fail "uninstall removed the user's settings: $settings"
[ -f "$log" ] || fail "uninstall removed the user's log: $log"
leftovers="$(find "$home" -mindepth 1 -not -path "$home/.config" -not -path "$home/.config/*" \
    -not -path "$home/.local" -not -path "$home/.local/share" \
    -not -path "$home/.local/share/orin" -not -path "$home/.local/share/orin/*")"
if [ -n "$leftovers" ]; then fail "uninstall left files behind:
$leftovers"; fi
echo "PASS: uninstall removed the program, menu entry and icon, kept the settings and the log, and left nothing else"

echo "PASS: $(basename "$installer") installs and uninstalls for the current user"
