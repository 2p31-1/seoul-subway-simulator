#!/bin/bash
# Xcode "Build Rust engine" phase: cargo-builds libseoul_metal.a for the
# active SDK. Works standalone too:
#   PLATFORM_NAME=iphonesimulator CONFIGURATION=Debug native/ios/scripts/build-rust.sh
# SEOUL_RUST_FEATURES=web-oracle adds the web code to compare with (development).
set -euo pipefail
ios="$(cd "$(dirname "$0")/.." && pwd -P)"
crate="$(cd "$ios/../metal" && pwd -P)"
platform="${PLATFORM_NAME:?PLATFORM_NAME must be iphoneos or iphonesimulator}"
configuration="${CONFIGURATION:-Debug}"

case "$platform" in
    iphoneos) triple=aarch64-apple-ios ;;
    iphonesimulator) triple=aarch64-apple-ios-sim ;;
    *) echo "error: unsupported PLATFORM_NAME=$platform (arm64 iOS device/simulator only)" >&2; exit 1 ;;
esac
# Only arm64 slices exist; reject an x86_64 simulator request early.
for arch in ${ARCHS:-arm64}; do
    [[ $arch == arm64 ]] || { echo "error: unsupported arch $arch; build for arm64 only" >&2; exit 1; }
done
profile="${SEOUL_RUST_PROFILE:-}"
if [[ -z $profile ]]; then
    [[ $configuration == Release ]] && profile=release || profile=debug
fi
[[ $profile == release ]] && profile_flag=--release || profile_flag=

# Xcode runs phases with a minimal PATH; cargo lives here, and node for
# SEOUL_RUST_FEATURES=web-oracle.
export PATH="${CARGO_HOME:-$HOME/.cargo}/bin:/opt/homebrew/bin:/usr/local/bin:$PATH"
# The default rustup toolchain may be old; the crate pins stable, which has
# both iOS targets. Never install targets from a build phase.
export RUSTUP_TOOLCHAIN="${SEOUL_RUSTUP_TOOLCHAIN:-stable}"
if ! rustup target list --installed --toolchain "$RUSTUP_TOOLCHAIN" 2>/dev/null | grep -qx "$triple"; then
    echo "error: Rust target $triple missing from toolchain $RUSTUP_TOOLCHAIN (rustup target add $triple --toolchain $RUSTUP_TOOLCHAIN)" >&2
    exit 1
fi
if ! grep -q 'staticlib' "$crate/Cargo.toml"; then
    echo "error: native/metal/Cargo.toml has no [lib] crate-type staticlib yet" >&2
    exit 1
fi

# Xcode exports SDKROOT and friends for the iOS SDK; cargo build scripts are
# compiled for the macOS host and must not inherit them.
unset SDKROOT LIBRARY_PATH CPATH C_INCLUDE_PATH CPLUS_INCLUDE_PATH OBJROOT SYMROOT
export IPHONEOS_DEPLOYMENT_TARGET="${IPHONEOS_DEPLOYMENT_TARGET:-17.0}"
target_dir="${SEOUL_RUST_TARGET_DIR:-$crate/target}"
if [[ $profile == release ]]; then
    # Line tables for the archive's dSYM, without local folder names.
    repo="$(cd "$crate/../.." && pwd -P)"
    export CARGO_PROFILE_RELEASE_DEBUG=line-tables-only
    export CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$repo=seoul"$'\x1f'"--remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=cargo"
fi

cd "$crate"
cargo build --lib --locked $profile_flag ${SEOUL_RUST_FEATURES:+--features "$SEOUL_RUST_FEATURES"} --target "$triple" --target-dir "$target_dir" \
    --jobs "${CARGO_BUILD_JOBS:-3}"
lib="$target_dir/$triple/$profile/libseoul_metal.a"
test -s "$lib" || { echo "error: cargo did not produce $lib" >&2; exit 1; }
# Fail loudly if the archive is for the wrong platform. Depending on the
# otool version LC_BUILD_VERSION prints the number or the name.
if [[ $platform == iphonesimulator ]]; then
    want='^(7|IOSSIMULATOR)$'
else
    want='^(2|IOS)$'
fi
platforms="$(otool -l "$lib" | awk '$1 == "platform" { print $2 }' | sort -u)"
if [[ -z $platforms ]] || grep -Evq "$want" <<<"$platforms"; then
    echo "error: $lib has Mach-O platform(s) '$(echo $platforms)', expected $want for $platform" >&2
    exit 1
fi
echo "$lib"
