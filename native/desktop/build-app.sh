#!/bin/bash
set -euo pipefail
project="$(cd "$(dirname "$0")" && pwd -P)"
mode=release
if [[ ${1:-} == --debug ]]; then mode=debug; shift; fi
if [[ $# -gt 1 || ${1:-} == --help ]]; then
    echo "Usage: $0 [--debug] [path/to/dist/client or path/to/dist]" >&2
    exit 2
fi
source_dir=${1:-"$project/../../dist/client"}
if [[ -s "$source_dir/client/index.html" ]]; then source_dir="$source_dir/client"; fi
if [[ ! -s "$source_dir/index.html" || ! -s "$source_dir/data/seoul.json" ]]; then
    echo "서울 웹 배포본을 찾지 못했습니다. 프로젝트 루트에서 npm run build를 실행하거나 dist 폴더를 지정하세요." >&2
    exit 1
fi
client="$(cd "$source_dir" && pwd -P)"
cd "$project"
export SDKROOT="$(xcrun --sdk macosx --show-sdk-path)"
export MACOSX_DEPLOYMENT_TARGET=13.0
export CARGO_TARGET_DIR="$project/target"
# No crates to resolve. A separate empty cache also avoids locks on other builds.
export CARGO_HOME="$CARGO_TARGET_DIR/cargo-home"
if [[ $mode == release ]]; then
    cargo build --offline --locked --release
else
    cargo build --offline --locked
fi
out="$project/build/$mode"
mkdir -p "$out"
tmp="$(mktemp -d "$out/bundle.XXXXXXXX")"
trap 'rm -rf "$tmp"' EXIT
app="$tmp/SeoulSubway.app"
resources="$app/Contents/Resources"
mkdir -p "$app/Contents/MacOS" "$resources"
cp Info.plist "$app/Contents/"
cp "target/$mode/seoul-subway-desktop" "$app/Contents/MacOS/"
ditto --noextattr --norsrc "$client" "$resources/game"
icon="$tmp/SeoulSubway.iconset"
mkdir "$icon"
for size in 16 32 128 256 512; do
    sips -z "$size" "$size" "$client/icons/seoul-512.png" --out "$icon/icon_${size}x${size}.png" >/dev/null
    if ((size<512)); then
        twice=$((size*2))
        sips -z "$twice" "$twice" "$client/icons/seoul-512.png" --out "$icon/icon_${size}x${size}@2x.png" >/dev/null
    fi
done
iconutil -c icns "$icon" -o "$resources/SeoulSubway.icns"
codesign --force --sign - --timestamp=none "$app"
codesign --verify --strict "$app"
if [[ -e "$out/SeoulSubway.app" ]]; then mv "$out/SeoulSubway.app" "$tmp/previous.app"; fi
if ! mv "$app" "$out/"; then
    if [[ -e "$tmp/previous.app" ]]; then mv "$tmp/previous.app" "$out/SeoulSubway.app"; fi
    exit 1
fi
echo "$out/SeoulSubway.app"
