#!/bin/bash
# Run after a release build. Retain the day/night pairs for visual inspection.
set -eu
cd "$(dirname "$0")/.."
out=target/check/station-details
mkdir -p "$out"

capture() {
    local route=$1 station=$2 direction=$3 period time file info name=$1
    shift 3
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
