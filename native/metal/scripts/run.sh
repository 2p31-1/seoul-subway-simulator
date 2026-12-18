#!/bin/sh
set -eu
# Preserve the caller's working directory for relative --capture paths.
root="$(cd "$(dirname "$0")/.." && pwd)"
(cd "$root" && cargo build --release --locked --target-dir target -j "${CARGO_BUILD_JOBS:-3}")
# JavaScriptCore runs the driving code and needs this entitlement for its JIT.
bin="$root/target/release/seoul-metal"
if ! codesign -d --entitlements - "$bin" 2>/dev/null | grep -q allow-jit; then
    codesign --force --sign - --timestamp=none --entitlements "$root/jit.entitlements" "$bin"
fi
exec "$bin" "$@"
