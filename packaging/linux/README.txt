Washi for Linux
===============

Install for your user (no root needed):

    ./install.sh

This puts washi in ~/.local/bin, adds Washi to the applications menu and
prints the command that makes it the app for .md files. Or just run
./washi from here. Remove with ./install.sh --uninstall.

Needs glibc 2.35 or newer (Ubuntu 22.04, Debian 12, Fedora 36 and later),
a Vulkan or OpenGL driver, and the usual desktop libraries (libxkbcommon,
fontconfig, Wayland or X11). File dialogs go through xdg-desktop-portal.

In a virtual machine the window may stay black: Vulkan there is often
software-only. Start it with  WGPU_BACKEND=gl washi  (or install with
./install.sh --gl so the menu entry does that).

To report a crash:  RUST_BACKTRACE=1 washi 2> washi-log.txt

Settings and unsaved texts: ~/.local/share/dev.malikov.washi
