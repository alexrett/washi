#!/bin/sh
# Build Washi for Android (arm64).
#
#   scripts/android.sh [--install]   debug APK: target/android/Washi.apk
#                                    (--install puts it on the running emulator/device;
#                                    it is "Washi Dev", dev.malikov.washi.dev)
#   scripts/android.sh --release     signed release bundle for Google Play,
#                                    target/android/Washi.aab, and the same
#                                    build as an APK, target/android/Washi-release.apk
#
# Needs the Android SDK with NDK 27 (ANDROID_HOME, default ~/Library/Android/sdk),
# JDK 17+, `rustup target add aarch64-linux-android` and `cargo install cargo-ndk`.
# Gradle comes from crates/android/gradlew (or GRADLE).
#
# The release bundle is signed with the upload key. Set ANDROID_UPLOAD_KEYSTORE
# and ANDROID_UPLOAD_KEYSTORE_PASSWORD (and, if they differ from the defaults,
# ANDROID_UPLOAD_KEY_ALIAS and ANDROID_UPLOAD_KEY_PASSWORD), as CI does. On a
# Mac they default to ~/.washi-signing/android/upload.jks and the Keychain item
# "washi-android-upload". The version comes from Cargo.toml (see
# crates/android/app/build.gradle.kts).
set -eu
cd "$(dirname "$0")/.."
MODE=debug
INSTALL=
for arg in "$@"; do
    case "$arg" in
        --release) MODE=release ;;
        --install) INSTALL=1 ;;
        *) echo "usage: $0 [--install | --release]" >&2; exit 2 ;;
    esac
done

[ -d /opt/homebrew/opt/rustup/bin ] && export PATH="/opt/homebrew/opt/rustup/bin:$PATH"
[ -z "${JAVA_HOME:-}" ] && [ -d /opt/homebrew/opt/openjdk@17 ] && export JAVA_HOME=/opt/homebrew/opt/openjdk@17
export ANDROID_HOME="${ANDROID_HOME:-$HOME/Library/Android/sdk}"
export ANDROID_NDK_HOME="${ANDROID_NDK_HOME:-$(ls -d "$ANDROID_HOME"/ndk/27.* | sort -V | tail -1)}"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target/android}"
OUT="$PWD/target/android"
JNI="$OUT/jniLibs/arm64-v8a"
case "$(uname -s)" in
    Darwin) HOST=darwin-x86_64 ;;
    *) HOST=linux-x86_64 ;;
esac
STRIP="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/$HOST/bin/llvm-strip"
TOOLCHAIN="${RUST_TOOLCHAIN:-+1.100.1}"

if [ "$MODE" = release ]; then
    if [ -z "${ANDROID_UPLOAD_KEYSTORE:-}" ]; then
        export ANDROID_UPLOAD_KEYSTORE="$HOME/.washi-signing/android/upload.jks"
    fi
    [ -f "$ANDROID_UPLOAD_KEYSTORE" ] || { echo "no upload keystore at $ANDROID_UPLOAD_KEYSTORE" >&2; exit 1; }
    if [ -z "${ANDROID_UPLOAD_KEYSTORE_PASSWORD:-}" ] && command -v security >/dev/null; then
        ANDROID_UPLOAD_KEYSTORE_PASSWORD=$(security find-generic-password -s washi-android-upload -a upload -w) \
            || { echo "no Keychain item washi-android-upload" >&2; exit 1; }
        export ANDROID_UPLOAD_KEYSTORE_PASSWORD
    fi
    [ -n "${ANDROID_UPLOAD_KEYSTORE_PASSWORD:-}" ] || { echo "set ANDROID_UPLOAD_KEYSTORE_PASSWORD" >&2; exit 1; }
    # Keep the symbol table: Gradle moves it into the bundle's native debug
    # symbols for Play's crash reports and strips the library it ships.
    CARGO_PROFILE_RELEASE_STRIP=debuginfo \
        cargo $TOOLCHAIN ndk -t arm64-v8a --platform 31 -o "$OUT/jniLibs-release" build --release -p washi-android 1>&2
    mkdir -p "$JNI"
    cp "$OUT/jniLibs-release/arm64-v8a/libwashi.so" "$JNI/libwashi.so"
    TASK="bundleRelease assembleRelease"
else
    cargo $TOOLCHAIN ndk -t arm64-v8a --platform 31 -o "$OUT/jniLibs-full" build -p washi-android 1>&2
    # Debug info makes the library gigabytes; the APK gets it without.
    mkdir -p "$JNI"
    "$STRIP" --strip-debug -o "$JNI/libwashi.so" "$OUT/jniLibs-full/arm64-v8a/libwashi.so"
    TASK=assembleDebug
fi

GRADLE="${GRADLE:-$PWD/crates/android/gradlew}"
echo "sdk.dir=$ANDROID_HOME" > crates/android/local.properties
(cd crates/android && "$GRADLE" --console=plain -q $TASK 1>&2)

if [ "$MODE" = release ]; then
    cp crates/android/app/build/outputs/bundle/release/app-release.aab "$OUT/Washi.aab"
    cp crates/android/app/build/outputs/apk/release/app-release.apk "$OUT/Washi-release.apk"
    echo "$OUT/Washi.aab"
    exit 0
fi
cp crates/android/app/build/outputs/apk/debug/app-debug.apk "$OUT/Washi.apk"
if [ -n "$INSTALL" ]; then
    "$ANDROID_HOME/platform-tools/adb" install -r "$OUT/Washi.apk" 1>&2
fi
echo "$OUT/Washi.apk"
