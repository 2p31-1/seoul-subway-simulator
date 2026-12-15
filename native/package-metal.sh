#!/bin/bash
# Package the standalone wgpu client with its offline scenery on macOS.
set -euo pipefail
cd "$(dirname "$0")/metal"
root="$(cd ../.. && pwd -P)"
cargo build --release --locked --target-dir target --jobs "${CARGO_BUILD_JOBS:-3}"
out="$PWD/target/release"
stage="$(mktemp -d "$out/.package.XXXXXXXX")"
trap 'rm -rf "$stage"' EXIT
app="$stage/SeoulMetal.app"
resources="$app/Contents/Resources"
mkdir -p "$resources/data" "$app/Contents/MacOS"
cp "$out/seoul-metal" "$app/Contents/MacOS/"
cp "$root"/public/data/seoul-{buildings,cover,dem,hills,han-water,infill,streets,yards}.bin "$resources/data"
cp "$root/public/licenses/seoul.md" "$resources/"
cp "$root/LICENSE" "$resources/"
plist="$app/Contents/Info.plist"
cp ../desktop/Info.plist "$plist"
plutil -replace CFBundleDisplayName -string '서울 지하철 Metal' "$plist"
plutil -replace CFBundleName -string 'Seoul Metal' "$plist"
plutil -replace CFBundleExecutable -string seoul-metal "$plist"
plutil -replace CFBundleIdentifier -string org.seoulsubwaysimulator.metal "$plist"
plutil -remove NSAppTransportSecurity "$plist"
plutil -lint "$plist"
icons="$stage/SeoulSubway.iconset"
mkdir "$icons"
for size in 16 32 128 256 512; do
    sips -z "$size" "$size" "$root/public/icons/seoul-512.png" --out "$icons/icon_${size}x${size}.png" >/dev/null
    if ((size<512)); then
        twice=$((size*2))
        sips -z "$twice" "$twice" "$root/public/icons/seoul-512.png" --out "$icons/icon_${size}x${size}@2x.png" >/dev/null
    fi
done
iconutil -c icns "$icons" -o "$resources/SeoulSubway.icns"
codesign --force --sign - --timestamp=none "$app"
codesign --verify --deep --strict "$app"
if [[ -e "$out/SeoulMetal.app" ]]; then mv "$out/SeoulMetal.app" "$stage/old.app"; fi
if ! mv "$app" "$out/"; then
    if [[ -e "$stage/old.app" ]]; then mv "$stage/old.app" "$out/SeoulMetal.app"; fi
    exit 1
fi
echo "$out/SeoulMetal.app"
