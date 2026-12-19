#!/bin/sh
set -eu
# Preserve the caller's working directory for relative --capture paths.
root="$(cd "$(dirname "$0")/.." && pwd)"
# Only comparisons with the web code need JavaScriptCore.
features=
case " $* " in *" --live "*) features="--features web-oracle";; esac
(cd "$root" && cargo build --release --locked --target-dir target -j "${CARGO_BUILD_JOBS:-3}" $features)
bin="$root/target/release/seoul-metal"
# It needs this entitlement for its JIT.
if [ -n "$features" ] && ! codesign -d --entitlements - "$bin" 2>/dev/null | grep -q allow-jit; then
    codesign --force --sign - --timestamp=none --entitlements "$root/jit.entitlements" "$bin"
fi
exec "$bin" "$@"
