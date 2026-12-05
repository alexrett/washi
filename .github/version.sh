#!/bin/sh
# The version in package names: the tag without its v for a tag build,
# otherwise the workspace version and the commit.
case ${GITHUB_REF:-} in
  refs/tags/v*) echo "${GITHUB_REF#refs/tags/v}" ;;
  *) echo "$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)-$(git rev-parse --short HEAD)" ;;
esac
