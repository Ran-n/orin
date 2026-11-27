#!/usr/bin/env bash
# ------------------------------------------------------------------------------
#+ Authors: 	Ran# <ran.hash@proton.me>
#+ Created: 	2026/11/18 09:27:46.188063
#+ Revised: 	2026/11/24 07:52:07.276356
# ------------------------------------------------------------------------------

# Builds orin-<version>-macos-aarch64-setup.dmg: a disk image holding Orin.app, to drag into ~/Applications.
# Needs macOS (hdiutil, iconutil, sips, plutil).
#
# Usage: packaging/macos/build-installer.sh [--binary <orin>] [--output-directory <dir>]
# Prints the disk image's path on stdout.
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

for tool in hdiutil iconutil sips plutil; do
    command -v "$tool" >/dev/null 2>&1 || fail "$tool is missing; build the macOS installer on macOS"
done

version="$(orin_version "$root/Cargo.toml")"
[ -f "$binary" ] || fail "no binary at $binary; build it with: cargo build --locked --release --bin orin"
icon="$root/assets/branding/orin-mascot.png"
[ -f "$icon" ] || fail "no icon at $icon"

mkdir -p "$output"
output="$(cd "$output" && pwd)"
image="$output/orin-$version-macos-aarch64-setup.dmg"

stage="$(mktemp -d)"
trap 'rm -rf "$stage"' EXIT
app="$stage/volume/Orin.app"
contents="$app/Contents"
mkdir -p "$contents/MacOS" "$contents/Resources"

cp "$binary" "$contents/MacOS/orin"
chmod 755 "$contents/MacOS/orin"
printf 'APPL????' > "$contents/PkgInfo"
cat > "$contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDevelopmentRegion</key>
    <string>en</string>
    <key>CFBundleDisplayName</key>
    <string>Orin</string>
    <key>CFBundleExecutable</key>
    <string>orin</string>
    <key>CFBundleIconFile</key>
    <string>orin</string>
    <key>CFBundleIdentifier</key>
    <string>com.breren.orin</string>
    <key>CFBundleInfoDictionaryVersion</key>
    <string>6.0</string>
    <key>CFBundleName</key>
    <string>Orin</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleShortVersionString</key>
    <string>$version</string>
    <key>CFBundleVersion</key>
    <string>$version</string>
    <key>LSApplicationCategoryType</key>
    <string>public.app-category.developer-tools</string>
    <key>LSMinimumSystemVersion</key>
    <string>11.0</string>
    <key>NSHighResolutionCapable</key>
    <true/>
</dict>
</plist>
PLIST
plutil -lint "$contents/Info.plist" >/dev/null || fail "Info.plist is not valid"

# The icon set: each size at 1x and 2x, from the mascot.
iconset="$stage/orin.iconset"
mkdir "$iconset"
for size in 16 32 128 256 512; do
    double=$((size * 2))
    sips -z "$size" "$size" "$icon" --out "$iconset/icon_${size}x${size}.png" >/dev/null
    sips -z "$double" "$double" "$icon" --out "$iconset/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$iconset" -o "$contents/Resources/orin.icns"

hdiutil create -quiet -fs HFS+ -volname Orin -srcfolder "$stage/volume" -format UDZO -ov "$image"
[ -s "$image" ] || fail "the disk image was not produced: $image"
echo "$image"
