#!/bin/bash
# Package the standalone wgpu client with its offline scenery on macOS.
set -euo pipefail
if (( $# > 1 )) || [[ $# == 1 && ${1:-} != --smoke-test ]]; then
    echo "Usage: $0 [--smoke-test]" >&2
    exit 2
fi
cd "$(dirname "$0")/metal"
root="$(cd ../.. && pwd -P)"
version="$(plutil -extract version raw "$root/package.json")"
cargo build --release --locked --target-dir target --jobs "${CARGO_BUILD_JOBS:-3}"
out="$PWD/target/release"
stage="$(mktemp -d "$out/.package.XXXXXXXX")"
trap 'rm -rf "$stage"' EXIT
app="$stage/SeoulMetal.app"
resources="$app/Contents/Resources"
mkdir -p "$resources/data" "$app/Contents/MacOS"
cp "$out/seoul-metal" "$app/Contents/MacOS/"
scenery=(seoul-{buildings,cover,dem,hills,han-water,infill,power,shops,streets,yards}.bin)
for file in "${scenery[@]}"; do
    src="$root/public/data/$file"
    dst="$resources/data/$file"
    cp "$src" "$dst"
    cmp "$src" "$dst"
    gzip -t "$dst"
done
cp "$root"/public/licenses/{seoul,data}.md "$resources/"
cp "$root/LICENSE" "$resources/"
plist="$app/Contents/Info.plist"
cp ../desktop/Info.plist "$plist"
plutil -replace CFBundleDisplayName -string '서울 지하철 Metal' "$plist"
plutil -replace CFBundleName -string 'Seoul Metal' "$plist"
plutil -replace CFBundleExecutable -string seoul-metal "$plist"
plutil -replace CFBundleIdentifier -string org.seoulsubwaysimulator.metal "$plist"
plutil -replace CFBundleShortVersionString -string "$version" "$plist"
plutil -remove NSAppTransportSecurity "$plist"
plutil -lint "$plist"
check_key() {
    if [[ "$(plutil -extract "$1" raw -expect string "$plist")" != "$2" ]]; then
        echo "Invalid $1 in $plist (expected $2)" >&2
        exit 1
    fi
}
check_key CFBundlePackageType APPL
check_key CFBundleExecutable seoul-metal
check_key CFBundleIdentifier org.seoulsubwaysimulator.metal
check_key CFBundleShortVersionString "$version"
check_key CFBundleIconFile SeoulSubway.icns
build="$(plutil -extract CFBundleVersion raw -expect string "$plist")"
if ! [[ $version =~ ^[0-9]+\.[0-9]+\.[0-9]+$ && $build =~ ^[1-9][0-9]*(\.[0-9]+){0,2}$ ]]; then
    echo "Invalid bundle version: $version ($build)" >&2
    exit 1
fi
test -x "$app/Contents/MacOS/seoul-metal"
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
iconutil -c iconset "$resources/SeoulSubway.icns" -o "$stage/decoded.iconset"
for image in "$icons"/*.png; do
    test -s "$stage/decoded.iconset/${image##*/}"
done
codesign --force --sign - --timestamp=none "$app"
codesign --verify --deep --strict "$app"
if [[ ${1:-} == --smoke-test ]]; then
    # Run the signed copy from a fresh cwd. Contents/MacOS executables
    # never search checkout ancestors for data, even inside target/.
    mkdir "$stage/launch"
    copy="$stage/launch/Seoul Metal.app"
    ditto "$app" "$copy"
    codesign --verify --deep --strict "$copy"
    (
        cd "$stage/launch"
        unset SEOUL_DATA
        "$copy/Contents/MacOS/seoul-metal" --route K2 --mute --capture k2.png 2>&1 | tee launch.log
        grep -q '^K2 ' launch.log
        # Scenery read errors are otherwise non-fatal in the renderer.
        if grep -qE 'seoul-.*\.bin:' launch.log; then
            exit 1
        fi
        sips -g format -g pixelWidth -g pixelHeight k2.png > image.txt
        grep -qx '  format: png' image.txt
        grep -qx '  pixelWidth: 1440' image.txt
        grep -qx '  pixelHeight: 810' image.txt
    )
    echo "Copied app: K2 capture passed (1440x810)"
fi
if [[ -e "$out/SeoulMetal.app" ]]; then mv "$out/SeoulMetal.app" "$stage/old.app"; fi
if ! mv "$app" "$out/"; then
    if [[ -e "$stage/old.app" ]]; then mv "$stage/old.app" "$out/SeoulMetal.app"; fi
    exit 1
fi
echo "$out/SeoulMetal.app"
