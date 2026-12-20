#!/bin/sh
# Tests, then pictures without a window. The pictures stay in target/check.
set -eu
cd "$(dirname "$0")/.."
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-3}"
cargo test --release --locked --target-dir target
cargo build --release --locked --target-dir target
if xcrun metal --version > /dev/null 2>&1; then
    python3 scripts/check-msl.py
else
    echo 'Metal Toolchain이 없어 iOS용 셰이더 점검을 건너뜀' >&2
fi
bin=target/release/seoul-metal
out=target/check
mkdir -p "$out"
"$bin" --list > "$out/routes.txt"
grep -q '^K9X ' "$out/routes.txt"
"$bin" --help | grep -q -- '--capture'
refuse() {
    expected=$1
    shift
    if "$bin" "$@" > "$out/invalid.log" 2>&1; then
        echo "Unexpected success: $*" >&2
        exit 1
    fi
    grep -qF -- "$expected" "$out/invalid.log"
}
refuse '--capture' --headless
refuse '--capture' --headless --capture
refuse '--capture' --capture --headless
refuse '--frames' --capture "$out/invalid.png" --frames 0
refuse '--speed' --speed 60
shot() {
    file="$out/$1.png"
    shift
    rm -f "$file"
    "$bin" --mute --date 2026-03-20 "$@" --capture "$file"
    sips -g format -g pixelWidth -g pixelHeight "$file" > "$out/image.txt"
    grep -qx '  format: png' "$out/image.txt"
    grep -qx '  pixelWidth: 1440' "$out/image.txt"
    grep -qx '  pixelHeight: 810' "$out/image.txt"
}
shot oksu --route K3 --station 옥수 --offset 417 --speed 71 --notch 3
shot hangang --route K1 --station 용산 --offset 1400 --view drone
shot cheongdam-night --route K7 --station 자양 --offset 350 --view front --night --speed 61
shot menu --route K9X --direction -1 --menu
shot route-map --route K5M --station 강동 --offset 430 --map
# Three steps of 1/60 s at 71 km/h are about one metre.
shot moved --route K3 --station 옥수 --offset 417 --speed 71 --frames 3 > "$out/moved.log"
grep -q '^3프레임 ' "$out/moved.log"
"$bin" --native --mute --play scripts/play/native/driving.txt
