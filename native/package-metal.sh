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
plist="$app/Contents/Info.plist"
scripts/bundle.sh "$out/seoul-metal" "$app"
# The local package keeps its own identity, apart from an installed
# TestFlight build (kr.railnetwork.sim).
plutil -replace CFBundleIdentifier -string org.seoulsubwaysimulator.metal "$plist"
plutil -replace CFBundleShortVersionString -string "$version" "$plist"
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
check_key CFBundleIconFile SeoulSubway
build="$(plutil -extract CFBundleVersion raw -expect string "$plist")"
if ! [[ $version =~ ^[0-9]+\.[0-9]+\.[0-9]+$ && $build =~ ^[1-9][0-9]*(\.[0-9]+){0,2}$ ]]; then
    echo "Invalid bundle version: $version ($build)" >&2
    exit 1
fi
test -x "$app/Contents/MacOS/seoul-metal"
iconutil -c iconset "$resources/SeoulSubway.icns" -o "$stage/decoded.iconset"
for size in 16x16 16x16@2x 32x32 32x32@2x 128x128 128x128@2x 256x256 256x256@2x 512x512 512x512@2x; do
    test -s "$stage/decoded.iconset/icon_$size.png"
done
codesign --force --sign - --timestamp=none --entitlements jit.entitlements "$app"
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
