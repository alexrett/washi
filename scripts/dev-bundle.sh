#!/bin/sh
# Build the debug app (scripts/bundle.sh debug) and run it, so macOS treats
# it as a real app (bundle id, Dock icon, accessibility).
# Usage: scripts/dev-bundle.sh [file.md]
set -eu
cd "$(dirname "$0")/.."
APP=$(scripts/bundle.sh debug)
exec "$APP/Contents/MacOS/note-writer" "$@"
