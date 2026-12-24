#!/bin/bash
# Build the macOS icon from release/icon-1024.png: icon.sh <output.icns>
# The PNG is native/assets/icons/seoul.svg at 824px, centred on a 1024px canvas.
set -euo pipefail
source="$(cd "$(dirname "$0")/../release" && pwd)/icon-1024.png"
stage="$(mktemp -d)"
trap 'rm -rf "$stage"' EXIT
icons="$stage/icon.iconset"
mkdir "$icons"
for size in 16 32 128 256 512; do
    sips -z "$size" "$size" "$source" --out "$icons/icon_${size}x${size}.png" >/dev/null
    twice=$((size * 2))
    sips -z "$twice" "$twice" "$source" --out "$icons/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$icons" -o "$1"
