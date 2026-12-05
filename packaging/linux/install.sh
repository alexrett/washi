#!/bin/sh
# Install Washi for this user (no root): ~/.local/bin/washi, the menu entry
# and the icon. Run again to update. ./install.sh --uninstall removes them.
# ./install.sh --gl makes the menu entry draw through OpenGL instead of
# Vulkan (for virtual machines, where the window may otherwise stay black).
set -eu
cd "$(dirname "$0")"
BIN="${XDG_BIN_HOME:-$HOME/.local/bin}"
DATA="${XDG_DATA_HOME:-$HOME/.local/share}"
APPS="$DATA/applications"
ICONS="$DATA/icons/hicolor/scalable/apps"

if [ "${1:-}" = "--uninstall" ]; then
  rm -f "$BIN/washi" "$APPS/dev.malikov.washi.desktop" "$ICONS/dev.malikov.washi.svg"
  command -v update-desktop-database >/dev/null && update-desktop-database "$APPS" || true
  echo "Washi removed. Your settings stay in $DATA/dev.malikov.washi."
  exit 0
fi

mkdir -p "$BIN" "$APPS" "$ICONS"
install -m 755 washi "$BIN/washi"
EXEC="$BIN/washi"
[ "${1:-}" = "--gl" ] && EXEC="env WGPU_BACKEND=gl $BIN/washi"
sed "s|^Exec=washi|Exec=$EXEC|" dev.malikov.washi.desktop > "$APPS/dev.malikov.washi.desktop"
install -m 644 dev.malikov.washi.svg "$ICONS/dev.malikov.washi.svg"
command -v update-desktop-database >/dev/null && update-desktop-database "$APPS" || true
command -v gtk-update-icon-cache >/dev/null && gtk-update-icon-cache -q -t "$DATA/icons/hicolor" || true
echo "Washi installed: $BIN/washi"
echo "To open .md files with Washi by default:"
echo "  xdg-mime default dev.malikov.washi.desktop text/markdown"
