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
"$bin" --route K3 --station 옥수 --offset 417 --view cab --speed 71 --notch 3 --capture "$out/oksu.png"
"$bin" --route K1 --station 용산 --offset 1400 --view drone --capture "$out/hangang.png"
"$bin" --route K7 --station 자양 --offset 350 --view front --night --speed 61 --capture "$out/cheongdam-night.png"
"$bin" --route K9X --menu --direction -1 --capture "$out/menu.png"
"$bin" --route K5M --station 강동 --offset 430 --map --capture "$out/route-map.png"
"$bin" --route K9X --direction -1 --map --menu --capture "$out/map-fit.png"
"$bin" --route K9X --station 가양 --ato --seconds 22 --capture "$out/express-ato.png"
if [ "${WINDOW_TEST:-0}" = 1 ]; then
    "$bin" --route K3 --station 옥수 --speed 60 --notch 3 --frames 120
fi
