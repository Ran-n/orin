#!/bin/sh
# ------------------------------------------------------------------------------
#+ Authors: 	Ran# <ran.hash@proton.me>
#+ Created: 	2026/11/18 09:27:16.215137
#+ Revised: 	2026/11/26 15:30:46.842811
# ------------------------------------------------------------------------------

# Installs Orin for the current user only: no sudo, no administrator password.
# It ships inside orin-<version>-linux-x86_64-setup.sh, which extracts it and runs it:
#   sh orin-<version>-linux-x86_64-setup.sh              install, or update in place
#   sh orin-<version>-linux-x86_64-setup.sh --uninstall  remove Orin; your settings stay
set -eu

# The mascot's pixel size, which is the size folder the icon is installed under.
ICON_SIZE=1254

usage() {
    echo "usage: sh orin-<version>-linux-x86_64-setup.sh [--uninstall]" >&2
    exit 2
}

if [ "$(id -u)" -eq 0 ]; then
    echo "error: run the installer as your own user, not as root. Orin installs into your home folder." >&2
    exit 1
fi

here="$(cd "$(dirname "$0")" && pwd)"
data_home="${XDG_DATA_HOME:-$HOME/.local/share}"
bin_dir="$HOME/.local/bin"
program="$bin_dir/orin"
entry="$data_home/applications/orin.desktop"
icon_dir="$data_home/icons/hicolor/${ICON_SIZE}x${ICON_SIZE}/apps"
icon="$icon_dir/orin.png"

# Where an installation notes the folders it made, so the uninstall removes those and no others.
made_list="$bin_dir/.orin-installed-folders"
# The folders this run makes, one per line.
made=""

# Removes a folder only when it is empty, so folders other programs use are never touched.
remove_if_empty() {
    if [ -d "$1" ] && [ -z "$(ls -A "$1")" ]; then
        rmdir "$1"
    fi
}

# The folders an installation may make, deepest first, so each is empty by the time it is checked.
installer_folders() {
    printf '%s\n' "$icon_dir" "$data_home/icons/hicolor/${ICON_SIZE}x${ICON_SIZE}" "$data_home/icons/hicolor" \
        "$data_home/icons" "$(dirname "$entry")" "$bin_dir" "$data_home" "$(dirname "$bin_dir")"
}

# Notes which of those folders aren't there yet: the ones this run makes.
note_missing_folders() {
    made="$(installer_folders | while IFS= read -r folder; do
        [ -d "$folder" ] || printf '%s\n' "$folder"
    done)"
}

# Removes, deepest first, the empty ones among the folders listed in $1, one per line. A folder that
# was there before Orin was installed is never listed, even when it is empty.
remove_listed_folders() {
    installer_folders | while IFS= read -r folder; do
        if printf '%s\n' "$1" | grep -qxF -- "$folder"; then
            remove_if_empty "$folder"
        fi
    done
}

# Each file is written beside the one it replaces. However the installation ends, none of them stays:
# a full disk would otherwise keep the space that was missing.
drop_staged() {
    rm -f -- "$program.new" "$entry.new" "$icon.new" "$made_list.new"
    remove_listed_folders "$made"
}

# Writes a path the way a desktop entry holds a string: each backslash in it would be read as an escape,
# so every one is doubled.
string_escaped() {
    printf '%s' "$1" | sed -e 's/\\/\\\\/g'
}

