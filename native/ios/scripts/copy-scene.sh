#!/bin/bash
# Called by copy-assets.sh: the web scene code and every file it reads, for
# the hidden WKWebView (SceneWebHost.swift). Paths below <App>.app are the
# same as in public/. scene-host.js is bundled from src/ on each build.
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
    wasm/rail_core.wasm audio/regions.json; do
    copy "$file" "$app/$file"
done
fonts="$root/node_modules"
copy "$fonts/@fontsource-variable/inter/files/inter-latin-wght-normal.woff2" "$app/scene-fonts/inter-latin-wght-normal.woff2"
copy "$fonts/@fontsource/barlow-condensed/files/barlow-condensed-latin-600-normal.woff2" "$app/scene-fonts/barlow-condensed-latin-600-normal.woff2"
copy "$fonts/@fontsource-variable/inter/LICENSE" "$app/licenses/Inter-OFL.txt"
copy "$fonts/@fontsource/barlow-condensed/LICENSE" "$app/licenses/BarlowCondensed-OFL.txt"
copy "$root/native/ios/Scene/scene-worker.js" "$app/scene-worker.js"
bundle="$(mktemp -d)"
trap 'rm -rf "$bundle"' EXIT
node "$root/native/metal/js/host/build.mjs" "$bundle/scene-host.js" --minify
copy "$bundle/scene-host.js" "$app/scene-host.js"
# The start page, the game and the scene in one script.
if [[ -f $root/native/metal/js/host/app.js ]]; then
    node "$root/native/metal/js/host/build.mjs" "$bundle/scene-app.js" --minify --app
    copy "$bundle/scene-app.js" "$app/scene-app.js"
fi
