#!/bin/sh
# Wrap the debug binary in a minimal .app so macOS treats it as a real app
# (bundle id, Dock icon, accessibility). Usage: scripts/dev-bundle.sh [file.md]
set -eu
cd "$(dirname "$0")/.."
cargo build -p note-writer 1>&2
APP=target/debug/NoteWriter.app
mkdir -p "$APP/Contents/MacOS"
cp target/debug/note-writer "$APP/Contents/MacOS/note-writer"
cat > "$APP/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleIdentifier</key><string>app.notewriter.dev</string>
  <key>CFBundleName</key><string>Note Writer</string>
  <key>CFBundleDisplayName</key><string>Note Writer</string>
  <key>CFBundleExecutable</key><string>note-writer</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>0.1.0</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>LSMinimumSystemVersion</key><string>13.0</string>
</dict>
</plist>
PLIST
exec "$APP/Contents/MacOS/note-writer" "$@"
