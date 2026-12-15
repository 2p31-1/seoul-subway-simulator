#!/bin/sh
set -eu
# Preserve the caller's working directory for relative --capture paths.
root="$(cd "$(dirname "$0")/.." && pwd)"
(cd "$root" && cargo build --release --locked --target-dir target -j "${CARGO_BUILD_JOBS:-3}")
exec "$root/target/release/seoul-metal" "$@"
