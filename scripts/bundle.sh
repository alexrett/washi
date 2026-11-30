#!/bin/sh
# Build Washi as a macOS app.
#
#   scripts/bundle.sh            release: dist/app.noindex/Washi.app and dist/Washi.dmg
#   scripts/bundle.sh debug      target/debug/app.noindex/WashiDev.app (bundle id
#                                dev.malikov.washi.dev, no file associations;
#                                used by scripts/dev-bundle.sh)
#
# The apps go into *.noindex folders: Spotlight skips those, so Launchpad and
# Spotlight search show only the installed Washi, not every build.
#
# Signing: with a "Developer ID Application" certificate in the keychain
# (WASHI_SIGNING_IDENTITY picks one when there are several) the release is
# signed with the hardened runtime; otherwise ad hoc, which runs only on
# this Mac. Notarization, when WASHI_SIGNING_PACKAGE points to a folder
# with MACOS_NOTARY_KEY.txt (base64 .p8), WB_NOTARY_KEY_ID.txt and
# WB_NOTARY_ISSUER_ID.txt, or WASHI_NOTARY_PROFILE names a
# `notarytool store-credentials` keychain profile.
set -eu
cd "$(dirname "$0")/.."

PROFILE=${1:-release}
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)

if [ "$PROFILE" = debug ]; then
  cargo build -p washi 1>&2
  APP=target/debug/app.noindex/WashiDev.app
  BUNDLE_ID=dev.malikov.washi.dev
  NAME="Washi Dev"
else
  cargo build --release -p washi 1>&2
  APP="dist/app.noindex/Washi.app"
  BUNDLE_ID=dev.malikov.washi
  NAME="Washi"
fi

[ -f assets/AppIcon.icns ] || cargo run -q -p xtask -- icon 1>&2

rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "target/$PROFILE/washi" "$APP/Contents/MacOS/washi"
cp assets/AppIcon.icns "$APP/Contents/Resources/AppIcon.icns"
# One .lproj per UI language: macOS then offers them (System Settings →
# Language & Region → Applications) and localizes its own menu items.
LOCALIZATIONS=""
for code in $(cargo run -q -p xtask -- lproj "$APP/Contents/Resources"); do
  LOCALIZATIONS="$LOCALIZATIONS<string>$code</string>"
done

if [ "$PROFILE" = debug ]; then
  DOCUMENTS=""
else
  DOCUMENTS='
  <key>CFBundleDocumentTypes</key>
  <array>
    <dict>
      <key>CFBundleTypeName</key><string>Markdown Document</string>
      <key>CFBundleTypeRole</key><string>Editor</string>
      <key>LSHandlerRank</key><string>Default</string>
      <key>CFBundleTypeIconSystemGenerated</key><true/>
      <key>LSItemContentTypes</key>
      <array><string>net.daringfireball.markdown</string></array>
    </dict>
    <dict>
      <key>CFBundleTypeName</key><string>Folder</string>
      <key>CFBundleTypeRole</key><string>Viewer</string>
      <key>LSHandlerRank</key><string>Alternate</string>
      <key>LSItemContentTypes</key>
      <array><string>public.folder</string></array>
    </dict>
  </array>
  <key>UTImportedTypeDeclarations</key>
  <array>
    <dict>
      <key>UTTypeIdentifier</key><string>net.daringfireball.markdown</string>
      <key>UTTypeDescription</key><string>Markdown Document</string>
      <key>UTTypeConformsTo</key>
      <array><string>public.plain-text</string></array>
      <key>UTTypeTagSpecification</key>
      <dict>
        <key>public.filename-extension</key>
        <array>
          <string>md</string><string>markdown</string><string>mdown</string>
          <string>mkd</string><string>mkdn</string><string>mdwn</string>
        </array>
        <key>public.mime-type</key>
        <array><string>text/markdown</string></array>
      </dict>
    </dict>
  </array>'
fi

cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleIdentifier</key><string>$BUNDLE_ID</string>
  <key>CFBundleName</key><string>$NAME</string>
  <key>CFBundleDisplayName</key><string>$NAME</string>
  <key>CFBundleExecutable</key><string>washi</string>
  <key>CFBundleIconFile</key><string>AppIcon</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$VERSION</string>
  <key>CFBundleVersion</key><string>$VERSION</string>
  <key>CFBundleDevelopmentRegion</key><string>en</string>
  <key>CFBundleLocalizations</key><array>$LOCALIZATIONS</array>
  <key>LSApplicationCategoryType</key><string>public.app-category.productivity</string>
  <key>LSMinimumSystemVersion</key><string>13.0</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSSupportsAutomaticGraphicsSwitching</key><true/>$DOCUMENTS
</dict>
</plist>
PLIST
plutil -lint "$APP/Contents/Info.plist" 1>&2

if [ "$PROFILE" = debug ]; then
  codesign --force --sign - --timestamp=none "$APP" 1>&2
  echo "$APP"
  exit 0
fi

IDENTITY=${WASHI_SIGNING_IDENTITY:-$(security find-identity -v -p codesigning \
  | sed -n 's/.*"\(Developer ID Application:[^"]*\)".*/\1/p' | grep -F "(525W3628D2)" | head -n 1)}
if [ -n "$IDENTITY" ]; then
  echo "signing as: $IDENTITY" 1>&2
  codesign --force --options runtime --timestamp --sign "$IDENTITY" "$APP" 1>&2
else
  echo "no Developer ID certificate: signing ad hoc" 1>&2
  codesign --force --sign - --timestamp=none "$APP" 1>&2
fi
codesign --verify --deep --strict "$APP" 1>&2

TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT
notarize() { # file
  if [ -n "${WASHI_NOTARY_PROFILE:-}" ]; then
    xcrun notarytool submit "$1" --keychain-profile "$WASHI_NOTARY_PROFILE" --wait 1>&2
  else
    PKG=$WASHI_SIGNING_PACKAGE
    base64 --decode < "$PKG/MACOS_NOTARY_KEY.txt" > "$TMP/key.p8"
    chmod 600 "$TMP/key.p8"
    xcrun notarytool submit "$1" --key "$TMP/key.p8" \
      --key-id "$(tr -d '\r\n' < "$PKG/WB_NOTARY_KEY_ID.txt")" \
      --issuer "$(tr -d '\r\n' < "$PKG/WB_NOTARY_ISSUER_ID.txt")" --wait 1>&2
  fi
}
NOTARIZE=false
if [ -n "$IDENTITY" ] && { [ -n "${WASHI_NOTARY_PROFILE:-}" ] || [ -n "${WASHI_SIGNING_PACKAGE:-}" ]; }; then
  NOTARIZE=true
  ditto -c -k --keepParent "$APP" "$TMP/Washi.zip"
  notarize "$TMP/Washi.zip"
  xcrun stapler staple "$APP" 1>&2
fi

DMG="dist/Washi.dmg"
mkdir -p "$TMP/dmg"
cp -R "$APP" "$TMP/dmg/"
ln -s /Applications "$TMP/dmg/Applications"
rm -f "$DMG"
hdiutil create -quiet -volname "Washi" -srcfolder "$TMP/dmg" -fs HFS+ -format UDZO -ov "$DMG"
if [ -n "$IDENTITY" ]; then
  codesign --force --timestamp --sign "$IDENTITY" "$DMG" 1>&2
fi
if [ "$NOTARIZE" = true ]; then
  notarize "$DMG"
  xcrun stapler staple "$DMG" 1>&2
  spctl -a -vv -t execute "$APP" 1>&2
fi
echo "$APP"
echo "$DMG"
