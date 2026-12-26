#!/bin/bash
# Take the pictures of the two READMEs again, without a window.
#   refresh-readme.sh [name ...]   only these; without names all of them
# Needs the release build and ImageMagick. Nothing is replaced unless all work.
set -euo pipefail
cd "$(dirname "$0")/.."
dest=../../docs/images/seoul/metal
out=target/readme
mkdir -p "$out"
wanted=" $* "
files=()
# shot <file> <options>: the trip at noon on the equinox, without the desk.
shot() {
    local file=$1 name=${1%.*}
    shift
    [[ "$wanted" == "  " || "$wanted" == *" $name "* ]] || return 0
    target/release/seoul-metal --mute --date 2026-03-20 --time 12:00 "$@" --capture "$out/$name.png"
    if [[ $file == *.jpg ]]; then magick "$out/$name.png" -quality 94 "$out/$file"; fi
    test "$(magick identify -format '%wx%h' "$out/$file")" = 1440x810
    files+=("$file")
}
# The eye of somebody on the platform, 40 m behind the stop: between the
# tracks, or beside them on the right.
island() {
    local file=$1
    shift
    shot "$file" --view free --spot -40,-3.6,2.75 --yaw 12 --hide-hud "$@"
}
side() {
    local file=$1
    shift
    shot "$file" --view free --spot -40,3.6,2.75 --yaw -12 --hide-hud "$@"
}

shot oksu.png --route K3 --station 옥수 --offset 417 --speed 71 --notch 3
shot hangang.png --route K1 --station 용산 --offset 1400 --view drone
shot cheongdam-night.png --route K7 --station 자양 --offset 350 --view front --time 22:00 --speed 61
shot route-map.png --route K5M --station 강동 --offset 430 --map
shot gapyeong.jpg --route Kf --station P134 --offset 1592 --eye 48460,94,-28337 --look-at 48422,73,-28445 --fov 48 --hide-hud

shot live-cab.jpg --route K3 --station 옥수 --offset 250 --speed 69 --notch 4
shot live-train.jpg --route K3 --station 옥수 --offset 260 --speed 70 --notch 4 --view exterior
shot live-saloon.jpg --route K3 --station 옥수 --view passenger --doors
shot live-night.jpg --route K7 --station 자양 --offset 350 --speed 64 --notch 4 --time 20:30
shot live-drone.jpg --route K1 --station 용산 --offset 1400 --speed 50 --view drone
shot live-hanyang.jpg --route K2 --station 한양대 --view drone --hide-hud
shot live-select.jpg --route K3 --station 옥수 --menu
shot native-cab.jpg --route K7 --station 자양 --offset 440 --speed 33 --notch 4

side hanyang-outer.jpg --route K2 --station 한양대 --direction -1
shot hanyang-platform.jpg --route K2 --station 한양대 --direction -1 --offset -310 --time 09:52 \
    --eye 5800.98,25.19,1073.00 --look-at 5811.93,20.26,1113.00 --fov 49 --hide-hud
side konkuk.jpg --route K2 --station 건대입구 --time 08:07
side jayang.jpg --route K7 --station 728
side sinnae.jpg --route K6 --station 648
island gojan.jpg --route Kd --station 고잔 --time 11:00
shot maglev-t1.jpg --view free --spot -21,1.4,2.4 --yaw -2 --hide-hud --route Kp --station 101
side sindorim.jpg --route K1 --station 140
side dorimcheon.jpg --route K2D --station 234-1
side sinjeongnegeori.jpg --route K2D --station 234-3
side wondang.jpg --route K3 --station 316

shot Kg-saloon.jpg --route Kg --station 강남 --view passenger --time 08:00 --hide-hud
shot K2-saloon.jpg --route K2 --station 성수 --view passenger --hide-hud
shot Ko-saloon.jpg --route Ko --station 운정중앙 --view passenger --hide-hud
shot K2-flank.jpg --route K2 --station 성수 --offset 500 --view exterior --hide-hud

shot guro.jpg --route K1 --station 141 --view drone --orbit 170,120 --yaw 60 --hide-hud
shot guro-junction.jpg --route K1 --station 141 --offset 420 --view drone --hide-hud
shot guil.jpg --route K1 --station 142 --eye -9535,38,7690 --look-at -9590,20,7755 --fov 58 --hide-hud
# A fixed eye at window height, the real saloon, and a flight over the bank.
shot hangang-window.jpg --route K1 --station 용산 --offset 1300 --eye -2370.6,27,5223.2 --look-at -3337,62,5122 --fov 46 --hide-hud
shot hangang-saloon.jpg --route K1 --station 용산 --offset 1795 --view window --hide-hud
shot yeouido-park.jpg --route K1 --station 용산 --offset 1300 --eye -2900,28,5020 --look-at -3337,60,5122 --fov 58 --hide-hud
shot seongsu-west-1.jpg --route K2 --station 211 --eye 6448,106,2140 --look-at 6515,26,2234 --fov 49 --hide-hud
shot yangsu.jpg --route Kc --station 운길산 --offset 770 --time 11:00 --view drone --hide-hud

# One map for two lines, a rebuilt station, a street exit and the pillars between the tracks, in summer.
shot sangbong.jpg --route Kc --station 상봉 --date 2026-06-10 --eye 9470.8,67,-3390.4 --look-at 9606.9,33,-3460.7 --fov 50 --hide-hud
shot susaek.jpg --route Kc --station 수색 --date 2026-06-10 --eye -7345,52,-1810 --look-at -7305,6,-1655 --fov 45 --hide-hud
shot sinjeong-exit.jpg --route K5 --station 신정 --date 2026-06-10 --eye -10911.14,32.58,4559.36 --look-at -10918.3,32.32,4563.89 --fov 58 --hide-hud
shot samseongjungang.jpg --route K9 --station 삼성중앙 --offset -100 --view front --date 2026-06-10 --hide-hud

if [[ ${#files[@]} == 0 ]]; then
    echo "No such picture:$wanted" >&2
    exit 1
fi
for file in "${files[@]}"; do
    if ! cmp -s "$out/$file" "$dest/$file"; then
        cp "$out/$file" "$dest/$file"
        echo "Updated $file"
    fi
done
