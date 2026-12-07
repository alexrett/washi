#!/bin/sh
# Lay out Washi.app around a built binary, unsigned: Info.plist with the
# version, the compiled asset catalog (icon, launch color), the privacy
# manifest, and the SDK keys App Store Connect checks.
# Usage: scripts/ios-bundle.sh <iphoneos|iphonesimulator> <binary> <app dir> [build number]
set -eu
cd "$(dirname "$0")/.."
PLATFORM=$1
BINARY=$2
APP=$3
BUILD=${4:-1}
IOS=crates/mobile/ios
VERSION=$(sed -n '/^\[workspace.package\]/,/^\[/s/^version = "\(.*\)"/\1/p' Cargo.toml)
plist() { /usr/libexec/PlistBuddy -c "$1" "$APP/Info.plist" >/dev/null; }

rm -rf "$APP"
mkdir -p "$APP"
cp "$BINARY" "$APP/washi-mobile"
cp "$IOS/Info.plist" "$APP/Info.plist"
cp "$IOS/PrivacyInfo.xcprivacy" "$APP/PrivacyInfo.xcprivacy"
# Chinese for the PDF export: iOS's own Chinese font can't be read by it.
cp -R "$IOS/Fonts" "$APP/Fonts"
plist "Set :CFBundleShortVersionString $VERSION"
plist "Set :CFBundleVersion $BUILD"

# The UI languages, so the App Store lists them and iOS offers them under
# Settings → Washi → Language: one .lproj each, and CFBundleLocalizations.
plist "Add :CFBundleLocalizations array"
for locale in crates/l10n/locales/*.json; do
    code=$(basename "$locale" .json)
    mkdir -p "$APP/$code.lproj"
    : >"$APP/$code.lproj/InfoPlist.strings"
    plist "Add :CFBundleLocalizations: string $code"
done

# The icon and the launch screen's color.
ASSETS_WORK=$(mktemp -d -t washi-assets)
PARTIAL="$ASSETS_WORK/partial.plist"
xcrun actool "$IOS/Assets.xcassets" --compile "$APP" --platform "$PLATFORM" \
    --minimum-deployment-target "$(/usr/libexec/PlistBuddy -c 'Print :MinimumOSVersion' "$IOS/Info.plist")" \
    --target-device iphone --target-device ipad --app-icon AppIcon --output-partial-info-plist "$PARTIAL" \
    --output-format human-readable-text --errors --warnings >"$ASSETS_WORK/actool.log" || { cat "$ASSETS_WORK/actool.log" >&2; exit 1; }
/usr/libexec/PlistBuddy -c "Merge $PARTIAL" "$APP/Info.plist" >/dev/null
rm -rf "$ASSETS_WORK"

# What Xcode records about the build; App Store Connect refuses an app
# without them.
SDK_VERSION=$(xcrun --sdk "$PLATFORM" --show-sdk-version)
SDK_BUILD=$(xcrun --sdk "$PLATFORM" --show-sdk-build-version)
XCODE_VERSION=$(xcodebuild -version | sed -n 's/^Xcode \([0-9]*\)\.\([0-9]*\).*/\1\2/p')
XCODE_BUILD=$(xcodebuild -version | sed -n 's/^Build version //p')
plist "Add :CFBundleSupportedPlatforms array"
case $PLATFORM in
    iphoneos) plist "Add :CFBundleSupportedPlatforms:0 string iPhoneOS" ;;
    *) plist "Add :CFBundleSupportedPlatforms:0 string iPhoneSimulator" ;;
esac
plist "Add :DTPlatformName string $PLATFORM"
plist "Add :DTPlatformVersion string $SDK_VERSION"
plist "Add :DTPlatformBuild string $SDK_BUILD"
plist "Add :DTSDKName string $PLATFORM$SDK_VERSION"
plist "Add :DTSDKBuild string $SDK_BUILD"
plist "Add :DTXcode string $(printf '%04d' "${XCODE_VERSION}0" | cut -c1-4)"
plist "Add :DTXcodeBuild string $XCODE_BUILD"
plist "Add :DTCompiler string com.apple.compilers.llvm.clang.1_0"
plist "Add :BuildMachineOSBuild string $(sw_vers -buildVersion)"
plutil -convert binary1 "$APP/Info.plist"
echo "$APP"
