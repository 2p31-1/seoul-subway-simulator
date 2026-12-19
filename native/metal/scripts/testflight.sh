#!/bin/bash
# Build, sign and upload the Metal app to App Store Connect.
#   testflight.sh archive   build the app, test it in the sandbox, make an archive
#   testflight.sh check     test an existing ARCHIVE in the sandbox again
#   testflight.sh export    archive, then write a signed installer package
#   testflight.sh upload    archive, export, then send the build to TestFlight
#
# TEAM_ID         Apple Developer team (required for export and upload)
# BUILD_NUMBER    must increase with every upload; default is UTC yymmddHHMM
#                 (ARCHIVE uses the number already in the archive)
# ARCHS           "arm64" (default) or "arm64 x86_64"
# ARCHIVE         reuse an existing .xcarchive instead of building
# ASC_KEY_ID, ASC_ISSUER_ID, ASC_KEY_PATH
#                 optional API key; otherwise the account in Xcode is used
set -euo pipefail
action="${1:-archive}"
case "$action" in archive | check | export | upload) ;; *)
    sed -n '2,16s/^# \{0,1\}//p' "$0"
    exit 2
    ;;
esac
if [[ -n "${ARCHIVE:-}" ]]; then
    ARCHIVE="$(cd "$ARCHIVE" && pwd -P)"
    BUILD_NUMBER="$(plutil -extract ApplicationProperties.CFBundleVersion raw "$ARCHIVE/Info.plist")"
fi
cd "$(dirname "$0")/.."
here="$PWD"
if [[ "$action" == export || "$action" == upload ]]; then : "${TEAM_ID:?Set TEAM_ID to the Apple Developer team}"; fi
build="${BUILD_NUMBER:-$(date -u +%y%m%d%H%M)}"
out="$here/target/testflight/$build"
archive="${ARCHIVE:-$out/SeoulMetal.xcarchive}"
bundle_app="Products/Applications/SeoulMetal.app"
entitlements="$here/release/SeoulMetal.entitlements"
minimum="$(plutil -extract LSMinimumSystemVersion raw release/Info.plist)"
mkdir -p "$out"

make_archive() {
    [[ ! -e "$archive" ]] || { echo "$archive already exists" >&2; exit 1; }
    local repo binaries=() arch triple
    repo="$(cd ../.. && pwd -P)"
    export MACOSX_DEPLOYMENT_TARGET="$minimum"
    export CARGO_PROFILE_RELEASE_DEBUG=line-tables-only
    # Keep local directories out of panic messages and debug information.
    export CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$repo=seoul"$'\x1f'"--remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=cargo"
    for arch in ${ARCHS:-arm64}; do
        case "$arch" in
            arm64) triple=aarch64-apple-darwin ;;
            x86_64) triple=x86_64-apple-darwin ;;
            *) echo "Unknown architecture $arch" >&2; exit 2 ;;
        esac
        cargo build --release --locked --target-dir target --target "$triple" --jobs "${CARGO_BUILD_JOBS:-3}"
        binaries+=("target/$triple/release/seoul-metal")
    done
    local stage="$out/archive.tmp"
    rm -rf "$stage"
    mkdir -p "$stage/Products/Applications" "$stage/dSYMs"
    lipo -create "${binaries[@]}" -output "$out/seoul-metal"
    dsymutil "$out/seoul-metal" -o "$stage/dSYMs/SeoulMetal.app.dSYM"
    strip -S -x "$out/seoul-metal"
    local app="$stage/$bundle_app"
    scripts/bundle.sh "$out/seoul-metal" "$app" "$build"
    rm "$out/seoul-metal"
    # Record the SDK and host, as an Xcode build would do.
    local plist="$app/Contents/Info.plist" sdk
    sdk="$(xcrun --sdk macosx --show-sdk-version)"
    plutil -insert BuildMachineOSBuild -string "$(sw_vers -buildVersion)" "$plist"
    plutil -insert DTCompiler -string com.apple.compilers.llvm.clang.1_0 "$plist"
    plutil -insert DTPlatformName -string macosx "$plist"
    plutil -insert DTPlatformVersion -string "$sdk" "$plist"
    plutil -insert DTPlatformBuild -string "$(xcrun --sdk macosx --show-sdk-build-version)" "$plist"
    plutil -insert DTSDKName -string "macosx$sdk" "$plist"
    plutil -insert DTSDKBuild -string "$(xcrun --sdk macosx --show-sdk-build-version)" "$plist"
    plutil -insert DTXcode -string "$(xcodebuild -version | awk 'NR==1{split($2,v,".");printf "%02d%d%d",v[1],v[2],v[3]}')" "$plist"
    plutil -insert DTXcodeBuild -string "$(xcodebuild -version | awk 'NR==2{print $3}')" "$plist"
    # The export step replaces this signature and keeps the entitlements.
    codesign --force --sign - --timestamp=none --options runtime --entitlements "$entitlements" "$app"
    codesign --verify --strict "$app"

    local info="$stage/Info.plist" key
    plutil -create xml1 "$info"
    plutil -insert ArchiveVersion -integer 2 "$info"
    plutil -insert CreationDate -date "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$info"
    plutil -insert Name -string SeoulMetal "$info"
    plutil -insert SchemeName -string SeoulMetal "$info"
    plutil -insert ApplicationProperties -dictionary "$info"
    plutil -insert ApplicationProperties.ApplicationPath -string Applications/SeoulMetal.app "$info"
    plutil -insert ApplicationProperties.Architectures -array "$info"
    for arch in ${ARCHS:-arm64}; do
        plutil -insert ApplicationProperties.Architectures -string "$arch" -append "$info"
    done
    for key in CFBundleIdentifier CFBundleShortVersionString CFBundleVersion; do
        plutil -insert "ApplicationProperties.$key" -string "$(plutil -extract "$key" raw "$plist")" "$info"
    done
    plutil -insert ApplicationProperties.SigningIdentity -string "" "$info"
    if [[ -n "${TEAM_ID:-}" ]]; then
        plutil -insert ApplicationProperties.Team -string "$TEAM_ID" "$info"
    fi
    mv "$stage" "$archive"
}

