#!/bin/sh
# Build Washi for Android (arm64).
#   scripts/android.sh             target/android/Washi.apk, debug
#   scripts/android.sh --install   the same, then put it on the running emulator/device
#   scripts/android.sh --release   target/android/Washi.aab (for Play) and
#                                  target/android/Washi.apk, release builds
# Needs the Android SDK with an NDK (ANDROID_HOME, default ~/Library/Android/sdk),
# `rustup target add aarch64-linux-android`, `cargo install cargo-ndk` and Gradle 9
# (GRADLE, default the newest one in ~/.gradle/wrapper/dists).
#
# A release build is signed with the upload key when WASHI_ANDROID_KEYSTORE
# names the keystore (with WASHI_ANDROID_KEYSTORE_PASSWORD,
# WASHI_ANDROID_KEY_ALIAS, WASHI_ANDROID_KEY_PASSWORD), otherwise with the
# debug key. WASHI_VERSION_CODE sets versionCode (default 1); versionName is
# the workspace version in Cargo.toml. See app/build.gradle.kts.
set -eu
cd "$(dirname "$0")/.."
export PATH="/opt/homebrew/opt/rustup/bin:$PATH"
export ANDROID_HOME="${ANDROID_HOME:-$HOME/Library/Android/sdk}"
export ANDROID_NDK_HOME="${ANDROID_NDK_HOME:-$(ls -d "$ANDROID_HOME"/ndk/* | sort -V | tail -1)}"
export CARGO_TARGET_DIR="$PWD/target/android"
MODE=${1:-}
case $(uname -s) in
    Darwin) HOST=darwin-x86_64 ;;
    Linux) HOST=linux-x86_64 ;;
    *) echo "unsupported host $(uname -s)" >&2; exit 1 ;;
esac

if [ "$MODE" = "--release" ]; then
    cargo +1.100.1 ndk -t arm64-v8a --platform 31 -o "$CARGO_TARGET_DIR/jniLibs-full" build --release --locked -p washi-android 1>&2
else
    cargo +1.100.1 ndk -t arm64-v8a --platform 31 -o "$CARGO_TARGET_DIR/jniLibs-full" build -p washi-android 1>&2
fi
# Debug info makes the library gigabytes; the APK gets it without.
mkdir -p "$CARGO_TARGET_DIR/jniLibs/arm64-v8a"
"$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/$HOST/bin/llvm-strip" --strip-debug \
    -o "$CARGO_TARGET_DIR/jniLibs/arm64-v8a/libwashi.so" "$CARGO_TARGET_DIR/jniLibs-full/arm64-v8a/libwashi.so"
GRADLE="${GRADLE:-$(ls -d "$HOME"/.gradle/wrapper/dists/gradle-9.*-bin/*/gradle-9.*/bin/gradle 2>/dev/null | sort -V | tail -1)}"
[ -n "$GRADLE" ] || { echo "no Gradle 9 found: set GRADLE" >&2; exit 1; }
echo "sdk.dir=$ANDROID_HOME" > crates/android/local.properties
OUT=crates/android/app/build/outputs

if [ "$MODE" = "--release" ]; then
    (cd crates/android && "$GRADLE" --console=plain -q bundleRelease assembleRelease 1>&2)
    cp "$OUT/bundle/release/app-release.aab" "$CARGO_TARGET_DIR/Washi.aab"
    cp "$OUT/apk/release/app-release.apk" "$CARGO_TARGET_DIR/Washi.apk"
    echo "$CARGO_TARGET_DIR/Washi.aab"
    exit 0
fi

(cd crates/android && "$GRADLE" --console=plain -q assembleDebug 1>&2)
cp "$OUT/apk/debug/app-debug.apk" "$CARGO_TARGET_DIR/Washi.apk"
if [ "$MODE" = "--install" ]; then
    "$ANDROID_HOME/platform-tools/adb" install -r "$CARGO_TARGET_DIR/Washi.apk" 1>&2
fi
echo "$CARGO_TARGET_DIR/Washi.apk"
