#!/bin/bash
# Generate all current Metal screenshots before replacing any tracked file.
set -euo pipefail
cd "$(dirname "$0")/.."
dest=../../docs/images/seoul/metal
out=target/readme
mkdir -p "$out"
kg_saloon() {
    target/release/seoul-metal --headless --route Kg --station 강남 --direction 1 \
        --view saloon --time 08:00 --paused --hide-hud --capture "$out/Kg-saloon.png"
    magick "$out/Kg-saloon.png" -quality 94 "$out/Kg-saloon.jpg"
}
publish() {
    for file in "$@"; do
        test "$(magick identify -format '%wx%h' "$out/$file")" = 1440x810
    done
    for file in "$@"; do
        if ! cmp -s "$out/$file" "$dest/$file"; then
            cp "$out/$file" "$dest/$file"
            echo "Updated $file"
        fi
    done
}
# Guro: the original station drone, a drone over the flying junction 420 m
# south (Gyeongbu decks over the Gyeongin roads; a train-relative eye keeps
# the full building detail) and a fixed view of Guil's two levels.
guro_scenes() {
    target/release/seoul-metal --headless --route K1 --station 141 --time 12:00 \
        --view drone --hide-hud --capture "$out/guro.png"
    target/release/seoul-metal --headless --route K1 --station 141 --offset 420 \
        --time 12:00 --view drone --hide-hud --capture "$out/guro-junction.png"
    target/release/seoul-metal --headless --route K1 --station 142 --time 12:00 \
        --eye " -9535,38,7690" --look-at " -9590,20,7755" --fov 58 \
        --hide-hud --capture "$out/guil.png"
    for scene in guro guro-junction guil; do
        magick "$out/$scene.png" -quality 96 "$out/$scene.jpg"
    done
}
# Hangang railway bridge, K1 local (D deck) at 700 m south of the northern
# abutment. A fixed eye at window height frames 63 Square through the D and
# C trusses; the real saloon (eye=None) cannot, because 63 rises above the
# window. The third is a flight over Yeouido's eastern bank, not a window.
hangang_scenes() {
    target/release/seoul-metal --headless --route K1 --station 용산 --offset 1300 \
        --time 12:00 --eye " -2370.6,27,5223.2" --look-at " -3337,62,5122" --fov 46 \
        --hide-hud --capture "$out/hangang-window.png"
    target/release/seoul-metal --headless --route K1 --station 용산 --direction 1 \
        --offset 1795 --time 12:00 --view saloon --yaw 65 --pitch 10 --paused \
        --hide-hud --capture "$out/hangang-saloon.png"
    target/release/seoul-metal --headless --route K1 --station 용산 --offset 1300 \
        --time 12:00 --eye " -2900,28,5020" --look-at " -3337,60,5122" --fov 58 \
        --hide-hud --capture "$out/yeouido-park.png"
    for scene in hangang-window hangang-saloon yeouido-park; do
        magick "$out/$scene.png" -quality 96 "$out/$scene.jpg"
    done
}
if [[ ${1:-} == Kg-saloon ]]; then
    kg_saloon
    publish Kg-saloon.jpg
    exit
fi
if [[ ${1:-} == hangang ]]; then
    hangang_scenes
    publish hangang-window.jpg hangang-saloon.jpg yeouido-park.jpg
    exit
fi
if [[ ${1:-} == guro ]]; then
    guro_scenes
    publish guro.jpg guro-junction.jpg guil.jpg
    exit
fi
./scripts/check.sh
./scripts/check-realism.sh
./scripts/hanyang-photo.sh
./scripts/check-fleet.sh K2 Ko
kg_saloon
target/release/seoul-metal --route Kc --station 덕소 --time 12:00 \
    --eye 20563,41,-2182 --look-at 20600,33,-2187 --fov 43 \
    --hide-hud --capture "$out/freight.png"
magick "$out/freight.png" -quality 94 "$out/freight.jpg"
target/release/seoul-metal --route K2 --station 건대입구 --time 08:07 \
    --view platform --yaw 33 --pitch -5 --hide-hud --capture "$out/konkuk.png"
magick "$out/konkuk.png" -quality 96 "$out/konkuk.jpg"
target/release/seoul-metal --route K2 --station 건대입구 --direction 1 --time 08:15 \
    --seconds 11 --eye 8186,15.4,2944 --look-at 8192,13.85,2935 --fov 29 \
    --hide-hud --capture "$out/konkuk-sidewalk.png"
target/release/seoul-metal --route Kd --station 고잔 --time 11:00 \
    --view platform --hide-hud --capture "$out/gojan.png"
target/release/seoul-metal --route Kc --station 운길산 --offset 770 --time 11:00 \
    --view drone --hide-hud --capture "$out/yangsu.png"
platform() {
    target/release/seoul-metal --route "$1" --station "$2" --time 12:00 \
        --view platform --pitch 10 --hide-hud --capture "$out/$3.png"
}
platform K7 728 jayang
platform K6 648 sinnae
platform Kp 101 maglev-t1
platform K1 140 sindorim
platform K2D 234-1 dorimcheon
platform K2D 234-3 sinjeongnegeori
platform K3 316 wondang
guro_scenes
hangang_scenes
target/release/seoul-metal --route Kf --station P134 --offset 1592 --time 12:00 \
    --eye 48460,94,-28337 --look-at 48422,73,-28445 --fov 48 \
    --hide-hud --capture "$out/gapyeong.png"
# Same fixed camera as check-photo-web-metal.py; inspect both track exports.
for direction in 1 -1; do
    target/release/seoul-metal --route K2 --station 211 --direction "$direction" \
        --time 12:00 --eye 6448,106,2140 --look-at 6515,26,2234 --fov 49 \
        --hide-hud --capture "$out/seongsu-west-$direction.png"
done
stations=(sindorim guro dorimcheon sinjeongnegeori wondang)
for scene in gojan yangsu seongsu-west-1 konkuk-sidewalk jayang sinnae maglev-t1 gapyeong sindorim dorimcheon sinjeongnegeori wondang; do
    magick "$out/$scene.png" -quality 96 "$out/$scene.jpg"
done
for name in oksu hangang cheongdam-night express-ato route-map; do
    cp "target/check/$name.png" "$out/$name.png"
done
magick target/realism/hanyang-platform-1.png -quality 96 "$out/hanyang-inner.jpg"
magick target/realism/hanyang-platform--1.png -quality 96 "$out/hanyang-outer.jpg"
magick target/hanyang-photo.png -quality 96 "$out/hanyang-platform.jpg"
files=(Kg-saloon.jpg oksu.png hangang.png cheongdam-night.png express-ato.png route-map.png freight.jpg konkuk.jpg
       hanyang-inner.jpg hanyang-outer.jpg hanyang-platform.jpg gojan.jpg yangsu.jpg
       seongsu-west-1.jpg konkuk-sidewalk.jpg jayang.jpg sinnae.jpg maglev-t1.jpg gapyeong.jpg)
files+=("${stations[@]/%/.jpg}" guro-junction.jpg guil.jpg)
files+=(hangang-window.jpg hangang-saloon.jpg yeouido-park.jpg)
for scene in K2-flank K2-underfloor K2-saloon Ko-saloon; do
    magick "target/check/fleet/$scene.png" -quality 94 "$out/$scene.jpg"
    files+=("$scene.jpg")
done
publish "${files[@]}"
