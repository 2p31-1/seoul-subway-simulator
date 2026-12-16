#!/bin/bash
# Run after a release build. Retain all 88 platform views for visual inspection.
set -eu
cd "$(dirname "$0")/.."
out=target/check/kgroup
mkdir -p "$out"

capture() {
    local line=$1 id=$2 dir=$3 hour=$4 file info
    file="$out/$line-$id-$dir-$hour.png"
    rm -f "$file"
    target/release/seoul-metal --route "$line" --station "$id" --direction "$dir" \
        --time "$hour:00" --hide-hud --view platform --capture "$file"
    test -s "$file"
    info=$(sips -g format -g pixelWidth -g pixelHeight "$file")
    info+=$'\n'
    if [[ $info != *"format: png"$'\n'* || $info != *"pixelWidth: 1440"$'\n'* || $info != *"pixelHeight: 810"$'\n'* ]]; then
        echo "Expected 1440×810 PNG: $file" >&2
        exit 1
    fi
}

platforms() {
    local line=$1 id dir hour
    shift
    for id in "$@"; do
        for dir in 1 -1; do
            for hour in 11 22; do
                capture "$line" "$id" "$dir" "$hour"
            done
        done
    done
}

platforms K2 210 212 213 214 215
platforms K3 327 328 331 350
platforms K1 127 128 130 131
platforms K2S 211-1
platforms K1S 127 128 130 131
platforms K1D 127 128 130 131
