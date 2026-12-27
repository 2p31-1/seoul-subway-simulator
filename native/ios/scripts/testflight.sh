#!/bin/bash
# Archive, sign and upload the iPhone/iPad app to App Store Connect.
#   testflight.sh archive   release build and signed archive
#   testflight.sh export    archive, then write a signed .ipa
#   testflight.sh upload    archive, export, then send the build to TestFlight
#
# TEAM_ID         Apple Developer team (required)
# BUILD_NUMBER    required unless ARCHIVE is set; must be larger than the last
#                 iOS upload of the same version
# ARCHIVE         reuse an existing .xcarchive instead of building
# ASC_KEY_ID, ASC_ISSUER_ID, ASC_KEY_PATH
#                 App Store Connect API key for TESTFLIGHT_GROUP
# ASC_SIGN=1      also sign and upload with that key, not the account in Xcode
# TESTFLIGHT_GROUP
#                 internal group which gets the uploaded build once it is
#                 processed (needs the API key). Without it nothing is assigned.
# TESTFLIGHT_PUBLIC=1
#                 lets external testers have the build too. Nothing is assigned
#                 or sent to review; that is done by hand.
# TESTFLIGHT_NOTES
#                 "What to Test" text for that build
set -euo pipefail
action="${1:-archive}"
case "$action" in archive | export | upload) ;; *)
    sed -n '2,22s/^# \{0,1\}//p' "$0"
    exit 2
    ;;
esac
: "${TEAM_ID:?Set TEAM_ID to the Apple Developer team}"
if [[ -n "${ARCHIVE:-}" ]]; then
    ARCHIVE="$(cd "$ARCHIVE" && pwd -P)"
    BUILD_NUMBER="$(plutil -extract ApplicationProperties.CFBundleVersion raw "$ARCHIVE/Info.plist")"
fi
build="${BUILD_NUMBER:?Set BUILD_NUMBER above the last uploaded iOS build}"
[[ $build =~ ^[1-9][0-9]*(\.[0-9]+)?$ ]] || { echo "Invalid BUILD_NUMBER: $build" >&2; exit 2; }
cd "$(dirname "$0")/.."
out="$PWD/build/testflight/$build"
archive="${ARCHIVE:-$out/SeoulMetal.xcarchive}"
mkdir -p "$out"
# Find a missing key before the long build, not after the upload.
if [[ "$action" == upload && -n "${TESTFLIGHT_GROUP:-}" ]]; then
    : "${ASC_KEY_ID:?TESTFLIGHT_GROUP needs ASC_KEY_ID}" "${ASC_ISSUER_ID:?TESTFLIGHT_GROUP needs ASC_ISSUER_ID}"
fi
# FIXED_SIGNING=1 signs with the profiles there are and leaves the account alone.
auth=(-allowProvisioningUpdates)
[[ "${FIXED_SIGNING:-}" != 1 ]] || auth=()
if [[ "${ASC_SIGN:-}" == 1 ]]; then
    : "${ASC_KEY_ID:?ASC_SIGN needs ASC_KEY_ID}" "${ASC_ISSUER_ID:?ASC_SIGN needs ASC_ISSUER_ID}"
    auth+=(-authenticationKeyID "$ASC_KEY_ID" -authenticationKeyIssuerID "$ASC_ISSUER_ID"
        -authenticationKeyPath "${ASC_KEY_PATH:-$HOME/.appstoreconnect/private_keys/AuthKey_$ASC_KEY_ID.p8}")
fi

if [[ -z "${ARCHIVE:-}" ]]; then
    [[ ! -e "$archive" ]] || { echo "$archive already exists" >&2; exit 1; }
    xcodebuild -project SeoulMetal.xcodeproj -scheme SeoulMetal -configuration Release \
        -destination 'generic/platform=iOS' -derivedDataPath build/derived \
        -archivePath "$archive" archive -quiet \
        SEOUL_DEVELOPMENT_TEAM="$TEAM_ID" CURRENT_PROJECT_VERSION="$build" \
        ${auth[@]+"${auth[@]}"}
fi
app="$archive/Products/Applications/SeoulMetal.app"
codesign --verify --deep --strict "$app"
[[ "$(plutil -extract CFBundleVersion raw "$app/Info.plist")" == "$build" ]]
# The engine needs its scenery; a missing phase would still link.
for file in data/seoul-{buildings,dem,streets}.bin licenses/Inter.txt; do
    test -s "$app/$file" || { echo "Missing $file in the app" >&2; exit 1; }
done
# The app runs no web code.
web="$(find "$app" -name '*.js' -o -name '*.html' -o -name '*.wasm' -o -name scene)"
[[ -z "$web" ]] || { echo "Web code in the app: $web" >&2; exit 1; }
if otool -L "$app/SeoulMetal" | grep -E 'WebKit|JavaScriptCore'; then
    echo "The executable links a JavaScript engine" >&2
    exit 1
fi
# No folder names of the build machine may ship.
if LC_ALL=C grep -aq "$HOME/" "$app/SeoulMetal"; then
    echo "The executable contains local paths" >&2
    exit 1
fi
echo "Archive: $archive"

# Config/TestFlightInternal.plist uploads; the export copy only differs in
# its destination. Both keep the build internal-testing only unless
# TESTFLIGHT_PUBLIC=1 asks for one that external groups may use.
export_archive() {
    local options="$out/ExportOptions-$1.plist"
    cp Config/TestFlightInternal.plist "$options"
    plutil -replace destination -string "$1" "$options"
    if [[ "${TESTFLIGHT_PUBLIC:-}" == 1 ]]; then
        plutil -replace testFlightInternalTestingOnly -bool NO "$options"
    fi
    plutil -insert teamID -string "$TEAM_ID" "$options"
    xcodebuild -exportArchive -archivePath "$archive" -exportOptionsPlist "$options" \
        -exportPath "$out/$1" ${auth[@]+"${auth[@]}"}
}
if [[ "$action" != archive ]]; then
    export_archive export
    ls -l "$out"/export/*.ipa
fi
if [[ "$action" == upload ]]; then
    export_archive upload
    echo "Uploaded iOS build $build. It appears in TestFlight after processing."
    if [[ -n "${TESTFLIGHT_GROUP:-}" ]]; then
        node scripts/testflight-group.mjs "$(plutil -extract CFBundleIdentifier raw "$app/Info.plist")" \
            "$(plutil -extract CFBundleShortVersionString raw "$app/Info.plist")" "$build"
    else
        echo "No TESTFLIGHT_GROUP: add the build to a group by hand."
    fi
fi
