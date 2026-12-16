#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-3}"
cargo test --release --locked --target-dir target
cargo build --release --locked --target-dir target
cargo test --release --locked --target-dir target metal_routes -- --ignored
bin=target/release/seoul-metal
out=target/check
mkdir -p "$out"
"$bin" --list > "$out/routes.txt"
"$bin" --help > "$out/help.txt"
grep -q -- '--headless' "$out/help.txt"
reject_capture() {
    expected=$1
    shift
    if "$bin" "$@" > "$out/invalid.log" 2>&1; then
        echo "Unexpected success: $*" >&2
        exit 1
    fi
    grep -qF -- "$expected" "$out/invalid.log"
}
reject_capture '--capture' --headless
reject_capture '--capture' --headless --capture
reject_capture '--capture' --capture --headless
reject_capture '--frames' --headless --frames 0
reject_capture '--frames' --frames 1 --capture "$out/conflict.png"
oksu() {
    "$bin" --route K3 --station 옥수 --offset 417 --view cab --speed 71 --notch 3 "$@"
}
oksu --capture "$out/oksu.png"
oksu --headless --capture "$out/oksu-headless.png"
sips -g format -g pixelWidth -g pixelHeight "$out/oksu-headless.png" > "$out/image.txt"
grep -qx '  format: png' "$out/image.txt"
grep -qx '  pixelWidth: 1440' "$out/image.txt"
grep -qx '  pixelHeight: 810' "$out/image.txt"
oksu --headless --frames 3 > "$out/frames.log"
grep -q '^Metal 3 frames ' "$out/frames.log"
oksu --headless --frames 3 --capture "$out/final.png" > "$out/final.log"
test "$(grep -c '^Saved ' "$out/final.log")" = 1
test -s "$out/final.png"
oksu --paused --frames 3 --headless --capture "$out/paused-final.png" > "$out/paused.log"
# Three 1/60 s steps at 71 km/h move about one metre unless paused.
# Allow for the initial position being printed to just one decimal place.
check_distance() {
    awk -v expected="$2" 'NR == 1 {start = $(NF-1)+0}
        /^Metal 3 frames / {error = $4-start-expected; seen = 1}
        END {exit !(seen && error >= -0.06 && error <= 0.06)}' "$1"
}
check_distance "$out/frames.log" 0.986
check_distance "$out/final.log" 0.986
check_distance "$out/paused.log" 0
"$bin" --route K1 --station 용산 --offset 1400 --view drone --capture "$out/hangang.png"
"$bin" --route K7 --station 자양 --offset 350 --view front --night --speed 61 --capture "$out/cheongdam-night.png"
"$bin" --route K9X --menu --direction -1 --capture "$out/menu.png"
"$bin" --route K5M --station 강동 --offset 430 --map --capture "$out/route-map.png"
"$bin" --route K9X --direction -1 --map --menu --capture "$out/map-fit.png"
"$bin" --route K9X --station 가양 --ato --seconds 22 --capture "$out/express-ato.png"
if [ "${WINDOW_TEST:-0}" = 1 ]; then
    "$bin" --route K3 --station 옥수 --speed 60 --notch 3 --frames 120
fi
