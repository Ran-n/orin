#!/usr/bin/env bash
# ------------------------------------------------------------------------------
#+ Authors: 	Ran# <ran.hash@proton.me>
#+ Created: 	2026/11/23 17:00:16.225336
#+ Revised: 	2026/11/26 15:30:46.896887
# ------------------------------------------------------------------------------

# Tests what install.sh refuses before it replaces a working Orin: a processor Orin isn't built for,
# and a program this system can't start. Then what it leaves when it breaks off (a full disk, Ctrl+C),
# what it writes into the menu entry, and what uninstalling removes. A stand-in program and stand-in
# system tools are used, so it runs on any system with a shell, in a scratch home folder that is
# removed afterwards.
#
# Usage: packaging/linux/test-install-checks.sh
set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=../unix-common.sh
source "$script_dir/../unix-common.sh"

scratch="$(mktemp -d "${TMPDIR:-/tmp}/orin-install-checks.XXXXXX")"
trap 'rm -rf -- "$scratch"' EXIT
home="$scratch/home"
payload="$scratch/payload"
tools="$scratch/tools"
# Stand-ins for tools that fail, put before everything else on PATH.
failing_tools="$scratch/failing-tools"
mkdir -p "$home" "$payload" "$tools" "$failing_tools"
cp "$script_dir/install.sh" "$payload/install.sh"
echo icon > "$payload/orin.png"
program="$home/.local/bin/orin"

# Writes the program the installer carries: it prints $1 and exits with $2.
make_program() {
    printf '#!/bin/sh
echo "%s"
exit %s
' "$1" "$2" > "$payload/orin"
}

# Makes `uname -m` answer $1.
make_machine() {
    printf '#!/bin/sh
echo "%s"
' "$1" > "$tools/uname"
    chmod 755 "$tools/uname"
}

# Runs the installer; what it prints is in $printed, and it returns its status.
run_install() {
    printed="$(env -u XDG_DATA_HOME -u XDG_CONFIG_HOME HOME="$home" PATH="$failing_tools:$tools:$PATH" \
        sh "$payload/install.sh" "$@" 2>&1)"
}

# Makes tool $1 write part of its last argument's file and fail, as on a full disk, when that
# argument ends in $2.
make_failing() {
    # shellcheck disable=SC2016  # What is in the quotes is the stand-in's own script.
    printf '#!/bin/sh
for last; do :; done
case "$last" in
    *%s)
        echo part > "$last"
        echo "no space left on device" >&2
        exit 1
        ;;
esac
PATH="${PATH#*:}" exec %s "$@"
' "$2" "$1" > "$failing_tools/$1"
    chmod 755 "$failing_tools/$1"
}

expect_refusal() {
    if run_install; then fail "$1 was installed"; fi
    case "$printed" in
        *"$2"*) ;;
        *) fail "$1 was refused without saying why: $printed" ;;
    esac
    [ ! -e "$program.new" ] || fail "$1 left $program.new"
}

make_machine aarch64
make_program "Orin 1.0.0" 0
expect_refusal "another processor's program" "aarch64"
[ -z "$(ls -A "$home")" ] || fail "a refused first installation left files in $home"

make_machine x86_64
make_program "version GLIBC_2.39 not found" 1
expect_refusal "a program that can't start" "a library Orin needs is missing"
[ -z "$(ls -A "$home")" ] || fail "a refused first installation left files in $home"
echo "PASS: a first installation that can't work is refused and leaves nothing"

make_program "Orin 1.0.0" 0
run_install || fail "a program that starts was refused: $printed"
[ "$("$program" --version)" = "Orin 1.0.0" ] || fail "the program wasn't installed"

make_program "version GLIBC_2.40 not found" 1
expect_refusal "an update that can't start" "glibc is older than 2.39"
[ "$("$program" --version)" = "Orin 1.0.0" ] || fail "a refused update replaced the working program"
echo "PASS: an update that can't start is refused and the installed program stays"

# A full disk: whatever was written beside the files it would have replaced goes again.
expect_no_staged_files() {
    local staged
    staged="$(find "$home" -name '*.new')"
    [ -z "$staged" ] || fail "$1 left $staged"
}

rm -rf -- "$home"
mkdir "$home"
make_program "Orin 1.0.0" 0
make_failing cp orin.new
expect_refusal "a first installation on a full disk" "no space left"
[ -z "$(ls -A "$home")" ] || fail "a first installation on a full disk left files in $home"
rm -f -- "$failing_tools/cp"
run_install || fail "a program that starts was refused: $printed"
make_program "Orin 2.0.0" 0
make_failing cp orin.new
expect_refusal "an update on a full disk" "no space left"
[ "$("$program" --version)" = "Orin 1.0.0" ] || fail "an update on a full disk replaced the working program"
make_failing cp orin.png.new
expect_refusal "an icon on a full disk" "no space left"
expect_no_staged_files "an icon on a full disk"
[ "$(cat "$home/.local/share/icons/hicolor/1254x1254/apps/orin.png")" = icon ] || fail "a full disk broke the icon"
[ "$("$program" --version)" = "Orin 1.0.0" ] || fail "an icon on a full disk left the new program installed"
rm -f -- "$failing_tools/cp"
entry_file="$home/.local/share/applications/orin.desktop"
entry_before="$(cat "$entry_file")"
make_failing tee orin.desktop.new
expect_refusal "a menu entry on a full disk" "no space left"
expect_no_staged_files "a menu entry on a full disk"
[ "$(cat "$entry_file")" = "$entry_before" ] || fail "a full disk broke the menu entry"
[ "$("$program" --version)" = "Orin 1.0.0" ] || fail "a menu entry on a full disk left the new program installed"
rm -f -- "$failing_tools/tee"
echo "PASS: an installation that breaks off on a full disk leaves nothing half-written"

