#!/bin/sh
# Bakes which triangles of the passengers are left at each distance into
# passengers/thin.bin. Run it after changing any mesh of theirs, and after
# marks.sh, for the light is part of what must stay. The test compares the
# file with the meshes otherwise.
set -e
cd "$(dirname "$0")/../../native/metal"
RIDER_THIN="$PWD/src/port/scene/passengers/thin.bin" cargo test --release -p seoul-port --lib -- the_baked_triangles
