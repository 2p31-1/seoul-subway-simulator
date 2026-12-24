#!/bin/bash
# Regenerate the iOS app icon from native/assets/icons/seoul.svg.
# iOS applies its own corner mask, so the tile's rounded corners are squared off
# and the result is flattened to an opaque 1024x1024 sRGB PNG.
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd -P)"
root="$(cd "$here/../.." && pwd -P)"
out="$here/Resources/Assets.xcassets/AppIcon.appiconset/AppIcon-1024.png"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
grep -q '<rect id="tile" width="512" height="512" rx="112"' "$root/native/assets/icons/seoul.svg" || {
    echo "native/assets/icons/seoul.svg tile changed; update $0" >&2
    exit 1
}
sed 's/<rect id="tile" width="512" height="512" rx="112"/<rect id="tile" width="512" height="512"/' \
    "$root/native/assets/icons/seoul.svg" > "$tmp/square.svg"
rsvg-convert -w 1024 -h 1024 "$tmp/square.svg" -o "$tmp/raw.png"
magick "$tmp/raw.png" -background '#e9ff91' -alpha remove -alpha off \
    -colorspace sRGB -strip PNG24:"$out"
test "$(magick identify -format '%w %h %[channels]' "$out")" = "1024 1024 srgb  3.0"
echo "$out"
