#!/bin/sh
# Hand the Android upload key to GitHub Actions as the repository's secrets:
#
#   scripts/github-android-secrets.sh
#
#   ANDROID_UPLOAD_KEYSTORE_B64       ~/.washi-signing/android/upload.jks, base64
#   ANDROID_UPLOAD_KEYSTORE_PASSWORD  from the Keychain item "washi-android-upload"
#
# The key's alias is "upload" and its password is the keystore's, the defaults
# of crates/android/app/build.gradle.kts. In a workflow, decode the keystore to
# a file and point ANDROID_UPLOAD_KEYSTORE at it before scripts/android.sh
# --release. Nothing is printed: the values go straight to `gh secret set`.
set -eu
REPO=alexrett/washi
KEYSTORE="${ANDROID_UPLOAD_KEYSTORE:-$HOME/.washi-signing/android/upload.jks}"
[ -f "$KEYSTORE" ] || { echo "no keystore at $KEYSTORE" >&2; exit 1; }
security find-generic-password -s washi-android-upload -a upload -w >/dev/null \
    || { echo "no Keychain item washi-android-upload" >&2; exit 1; }

base64 < "$KEYSTORE" | tr -d '\n' | gh secret set ANDROID_UPLOAD_KEYSTORE_B64 -R "$REPO"
security find-generic-password -s washi-android-upload -a upload -w | tr -d '\n' \
    | gh secret set ANDROID_UPLOAD_KEYSTORE_PASSWORD -R "$REPO"
gh secret list -R "$REPO"
