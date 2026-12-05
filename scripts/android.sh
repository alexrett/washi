#!/bin/sh
# Build Washi for Android: target/android/Washi.apk (debug, arm64).
# Needs the Android SDK with NDK 27 (ANDROID_HOME, default ~/Library/Android/sdk),
# `rustup target add aarch64-linux-android` and `cargo install cargo-ndk`.
# Usage: scripts/android.sh [--install]   (--install puts it on the running emulator/device)
set -eu
cd "$(dirname "$0")/.."
export PATH="/opt/homebrew/opt/rustup/bin:$PATH"
export ANDROID_HOME="${ANDROID_HOME:-$HOME/Library/Android/sdk}"
export ANDROID_NDK_HOME="${ANDROID_NDK_HOME:-$(ls -d "$ANDROID_HOME"/ndk/* | sort -V | tail -1)}"
export CARGO_TARGET_DIR="$PWD/target/android"
cargo +1.100.1 ndk -t arm64-v8a --platform 31 -o "$CARGO_TARGET_DIR/jniLibs-full" build -p washi-android 1>&2
# Debug info makes the library gigabytes; the APK gets it without.
mkdir -p "$CARGO_TARGET_DIR/jniLibs/arm64-v8a"
"$ANDROID_NDK_HOME"/toolchains/llvm/prebuilt/darwin-x86_64/bin/llvm-strip --strip-debug \
    -o "$CARGO_TARGET_DIR/jniLibs/arm64-v8a/libwashi.so" "$CARGO_TARGET_DIR/jniLibs-full/arm64-v8a/libwashi.so"
GRADLE="${GRADLE:-$(ls -d "$HOME"/.gradle/wrapper/dists/gradle-9.*-bin/*/gradle-9.*/bin/gradle 2>/dev/null | sort -V | tail -1)}"
[ -n "$GRADLE" ] || { echo "no Gradle 9 found: set GRADLE" >&2; exit 1; }
echo "sdk.dir=$ANDROID_HOME" > crates/android/local.properties
(cd crates/android && "$GRADLE" --console=plain -q assembleDebug 1>&2)
cp crates/android/app/build/outputs/apk/debug/app-debug.apk "$CARGO_TARGET_DIR/Washi.apk"
if [ "${1:-}" = "--install" ]; then
    "$ANDROID_HOME/platform-tools/adb" install -r "$CARGO_TARGET_DIR/Washi.apk" 1>&2
fi
echo "$CARGO_TARGET_DIR/Washi.apk"
