#!/bin/bash
# Generate all current Metal screenshots before replacing any tracked file.
set -euo pipefail
cd "$(dirname "$0")/.."
dest=../../docs/images/seoul/metal
out=target/readme
mkdir -p "$out"
./scripts/check.sh
./scripts/check-realism.sh
./scripts/hanyang-photo.sh
./scripts/check-fleet.sh K2 Ko
target/release/seoul-metal --route Kc --station 덕소 --time 12:00 \
    --eye 20563,41,-2182 --look-at 20600,33,-2187 --fov 43 \
    --hide-hud --capture "$out/freight.png"
magick "$out/freight.png" -quality 94 "$out/freight.jpg"
target/release/seoul-metal --route K2 --station 건대입구 --time 08:07 \
    --view platform --yaw 33 --pitch -5 --hide-hud --capture "$out/konkuk.png"
magick "$out/konkuk.png" -quality 96 "$out/konkuk.jpg"
for name in oksu hangang cheongdam-night express-ato route-map; do
    cp "target/check/$name.png" "$out/$name.png"
done
magick target/realism/hanyang-platform-1.png -quality 96 "$out/hanyang-inner.jpg"
magick target/realism/hanyang-platform--1.png -quality 96 "$out/hanyang-outer.jpg"
magick target/hanyang-photo.png -quality 96 "$out/hanyang-platform.jpg"
files=(oksu.png hangang.png cheongdam-night.png express-ato.png route-map.png freight.jpg konkuk.jpg
       hanyang-inner.jpg hanyang-outer.jpg hanyang-platform.jpg)
for scene in K2-flank K2-underfloor K2-saloon Ko-saloon; do
    magick "target/check/fleet/$scene.png" -quality 94 "$out/$scene.jpg"
    files+=("$scene.jpg")
done
for file in "${files[@]}"; do
    test "$(magick identify -format '%wx%h' "$out/$file")" = 1440x810
done
for file in "${files[@]}"; do
    if ! cmp -s "$out/$file" "$dest/$file"; then
        cp "$out/$file" "$dest/$file"
        echo "Updated $file"
    fi
done
