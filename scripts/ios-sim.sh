#!/bin/sh
# Build Washi for the iPhone simulator: target/ios/Washi.app.
# Needs rustup's iOS targets (`rustup target add aarch64-apple-ios-sim`);
# a separate target dir keeps the desktop build's cache intact.
# Usage: scripts/ios-sim.sh [--release]
set -eu
cd "$(dirname "$0")/.."
export PATH="/opt/homebrew/opt/rustup/bin:$PATH"
export CARGO_TARGET_DIR="$PWD/target/ios"
export IPHONEOS_DEPLOYMENT_TARGET=17.0
PROFILE=debug
[ "${1:-}" = "--release" ] && PROFILE=release
cargo +1.100.1 build -p washi-mobile --target aarch64-apple-ios-sim ${1:-} 1>&2
APP="$CARGO_TARGET_DIR/Washi.app"
scripts/ios-bundle.sh iphonesimulator "$CARGO_TARGET_DIR/aarch64-apple-ios-sim/$PROFILE/washi-mobile" "$APP" >/dev/null
codesign --force --sign - "$APP" 1>&2
echo "$APP"
