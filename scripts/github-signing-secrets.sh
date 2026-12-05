#!/bin/sh
# Hand the macOS signing and notarization keys to GitHub Actions as the
# repository's secrets (see .github/workflows/desktop.yml, job macos):
#
#   scripts/github-signing-secrets.sh <folder>
#
# The folder holds, one value per file: MACOS_CERT_P12.txt (the Developer
# ID .p12, base64), MACOS_CERT_PASSWORD.txt, MACOS_NOTARY_KEY.txt (the
# App Store Connect API .p8, base64), WB_NOTARY_KEY_ID.txt and
# WB_NOTARY_ISSUER_ID.txt. Nothing is printed: the values go straight
# from the files to `gh secret set`.
set -eu
REPO=alexrett/washi
TEAM=525W3628D2
PKG=${1:?usage: $0 <signing folder>}
for f in MACOS_CERT_P12 MACOS_CERT_PASSWORD MACOS_NOTARY_KEY WB_NOTARY_KEY_ID WB_NOTARY_ISSUER_ID; do
  [ -f "$PKG/$f.txt" ] || { echo "missing $PKG/$f.txt" >&2; exit 1; }
done

# Only the 525W3628D2 identity may sign Washi.
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT
base64 --decode < "$PKG/MACOS_CERT_P12.txt" > "$TMP/cert.p12"
P12_PASSWORD=$(tr -d '\r\n' < "$PKG/MACOS_CERT_PASSWORD.txt")
export P12_PASSWORD
SUBJECTS=$(/usr/bin/openssl pkcs12 -in "$TMP/cert.p12" -nokeys -passin env:P12_PASSWORD 2>/dev/null | grep -i '^subject' || true)
[ -n "$SUBJECTS" ] || { echo "cannot read the .p12 (wrong password?)" >&2; exit 1; }
echo "$SUBJECTS" | grep -q "$TEAM" || { echo "the .p12 holds no $TEAM certificate" >&2; exit 1; }
if echo "$SUBJECTS" | grep -v "$TEAM" | grep -q 'Developer ID'; then
  echo "the .p12 holds another team's Developer ID too: export only the $TEAM one" >&2
  exit 1
fi

for f in MACOS_CERT_P12 MACOS_CERT_PASSWORD MACOS_NOTARY_KEY WB_NOTARY_KEY_ID WB_NOTARY_ISSUER_ID; do
  tr -d '\r\n' < "$PKG/$f.txt" | gh secret set "$f" -R "$REPO"
done
gh secret list -R "$REPO"
