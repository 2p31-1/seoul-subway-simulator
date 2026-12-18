#!/bin/bash
# Called by copy-assets.sh: the web page for the app (native/ios/Scene) and
# every file it reads. Paths below <App>.app are the same as in public/; the
# page itself is built from src/ into <App>.app/scene on each build.
#   copy-scene.sh <App>.app
set -euo pipefail
root="$(cd "$(dirname "$0")/../../.." && pwd -P)"
app="$1"
[[ $app == *.app && -d $app ]] || { echo "error: '$app' is not an existing .app bundle" >&2; exit 1; }
export PATH="/opt/homebrew/bin:/usr/local/bin:$PATH"
copy() { # <source> <destination>
    [[ -s $1 ]] || { echo "error: missing $1" >&2; exit 1; }
    cmp -s "$1" "$2" 2>/dev/null && return
    mkdir -p "$(dirname "$2")"
    cp "$1" "$2"
    cmp "$1" "$2"
}
cd "$root/public"
for file in data/seoul.json data/seoul-{buildings,cover,dem,hills,han-water,infill,power,road-features,shops,streets,woodland,yards}.bin \
    data/seoul-campus.json data/service/*.bin data/satellite/*.webp \
    art/{boulevard,car-ads,facades,posters,riverside-trees}.png materials/*.{jpg,hdr} \
    wasm/rail_core.wasm audio/{regions.json,field.wav,rail.js}; do
    copy "$file" "$app/$file"
done
fonts="$root/node_modules"
copy "$fonts/@fontsource-variable/inter/LICENSE" "$app/licenses/Inter-OFL.txt"
copy "$fonts/@fontsource/barlow-condensed/LICENSE" "$app/licenses/BarlowCondensed-OFL.txt"
node "$root/native/ios/Scene/build.mjs" "$app/scene"
[[ -s $app/scene/index.html ]] || { echo "error: the page was not built" >&2; exit 1; }
