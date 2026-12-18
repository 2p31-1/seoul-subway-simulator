#!/bin/bash
# Xcode "Copy scenery data" phase: puts the engine's offline scenery and
# the route picker's map (seoul-map.json) at <App>.app/data/, Pretendard
# with its OFL at <App>.app/fonts/, the route picker's train previews at
# <App>.app/art/seoul/ and the licenses at <App>.app/licenses/. The
# scenery and font lists match native/package-metal.sh; every file is
# verified after the copy.
set -euo pipefail
ios="$(cd "$(dirname "$0")/.." && pwd -P)"
root="$(cd "$ios/../.." && pwd -P)"
app="${TARGET_BUILD_DIR:?}/${UNLOCALIZED_RESOURCES_FOLDER_PATH:?}"
# Only ever write into the iOS app bundle Xcode is building (flat layout:
# resources live at the bundle root) and never delete anything.
if [[ $app != *.app || ${WRAPPER_EXTENSION:-app} != app || ! -d $app ]]; then
    echo "error: refusing to copy assets: '$app' is not an existing .app bundle" >&2
    exit 1
fi
mkdir -p "$app/data" "$app/licenses"
scenery=(seoul-{buildings,cover,dem,hills,han-water,infill,power,shops,streets,yards}.bin)
for file in "${scenery[@]}"; do
    src="$root/public/data/$file"
    dst="$app/data/$file"
    [[ -s $src ]] || { echo "error: missing $src" >&2; exit 1; }
    if ! cmp -s "$src" "$dst" 2>/dev/null; then
        cp "$src" "$dst"
        cmp "$src" "$dst"
    fi
    gzip -t "$dst"
done
# Route-picker road/stream overlay (scripts/seoul/map.py, OSM ODbL, see
# public/licenses/seoul.md): plain JSON, not gzip, so it is parsed instead.
src="$root/public/data/seoul-map.json"
dst="$app/data/seoul-map.json"
[[ -s $src ]] || { echo "error: missing $src" >&2; exit 1; }
if ! cmp -s "$src" "$dst" 2>/dev/null; then
    cp "$src" "$dst"
    cmp "$src" "$dst"
fi
if ! plutil -convert binary1 -o /dev/null "$dst" >/dev/null 2>&1; then
    echo "error: $dst is not valid JSON" >&2
    exit 1
fi
# Unmodified upstream Pretendard; station-sign faces are never bundled.
mkdir -p "$app/fonts"
for file in Pretendard-{Regular,Medium,Bold}.ttf OFL.txt; do
    src="$root/native/fonts/$file"
    [[ -s $src ]] || { echo "error: missing $src" >&2; exit 1; }
    cp "$src" "$app/fonts/$file"
    cmp "$src" "$app/fonts/$file"
done
if find "$app" -iname '*seoulnamsan*' -o -iname '*korail*' | grep -q .; then
    echo "error: station-sign fonts must not be bundled" >&2
    exit 1
fi
# Route-picker train previews: every public/art/seoul/<art>.webp the web
# PC UI shows (src/seoul/main.ts), copied as is. They are the game's own
# meshes rendered by scripts/seoul/previews.mjs (own artwork, see
# public/licenses/art.md). The RIFF/WEBP header is read with dd, not a
# pipe, so pipefail cannot trip on SIGPIPE.
shopt -s nullglob
art=("$root"/public/art/seoul/*.webp)
shopt -u nullglob
(( ${#art[@]} )) || { echo "error: no previews in $root/public/art/seoul" >&2; exit 1; }
mkdir -p "$app/art/seoul"
for src in "${art[@]}"; do
    dst="$app/art/seoul/$(basename "$src")"
    [[ -s $src ]] || { echo "error: empty $src" >&2; exit 1; }
    if ! cmp -s "$src" "$dst" 2>/dev/null; then
        cp "$src" "$dst"
        cmp "$src" "$dst"
    fi
    if [[ $(dd if="$dst" bs=1 count=4 2>/dev/null) != RIFF ||
          $(dd if="$dst" bs=1 count=4 skip=8 2>/dev/null) != WEBP ]]; then
        echo "error: $dst is not a WebP image" >&2
        exit 1
    fi
done
cp "$root"/public/licenses/* "$app/licenses/"
cp "$root/LICENSE" "$app/licenses/LICENSE"
"$ios/scripts/copy-scene.sh" "$app"
