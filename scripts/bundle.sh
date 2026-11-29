#!/bin/sh
# Build Note Writer as a macOS app.
#
#   scripts/bundle.sh            release: dist/Note Writer.app and dist/NoteWriter-<version>.dmg
#   scripts/bundle.sh debug      target/debug/NoteWriter.app (bundle id app.notewriter.dev,
#                                no file associations; used by scripts/dev-bundle.sh)
#
# The release app owns .md files (Finder's "Open With", double click once it
# is the default) and is signed ad hoc, which is enough to run on this Mac.
set -eu
cd "$(dirname "$0")/.."

PROFILE=${1:-release}
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)

if [ "$PROFILE" = debug ]; then
  cargo build -p note-writer 1>&2
  APP=target/debug/NoteWriter.app
  BUNDLE_ID=app.notewriter.dev
  NAME="Note Writer Dev"
else
  cargo build --release -p note-writer 1>&2
  APP="dist/Note Writer.app"
  BUNDLE_ID=app.notewriter
  NAME="Note Writer"
fi

[ -f assets/AppIcon.icns ] || cargo run -q -p xtask -- icon 1>&2

rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "target/$PROFILE/note-writer" "$APP/Contents/MacOS/note-writer"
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
  <key>CFBundleExecutable</key><string>note-writer</string>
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

codesign --force --sign - --timestamp=none "$APP" 1>&2

if [ "$PROFILE" != debug ]; then
  DMG="dist/NoteWriter-$VERSION.dmg"
  STAGE=$(mktemp -d)
  cp -R "$APP" "$STAGE/"
  ln -s /Applications "$STAGE/Applications"
  rm -f "$DMG"
  hdiutil create -quiet -volname "Note Writer" -srcfolder "$STAGE" -fs HFS+ -format UDZO -ov "$DMG"
  rm -rf "$STAGE"
  echo "$APP"
  echo "$DMG"
else
  echo "$APP"
fi
