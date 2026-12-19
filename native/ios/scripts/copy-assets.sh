#!/bin/bash
# Xcode "Copy scenery data" phase: puts the files which the engine reads into
# the app at the same paths as in public/, and the licenses. The list is that
# of native/metal/scripts/bundle.sh. Debug builds also get the web page to
# compare with (copy-scene.sh); Release has no web code.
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
mkdir -p "$app/licenses"
# Globs: some names are composed at run time, and a missing file only leaves a
# gap in the picture.
files="$(cd "$root/public" && printf '%s\n' data/seoul*.{json,bin} data/service/*.bin data/satellite/*.webp \
    art/*.png art/seoul/*.webp materials/*.{jpg,hdr})"
count=0
while IFS= read -r file; do
    src="$root/public/$file"
    dst="$app/$file"
    [[ -s $src ]] || { echo "error: missing $src" >&2; exit 1; }
    if ! cmp -s "$src" "$dst" 2>/dev/null; then
        mkdir -p "$(dirname "$dst")"
        cp "$src" "$dst"
        cmp "$src" "$dst"
    fi
    count=$((count + 1))
done <<< "$files"
(( count > 400 )) || { echo "error: only $count scene files found" >&2; exit 1; }
for file in "$app"/data/seoul-*.bin; do gzip -t "$file"; done
if find "$app" -iname '*seoulnamsan*' -o -iname '*korail*' | grep -q .; then
    echo "error: station-sign fonts must not be bundled" >&2
    exit 1
fi
cp "$root"/public/licenses/* "$app/licenses/"
cp "$root/LICENSE" "$app/licenses/LICENSE"
if [[ ${CONFIGURATION:?} == Debug ]]; then
    "$ios/scripts/copy-scene.sh" "$app"
fi
