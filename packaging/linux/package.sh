#!/bin/sh
# Pack a built washi binary for Linux: package.sh <washi> <name>
# makes <name>.tar.gz holding <name>/ with the binary, install.sh, the
# menu entry, the icon and a README.
set -eu
BIN=$1 NAME=$2
HERE=$(cd "$(dirname "$0")" && pwd)
ROOT=$(cd "$HERE/../.." && pwd)
STAGE=$(mktemp -d)
mkdir "$STAGE/$NAME"
install -m 755 "$BIN" "$STAGE/$NAME/washi"
install -m 755 "$HERE/install.sh" "$STAGE/$NAME/"
install -m 644 "$HERE/dev.malikov.washi.desktop" "$HERE/README.txt" "$ROOT/LICENSE" "$STAGE/$NAME/"
install -m 644 "$ROOT/assets/icon.svg" "$STAGE/$NAME/dev.malikov.washi.svg"
tar -C "$STAGE" --owner=0 --group=0 -czf "$NAME.tar.gz" "$NAME"
rm -rf "$STAGE"
echo "$NAME.tar.gz"
