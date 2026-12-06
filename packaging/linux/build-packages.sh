#!/bin/sh
# Make the .deb and .rpm of a built washi: build-packages.sh <target> <name>
# writes <name>.deb and <name>.rpm. <target> is the Rust target the binary
# was built for (target/<target>/release/washi). Needs cargo-deb,
# cargo-generate-rpm and dpkg-dev; the package metadata is in
# crates/app/Cargo.toml.
#
# The package version is the one in the file names (.github/version.sh), with
# "~" for "-": 1.6.1-rc1 becomes 1.6.1~rc1, which sorts before 1.6.1.
set -eu
TARGET=$1 NAME=$2
ROOT=$(cd "$(dirname "$0")/../.." && pwd)
cd "$ROOT"
VERSION=$(.github/version.sh | tr - '~')

cargo deb -p washi --target "$TARGET" --no-build --no-strip \
  --deb-version "$VERSION" --output "$NAME.deb"
cargo generate-rpm -p crates/app --target "$TARGET" \
  -s "version = \"$VERSION\"" --output "$NAME.rpm"

dpkg-deb --info "$NAME.deb"
dpkg-deb --contents "$NAME.deb"
