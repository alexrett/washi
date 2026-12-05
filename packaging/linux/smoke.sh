#!/bin/sh
# Start a built washi under a virtual X server and check it stays up:
# smoke.sh <washi> <file.md> <screenshot.png>
# Run inside xvfb-run and dbus-run-session. Software Vulkan leaves the
# window black under Xvfb, so this draws through OpenGL.
set -u
BIN=$1 FILE=$2 SHOT=$3
export WGPU_BACKEND=gl RUST_BACKTRACE=1
export HOME=$(mktemp -d) XDG_RUNTIME_DIR=$(mktemp -d)
chmod 700 "$XDG_RUNTIME_DIR"
"$BIN" "$FILE" &
pid=$!
sleep 20
import -window root "$SHOT" || true
if ! kill -0 $pid 2>/dev/null; then
  wait $pid
  echo "washi exited during startup (status $?)"
  exit 1
fi
echo "washi is running after 20 s"
# Open the ☰ menu (8 px in, in the middle of the 40 px title bar) and
# File inside it, for a second screenshot.
if command -v xdotool >/dev/null; then
  win=$(xdotool search --sync --class dev.malikov.washi | head -1)
  xdotool mousemove --window "$win" 24 20 click 1
  sleep 2
  xdotool mousemove --window "$win" 60 60
  sleep 2
  import -window root "${SHOT%.png}-menu.png" || true
  xdotool key Escape
  sleep 1
fi
# A second launch hands its file to the running one and exits.
if timeout 15 "$BIN" "$FILE"; then
  echo "second launch handed its file over"
else
  echo "second launch failed (status $?)"
  kill $pid
  exit 1
fi
kill $pid
