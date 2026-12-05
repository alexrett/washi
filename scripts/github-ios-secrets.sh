#!/bin/sh
# Hand the iPhone/iPad signing files to GitHub Actions as the repository's
# secrets (see .github/workflows/build.yml, job ios):
#
#   scripts/github-ios-secrets.sh [folder]     (default ~/.washi-signing)
#
# The folder holds the Apple Distribution key and certificate
# (distribution.key, distribution.cer) and the App Store profile
# (Washi_AppStore.mobileprovision); see docs/ios-release.md. The key and
# certificate are packed into a .p12 under a fresh random password. Sets
# IOS_DIST_P12, IOS_DIST_P12_PASSWORD and IOS_PROFILE (all base64 or plain
# text). Nothing is printed: the values go straight to `gh secret set`.
# The App Store Connect API key is the one the macOS job already uses
# (MACOS_NOTARY_KEY, WB_NOTARY_KEY_ID, WB_NOTARY_ISSUER_ID).
set -eu
REPO=alexrett/washi
TEAM=525W3628D2
DIR=${1:-$HOME/.washi-signing}
OPENSSL=/usr/bin/openssl
for f in distribution.key distribution.cer Washi_AppStore.mobileprovision; do
  [ -f "$DIR/$f" ] || { echo "missing $DIR/$f" >&2; exit 1; }
done

TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT
chmod 700 "$TMP"

# Only the 525W3628D2 identity may sign Washi, and the key must be the
# certificate's.
SUBJECT=$($OPENSSL x509 -inform DER -in "$DIR/distribution.cer" -noout -subject)
case $SUBJECT in *"Apple Distribution"*"($TEAM)"*) ;; *) echo "distribution.cer is not an Apple Distribution certificate of $TEAM" >&2; exit 1 ;; esac
[ "$($OPENSSL x509 -inform DER -in "$DIR/distribution.cer" -noout -pubkey | shasum)" = \
  "$($OPENSSL pkey -in "$DIR/distribution.key" -pubout | shasum)" ] || { echo "distribution.key does not belong to distribution.cer" >&2; exit 1; }

security cms -D -i "$DIR/Washi_AppStore.mobileprovision" > "$TMP/profile.plist"
[ "$(/usr/libexec/PlistBuddy -c 'Print :TeamIdentifier:0' "$TMP/profile.plist")" = "$TEAM" ] || { echo "the profile is not $TEAM's" >&2; exit 1; }

# 3DES and SHA-1: what `security import` on the runner reads.
P12_PASSWORD=$(uuidgen)
export P12_PASSWORD
$OPENSSL x509 -inform DER -in "$DIR/distribution.cer" -out "$TMP/cert.pem"
$OPENSSL pkcs12 -export -inkey "$DIR/distribution.key" -in "$TMP/cert.pem" \
  -name "Apple Distribution: Alex Malikov ($TEAM)" \
  -certpbe PBE-SHA1-3DES -keypbe PBE-SHA1-3DES -macalg sha1 \
  -passout env:P12_PASSWORD -out "$TMP/dist.p12"

base64 < "$TMP/dist.p12" | tr -d '\n' | gh secret set IOS_DIST_P12 -R "$REPO"
printf %s "$P12_PASSWORD" | gh secret set IOS_DIST_P12_PASSWORD -R "$REPO"
base64 < "$DIR/Washi_AppStore.mobileprovision" | tr -d '\n' | gh secret set IOS_PROFILE -R "$REPO"
gh secret list -R "$REPO"