# Ctrl+C while the new program is tried: nothing stays, neither the installer's temporary folder nor
# the program. Run under dash where there is one: it skips an EXIT trap when a signal ends it.
rm -rf -- "$home"
mkdir "$home" "$scratch/tmp"
printf '#!/bin/sh
echo started > "%s"
exec sleep 60
' "$scratch/started" > "$scratch/waiting"
installer="$(bash "$script_dir/build-installer.sh" --binary "$scratch/waiting" --output-directory "$scratch/dist")"
shell="$(command -v dash || command -v sh)"

# Starts the installer, sends signal $1 to all of it once the program runs, and returns its status.
interrupt_with() {
    local started_by waited=0
    rm -f -- "$scratch/started"
    # Job control gives the installer a process group of its own, as a terminal does, and keeps the
    # signals it would ignore in the background.
    set -m
    env -u XDG_DATA_HOME -u XDG_CONFIG_HOME HOME="$home" TMPDIR="$scratch/tmp" PATH="$tools:$PATH" \
        "$shell" "$installer" > /dev/null 2>&1 &
    started_by=$!
    set +m
    until [ -s "$scratch/started" ]; do
        waited=$((waited + 1))
        if [ "$waited" -ge 300 ]; then
            kill -KILL -- "-$started_by"
            fail "the installer never started the program"
        fi
        sleep 0.1
    done
    kill -"$1" -- "-$started_by"
    wait "$started_by"
}

for signal in HUP INT TERM; do
    if interrupt_with "$signal"; then fail "an installer stopped by $signal reported success"; fi
    [ -z "$(ls -A "$scratch/tmp")" ] || fail "$signal left $(ls -A "$scratch/tmp") in the temporary folder"
    [ -z "$(ls -A "$home")" ] || fail "$signal left files in $home"
done
echo "PASS: an installation stopped by a signal leaves nothing"

# A home folder with backslashes and a percent sign: the menu entry must name the program at its
# real path, read back the way a desktop environment reads it (string escapes, then, for Exec, its
# quoting and % doubling). The first backslash is followed by a t, which unescaped reads as a tab.
odd_home="$scratch/odd\\tmp\\50%home"
mkdir -p "$odd_home"
make_program "Orin 1.0.0" 0
env -u XDG_DATA_HOME -u XDG_CONFIG_HOME HOME="$odd_home" PATH="$tools:$PATH" sh "$payload/install.sh" > /dev/null \
    || fail "an installation into a folder with a backslash and a percent sign was refused"

# The string under key $1 of that menu entry. A doubled backslash is set aside as a character no path
# here has, so that it isn't read as part of the escape after it.
read_key() {
    local tab
    tab="$(printf '\t')"
    sed -n "s/^$1=//p" "$odd_home/.local/share/applications/orin.desktop" \
        | sed -e 's/\\\\/|/g' -e "s/\\\\t/$tab/g" -e 's/|/\\/g'
}

# The percent sign must reach the file doubled: a single one starts a field code, such as %u.
grep -qF '50%%home' "$odd_home/.local/share/applications/orin.desktop" \
    || fail "the menu entry's percent sign isn't doubled, so it reads as a field code"
read_back="$(read_key Exec | sed -e 's/\\\([\\"`$]\)/\1/g' -e 's/%%/%/g')"
[ "$read_back" = "\"$odd_home/.local/bin/orin\"" ] \
    || fail "the menu entry starts $read_back, not the installed program"
read_back="$(read_key TryExec)"
[ "$read_back" = "$odd_home/.local/bin/orin" ] || fail "the menu entry looks for $read_back, not the installed program"
read_back="$(read_key Icon)"
[ "$read_back" = "$odd_home/.local/share/icons/hicolor/1254x1254/apps/orin.png" ] \
    || fail "the menu entry shows $read_back, not the installed icon"
echo "PASS: a folder with a backslash and a percent sign is named correctly in the menu entry"

# Files a stopped update left beside the program go with it; anything else in the folder stays.
run_install || fail "a program that starts was refused: $printed"
touch "$(dirname "$program")"/orin.orin-update-backup-aB3dE9 "$(dirname "$program")"/.orin.__temp__aB3dE9 \
    "$(dirname "$program")/orin.notes"
run_install --uninstall || fail "uninstalling failed: $printed"
left="$(find "$home" -type f)"
[ "$left" = "$(dirname "$program")/orin.notes" ] || fail "uninstalling left $left"
echo "PASS: uninstalling removes what a stopped update left, and nothing else"

# Folders that were there before, empty or not, stay; the ones the installer made go.
kept_home="$scratch/kept-home"
mkdir -p "$kept_home/.local/bin"
make_program "Orin 1.0.0" 0
for run in install uninstall; do
    argument=""
    [ "$run" = uninstall ] && argument="--uninstall"
    # shellcheck disable=SC2086  # An empty argument is no argument.
    env -u XDG_DATA_HOME -u XDG_CONFIG_HOME HOME="$kept_home" PATH="$tools:$PATH" sh "$payload/install.sh" $argument \
        > /dev/null || fail "the $run into a home with an empty ~/.local/bin failed"
done
[ -d "$kept_home/.local/bin" ] || fail "uninstalling removed ~/.local/bin, which was there before"
[ ! -e "$kept_home/.local/share" ] || fail "uninstalling left $(find "$kept_home/.local/share")"
echo "PASS: uninstalling removes only the folders the installer made"
