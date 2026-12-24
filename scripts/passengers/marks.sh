#!/bin/sh
# Bakes the light on the heads and hands of passengers into
# passengers/faces/marks.bin. Run it after changing faces.py, hand.rs or the
# neck in portrait.rs. The test compares the file with the meshes otherwise.
set -e
cd "$(dirname "$0")/../../native/metal"
RIDER_LIGHT="$PWD/src/port/scene/passengers/faces/marks.bin" cargo test --release -p seoul-port --lib -- the_baked_light