# Render from a copy with the same entitlements. Its own identifier keeps the
# container of an installed TestFlight build separate from this ad-hoc copy.
check_sandbox() {
    local check="$out/check" id app container
    app="$check/SeoulMetal.app"
    rm -rf "$check"
    mkdir "$check"
    cp -R "$archive/$bundle_app" "$app"
    id="$(plutil -extract CFBundleIdentifier raw "$app/Contents/Info.plist").check"
    container="$HOME/Library/Containers/$id"
    plutil -replace CFBundleIdentifier -string "$id" "$app/Contents/Info.plist"
    codesign --force --sign - --timestamp=none --options runtime --entitlements "$entitlements" "$app"
    # A path outside the container must be refused. This first run also
    # makes the container.
    if (cd / && env -u SEOUL_DATA "$app/Contents/MacOS/seoul-metal" --mute --capture "$out/escape.png") >/dev/null 2>&1 ||
        [[ -e "$out/escape.png" ]]; then
        echo "The app is not sandboxed" >&2
        exit 1
    fi
    # The window's own code from the bundled files only: start screen, an elevated
    # station (Line 3) and an underground one (Line 5), with frame times.
    local route
    for route in K3 K5; do
        sed -e "s|@ROUTE@|$route|" -e "s|@STATION@|$([[ $route == K3 ]] && echo 옥수 || echo 광화문)|" -e "s|@SHOT@|$container/Data/tmp/$route|" \
            release/scene-check.play > "$container/Data/tmp/$route.play"
        (cd / && env -u SEOUL_DATA "$app/Contents/MacOS/seoul-metal" --native --mute --size 1440x810 \
            --wall 1774008000000 --play "$container/Data/tmp/$route.play") 2>&1 | tee "$out/scene-$route.log"
        grep -q "^stage = On" "$out/scene-$route.log" || { echo "The $route scene did not start" >&2; exit 1; }
        cp "$container/Data/tmp/$route"-{menu,drive}.png "$out/"
    done
    rm -rf "$check" "$container"
    echo "Sandbox renders: $out/{K3,K5}-{menu,drive}.png"
}

export_archive() {
    local destination="$1" options="$out/ExportOptions-$1.plist" auth=()
    cp release/ExportOptions.plist "$options"
    plutil -replace destination -string "$destination" "$options"
    plutil -insert teamID -string "$TEAM_ID" "$options"
    if [[ -n "${ASC_ISSUER_ID:-}" ]]; then
        : "${ASC_KEY_ID:?Set ASC_KEY_ID together with ASC_ISSUER_ID}"
        auth=(-authenticationKeyID "$ASC_KEY_ID" -authenticationKeyIssuerID "$ASC_ISSUER_ID"
            -authenticationKeyPath "${ASC_KEY_PATH:-$HOME/.appstoreconnect/private_keys/AuthKey_$ASC_KEY_ID.p8}")
    fi
    xcodebuild -exportArchive -archivePath "$archive" -exportOptionsPlist "$options" \
        -exportPath "$out/$destination" -allowProvisioningUpdates ${auth[@]+"${auth[@]}"}
}

check_package() {
    local pkg expanded="$out/expanded" app
    pkg="$(ls "$out"/export/*.pkg)"
    pkgutil --check-signature "$pkg"
    rm -rf "$expanded"
    pkgutil --expand-full "$pkg" "$expanded"
    app="$(find "$expanded" -type d -name SeoulMetal.app -prune)"
    codesign --verify --deep --strict --verbose=2 "$app"
    codesign -dvv --entitlements - "$app"
    [[ -f "$app/Contents/embedded.provisionprofile" ]] || { echo "No provisioning profile" >&2; exit 1; }
    rm -rf "$expanded"
    echo "Package: $pkg"
}

if [[ -z "${ARCHIVE:-}" ]]; then
    make_archive
    check_sandbox
elif [[ "$action" == check ]]; then
    check_sandbox
fi
echo "Archive: $archive"
if [[ "$action" == export || "$action" == upload ]]; then
    export_archive export
    check_package
fi
if [[ "$action" == upload ]]; then
    export_archive upload
    echo "Uploaded build $build. It appears in TestFlight after processing."
fi