# Quotes a path for the Exec key of a desktop entry, a string that is read once more: \ " ` and $ are
# escaped inside the quotes, and % is written as %%.
exec_quoted() {
    string_escaped "\"$(printf '%s' "$1" | sed -e 's/[\\"`$]/\\&/g' -e 's/%/%%/g')\""
}

refresh_menus() {
    if command -v update-desktop-database >/dev/null 2>&1; then
        update-desktop-database "$(dirname "$entry")" \
            || echo "warning: update-desktop-database failed; the applications menu may take a while to list Orin" >&2
    fi
}

# Stops before anything is written on a computer whose processor Orin isn't built for.
check_machine() {
    machine="$(uname -m)"
    case "$machine" in
        x86_64 | amd64) ;;
        *)
            echo "error: Orin for Linux needs a 64-bit Intel or AMD processor; this one is $machine." >&2
            exit 1
            ;;
    esac
}

# Starts the new program once before it replaces the old one, so an update can't leave a copy this
# system is too old for.
check_starts() {
    if "$program.new" --version >/dev/null; then
        return
    fi
    echo "error: this system can't start Orin, so nothing was installed. The lines above say why: either" >&2
    echo "the system's glibc is older than 2.39 (Ubuntu 24.04, Debian 13 and Fedora 40 have 2.39 or newer)," >&2
    echo "or a library Orin needs is missing." >&2
    exit 1
}

# Writes the program, the icon and the menu entry beside the files they replace, and tries the program.
# A full disk or a program that can't start stops here, before anything installed is touched.
stage_files() {
    mkdir -p "$bin_dir" "$(dirname "$entry")" "$icon_dir"
    # The folders an earlier installation made, and the ones this one made.
    { if [ -f "$made_list" ]; then cat "$made_list"; fi; printf '%s\n' "$made"; } \
        | grep -v '^$' | sort -u > "$made_list.new"
    cp "$here/orin" "$program.new"
    chmod 755 "$program.new"
    check_starts
    cp "$here/orin.png" "$icon.new"
    tee "$entry.new" >/dev/null <<EOF
[Desktop Entry]
Type=Application
Name=Orin
Comment=An agent-first desktop development environment by Breren
Exec=$(exec_quoted "$program")
TryExec=$(string_escaped "$program")
Icon=$(string_escaped "$icon")
Terminal=false
Categories=Development;
StartupNotify=true
EOF
}

install_orin() {
    check_machine
    trap drop_staged EXIT
    # Some shells (dash) skip the EXIT trap when a signal ends them, so each signal is made an exit.
    trap 'exit 129' HUP
    trap 'exit 130' INT
    trap 'exit 143' TERM
    note_missing_folders
    stage_files
    # Renamed over the old files, which needs no space: the running copy keeps its file, and the
    # in-app updater replaces the program in this same folder.
    mv -f "$made_list.new" "$made_list"
    mv -f "$program.new" "$program"
    mv -f "$icon.new" "$icon"
    mv -f "$entry.new" "$entry"

    refresh_menus
    echo "Installed Orin to $program"
    echo "Menu entry: $entry"
    case ":$PATH:" in
        *":$bin_dir:"*) ;;
        *) echo "Note: $bin_dir is not on your PATH. Start Orin from your applications menu, or add that folder to PATH." ;;
    esac
}

uninstall_orin() {
    rm -f -- "$program" "$program.new" "$entry" "$entry.new" "$icon" "$icon.new"
    # What an update that was stopped half-way left beside the program.
    rm -f -- "$bin_dir"/orin.orin-update-backup-?????? "$bin_dir"/.orin.__temp__??????
    # Only the folders an installation made; without its list (an older one), none.
    listed=""
    if [ -f "$made_list" ]; then
        listed="$(cat "$made_list")"
        rm -f -- "$made_list"
    fi
    remove_listed_folders "$listed"
    refresh_menus
    echo "Removed Orin's program, menu entry and icon."
    # Settings and logs belong to the user, so they stay. The `directories` crate names them after the lowercase app name on Linux.
    for folder in "${XDG_CONFIG_HOME:-$HOME/.config}/orin" "$data_home/orin"; do
        if [ -e "$folder" ]; then
            echo "Kept your settings and logs in $folder"
        fi
    done
}

case "${1:-}" in
    "") install_orin ;;
    --uninstall) [ "$#" -eq 1 ] || usage; uninstall_orin ;;
    *) usage ;;
esac
