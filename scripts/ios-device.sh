#!/bin/sh
# Build Washi for iPhones and package it for App Store Connect / TestFlight:
# target/ios/Washi.ipa, signed for distribution.
#
# Needs, in the environment (nothing of this is kept in the repository):
#   WASHI_IOS_IDENTITY  the signing identity, e.g. "Apple Distribution: Name (TEAMID)"
#   WASHI_IOS_PROFILE   an App Store provisioning profile (.mobileprovision) for
#                       dev.malikov.washi.mobile with iCloud (iCloud.dev.malikov.washi)
#   WASHI_BUILD         optional build number; defaults to the time, so each
#                       upload is newer than the last
#   WASHI_IOS_KEYCHAIN  optional keychain holding the identity, unlocked with
#                       the password in WASHI_IOS_KEYCHAIN_PASSWORD_FILE, so
#                       codesign signs without asking for the login password
# With --validate or --upload, also an App Store Connect API key:
#   ASC_KEY_ID, ASC_ISSUER_ID
#   ASC_KEY_PATH        optional path to AuthKey_<id>.p8; without it altool
#                       looks in ~/.appstoreconnect/private_keys/ and the like
#
# Usage: scripts/ios-device.sh [--validate | --upload]
set -eu
cd "$(dirname "$0")/.."
export PATH="/opt/homebrew/opt/rustup/bin:$PATH"
export CARGO_TARGET_DIR="$PWD/target/ios"
export IPHONEOS_DEPLOYMENT_TARGET=17.0
: "${WASHI_IOS_IDENTITY:?set WASHI_IOS_IDENTITY to the Apple Distribution identity}"
: "${WASHI_IOS_PROFILE:?set WASHI_IOS_PROFILE to the App Store provisioning profile}"
BUNDLE_ID=dev.malikov.washi.mobile
BUILD=${WASHI_BUILD:-$(date -u +%Y%m%d%H%M)}

# What the profile allows, to sign with the same entitlements.
WORK=$(mktemp -d -t washi-ios)
trap 'rm -rf "$WORK"' EXIT
security cms -D -i "$WASHI_IOS_PROFILE" > "$WORK/profile.plist"
profile() { /usr/libexec/PlistBuddy -c "Print :$1" "$WORK/profile.plist"; }
TEAM=$(profile TeamIdentifier:0)
APP_ID=$(profile Entitlements:application-identifier)
if [ "$APP_ID" != "$TEAM.$BUNDLE_ID" ]; then
    echo "the profile is for $APP_ID, not $TEAM.$BUNDLE_ID" >&2
    exit 1
fi
if ! profile Entitlements:com.apple.developer.ubiquity-container-identifiers >/dev/null 2>&1; then
    echo "the profile has no iCloud: turn on iCloud (iCloud Documents) for the App ID and make the profile again" >&2
    exit 1
fi

cargo +1.100.1 build -p washi-mobile --target aarch64-apple-ios --release 1>&2
APP="$WORK/Payload/Washi.app"
mkdir -p "$WORK/Payload"
scripts/ios-bundle.sh iphoneos "$CARGO_TARGET_DIR/aarch64-apple-ios/release/washi-mobile" "$APP" "$BUILD" >/dev/null
cp "$WASHI_IOS_PROFILE" "$APP/embedded.mobileprovision"

ENTITLEMENTS="$WORK/Washi.entitlements"
cp crates/mobile/ios/Washi.entitlements "$ENTITLEMENTS"
/usr/libexec/PlistBuddy -c "Add :application-identifier string $APP_ID" "$ENTITLEMENTS" >/dev/null
/usr/libexec/PlistBuddy -c "Add :com.apple.developer.team-identifier string $TEAM" "$ENTITLEMENTS" >/dev/null
/usr/libexec/PlistBuddy -c "Add :get-task-allow bool false" "$ENTITLEMENTS" >/dev/null
SIGN_KEYCHAIN=""
if [ -n "${WASHI_IOS_KEYCHAIN:-}" ]; then
    if [ -n "${WASHI_IOS_KEYCHAIN_PASSWORD_FILE:-}" ]; then
        security unlock-keychain -p "$(cat "$WASHI_IOS_KEYCHAIN_PASSWORD_FILE")" "$WASHI_IOS_KEYCHAIN"
    fi
    SIGN_KEYCHAIN="--keychain $WASHI_IOS_KEYCHAIN"
fi
# shellcheck disable=SC2086
codesign --force --sign "$WASHI_IOS_IDENTITY" $SIGN_KEYCHAIN --entitlements "$ENTITLEMENTS" --generate-entitlement-der "$APP" 1>&2
codesign --verify --strict "$APP" 1>&2

IPA="$CARGO_TARGET_DIR/Washi.ipa"
rm -f "$IPA"
(cd "$WORK" && zip -qry "$IPA" Payload)
echo "built $IPA (version $(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "$APP/Info.plist"), build $BUILD)" >&2

case "${1:-}" in
    --validate | --upload)
        : "${ASC_KEY_ID:?set ASC_KEY_ID to the App Store Connect API key id}"
        : "${ASC_ISSUER_ID:?set ASC_ISSUER_ID to the API key issuer id}"
        ACTION=${1#--}
        if [ -n "${ASC_KEY_PATH:-}" ]; then
            xcrun altool "--$ACTION-app" --type ios --file "$IPA" --apiKey "$ASC_KEY_ID" --apiIssuer "$ASC_ISSUER_ID" --p8-file-path "$ASC_KEY_PATH" 1>&2
        else
            xcrun altool "--$ACTION-app" --type ios --file "$IPA" --apiKey "$ASC_KEY_ID" --apiIssuer "$ASC_ISSUER_ID" 1>&2
        fi
        ;;
esac
echo "$IPA"
