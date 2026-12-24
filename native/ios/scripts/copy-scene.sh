#!/bin/bash
# Called by copy-assets.sh in Debug builds with SEOUL_RUST_FEATURES=web-oracle: the web page for the app
# (native/ios/Scene), built from src/ into <App>.app/scene on each build, and
# the files which only it reads.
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
cd "$root/native/assets"
for file in wasm/rail_core.wasm audio/{regions.json,field.wav,rail.js}; do
    copy "$file" "$app/$file"
done
fonts="$root/node_modules"
copy "$fonts/@fontsource-variable/inter/LICENSE" "$app/licenses/Inter-OFL.txt"
copy "$fonts/@fontsource/barlow-condensed/LICENSE" "$app/licenses/BarlowCondensed-OFL.txt"
node "$root/native/ios/Scene/build.mjs" "$app/scene"
[[ -s $app/scene/index.html ]] || { echo "error: the page was not built" >&2; exit 1; }
