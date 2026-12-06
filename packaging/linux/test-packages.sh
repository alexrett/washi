#!/bin/sh
# Check the Linux packages on a clean system (CI):
#   test-packages.sh <name>
# installs <name>.deb here (Ubuntu) and checks its files and libraries, then
# installs <name>.rpm in a Fedora container and checks that every library
# the binary needs was pulled in by the package's dependencies.
set -eu
NAME=$1

echo "== deb"
sudo apt-get install -y -q "./$NAME.deb"
desktop-file-validate /usr/share/applications/dev.malikov.washi.desktop
appstreamcli validate --no-net /usr/share/metainfo/dev.malikov.washi.metainfo.xml
test -x /usr/bin/washi
test -f /usr/share/icons/hicolor/scalable/apps/dev.malikov.washi.svg
if ldd /usr/bin/washi | grep 'not found'; then exit 1; fi
sudo apt-get remove -y -q washi
test ! -e /usr/bin/washi

echo "== rpm"
docker run --rm -v "$PWD:/pkg:ro" fedora:41 sh -euc "
  dnf install -y -q /pkg/$NAME.rpm
  rpm -qi washi
  rpm -qR washi
  if ldd /usr/bin/washi | grep 'not found'; then exit 1; fi
  dnf remove -y -q washi
  test ! -e /usr/bin/washi
"
echo "packages install and uninstall cleanly"
