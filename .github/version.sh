#!/bin/sh
# The version in package names: the release's tag without its v (WASHI_TAG,
# set from the Version job, or the pushed tag), otherwise the workspace
# version and the commit.
TAG=${WASHI_TAG:-}
case ${GITHUB_REF:-} in
  refs/tags/v*) TAG=${TAG:-${GITHUB_REF#refs/tags/}} ;;
esac
if [ -n "$TAG" ]; then
  echo "${TAG#v}"
else
  echo "$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)-$(git rev-parse --short HEAD)"
fi
