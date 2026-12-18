#!/bin/bash
# Assemble an unsigned bundle: bundle.sh <executable> <output.app> [build number]
# Local packages and App Store Connect archives both use this layout.
set -euo pipefail
binary="$1"
app="$2"
build="${3:-1}"
here="$(cd "$(dirname "$0")/.." && pwd -P)"
root="$(cd "$here/../.." && pwd -P)"
resources="$app/Contents/Resources"
plist="$app/Contents/Info.plist"
version="$(sed -n 's/^version = "\(.*\)"/\1/p' "$here/Cargo.toml" | head -1)"

[[ ! -e "$app" ]] || { echo "$app already exists" >&2; exit 1; }
mkdir -p "$app/Contents/MacOS" "$resources/data" "$resources/fonts"
cp "$binary" "$app/Contents/MacOS/seoul-metal"
# Every data file named in the sources, so a new reader cannot be left out.
names="$(grep -rhoE --include='*.rs' '"seoul-[a-z0-9-]+\.(bin|json)"' "$here/src" | tr -d '"' | sort -u)"
[[ -n "$names" ]] || { echo "No data files found in src" >&2; exit 1; }
for name in $names; do
    cp "$root/public/data/$name" "$resources/data/"
    cmp "$root/public/data/$name" "$resources/data/$name"
    [[ "$name" != *.bin ]] || gzip -t "$resources/data/$name"
done
# The web game (js/game) reads the network, its timetables and the dynamics.
# Without the sound regions it runs, but the train stays silent.
mkdir -p "$resources/wasm" "$resources/audio"
cp "$root"/public/data/{seoul,seoul-map}.json "$resources/data/"
cp -R "$root/public/data/service" "$resources/data/"
cp "$root/public/wasm/rail_core.wasm" "$resources/wasm/"
cp "$root/public/audio/regions.json" "$resources/audio/"
# Pretendard (OFL 1.1) ships unmodified with its license; station-sign
# faces are local installs only and must never be packaged.
for name in Pretendard-{Regular,Medium,Bold}.ttf OFL.txt; do
    cp "$root/native/fonts/$name" "$resources/fonts/"
    cmp "$root/native/fonts/$name" "$resources/fonts/$name"
done
if find "$app" -iname '*seoulnamsan*' -o -iname '*korail*' | grep -q .; then
    echo "Station-sign fonts must not be packaged" >&2
    exit 1
fi
cp "$root"/public/licenses/{seoul,data}.md "$root/LICENSE" "$resources/"
"$here/scripts/icon.sh" "$resources/SeoulSubway.icns"
cp "$here/release/Info.plist" "$plist"
plutil -replace CFBundleShortVersionString -string "$version" "$plist"
plutil -replace CFBundleVersion -string "$build" "$plist"
plutil -lint "$plist" >/dev/null
printf 'APPL????' > "$app/Contents/PkgInfo"
# Downloaded or copied files may carry quarantine flags, which are rejected.
xattr -cr "$app"
