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
mkdir -p "$app/Contents/MacOS" "$resources/data"
cp "$binary" "$app/Contents/MacOS/seoul-metal"
# The scene reads its files by the same paths as below native/assets/. Globs: some
# names are composed at run time, and a missing file only leaves a gap in the
# picture.
files="$(cd "$root/native/assets" && printf '%s\n' data/seoul*.{json,bin} data/service/* data/town/*.bin data/satellite/*.webp \
    art/*.png art/seoul/*.webp materials/*.{jpg,hdr} audio/regions.json)"
scene=0
while IFS= read -r file; do
    mkdir -p "$resources/$(dirname "$file")"
    cp "$root/native/assets/$file" "$resources/$file"
    cmp "$root/native/assets/$file" "$resources/$file"
    scene=$((scene + 1))
done <<< "$files"
(( scene > 400 )) || { echo "Only $scene scene files found" >&2; exit 1; }
for file in "$resources"/data/seoul-*.bin; do gzip -t "$file"; done
cp "$root"/native/assets/licenses/{seoul,data}.md "$root/LICENSE" "$resources/"
cp -R "$root/native/assets/licenses" "$resources/"
"$here/scripts/icon.sh" "$resources/SeoulSubway.icns"
cp "$here/release/Info.plist" "$plist"
plutil -replace CFBundleShortVersionString -string "$version" "$plist"
plutil -replace CFBundleVersion -string "$build" "$plist"
plutil -lint "$plist" >/dev/null
printf 'APPL????' > "$app/Contents/PkgInfo"
# Downloaded or copied files may carry quarantine flags, which are rejected.
xattr -cr "$app"
# No operator's name may be in the app. See docs/metal-parity/operators.md.
"$here/scripts/check-names.py" "$app"
