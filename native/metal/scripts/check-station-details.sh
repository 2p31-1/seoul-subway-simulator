#!/bin/bash
# Run after a release build. Retain the day/night pairs for visual inspection.
set -eu
cd "$(dirname "$0")/.."
out=target/check/station-details
mkdir -p "$out"

capture() {
    local route=$1 station=$2 direction=$3 period time file info name=$1
    shift 3
    if [[ ${1:-} == --pose ]]; then
        name+="-$station-$2"
        shift 2
    fi
    if [[ $direction == -1 ]]; then name+=-reverse; fi
    for period in day night; do
        case $period in
            day) time=11:00 ;;
            night) time=22:00 ;;
        esac
        file="$out/$name-$period.png"
        rm -f "$file"
        target/release/seoul-metal --route "$route" --station "$station" --direction "$direction" \
            --time "$time" --hide-hud --capture "$file" "$@"
        test -s "$file"
        info=$(sips -g format -g pixelWidth -g pixelHeight "$file")
        if [[ $info != *"format: png"* || $info != *"pixelWidth: 1440"* || $info != *"pixelHeight: 810"* ]]; then
            echo "Expected 1440×810 PNG: $file" >&2
            exit 1
        fi
    done
}

for dir in 1 -1; do
    capture K2 211 "$dir" --view platform
    capture K2S 211 "$dir" --view platform
done
capture K3 335 1 --view platform
capture K4 431 1 --view platform
capture K5 527 1 --view platform
capture K5M 527 1 --view platform
capture K7 728 1 --view platform
capture K8 820 1 --view platform
capture K9 912 1 --view platform
capture Kd K250 1 --view platform

# K9X skips Seonyudo (912). Its centre is 916 m before Dangsan (913).
# Place the six-car train's nose 40 m before the centre, facing the platform.
capture K9X 913 1 --offset -1015 --speed 65 --view front --yaw 28

# Keep the original review filenames stable. For the expanded set, include
# station and camera pose so that stops sharing a route cannot overwrite one another.
out+=/batch2
mkdir -p "$out"
platforms() {
    local route=$1 stop dir
    shift
    for stop in "$@"; do
        for dir in 1 -1; do
            capture "$route" "$stop" "$dir" --pose platform --view platform
        done
    done
}

platforms K5 510 533 547 558
platforms K5M 510 533 547
platforms K6 610 613 631 640 648
platforms K7 709 746 761
platforms K8 804 805 806 807 808

# Beomgol: fix the camera above the east side of the pitch in world space.
for route in Kj KjD; do
    for dir in 1 -1; do
        capture "$route" U112 "$dir" --pose pitch --offset "$((68 * dir))" \
            --eye 5780,120,-18148 --look-at 5736,45,-18148 --fov 60
    done
done
