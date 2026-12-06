#!/usr/bin/env python3
"""Screenshots of the Windows app for the Microsoft Store, one language at a time.

Runs on Windows (CI: the Build workflow with windows_shots=true). The scenes
and their notes are shoot_mac.py's: each shot starts the built washi.exe with
a data folder of its own (WASHI_SESSION_DIR) that opens the scene's note with
the notes folder in the sidebar. The window is set to 1600x900 visible pixels
(the Store wants 1366x768 or more) and captured from the screen, which is
first switched to 1920x1080 if it is smaller.

    python store/tools/shoot_windows.py --exe target/x86_64-pc-windows-msvc/release/washi.exe [LANG ...]

Without languages it shoots English. `SCENES=math,dark` limits a run.
Shots go to store/out/raw/windows/LANG/NN-scene.png. Needs Pillow.
"""

import argparse
import ctypes
import os
import shutil
import subprocess
import sys
import time
from ctypes import wintypes
from pathlib import Path

from PIL import ImageGrab

sys.path.insert(0, str(Path(__file__).resolve().parent))
from shoot_mac import ROOT, SCENES, stage  # noqa: E402

OUT = ROOT / "store" / "out" / "raw" / "windows"
WIDTH, HEIGHT = 1600, 900
X, Y = 120, 60
SCREEN = (1920, 1080)
# Seconds after the window is sized: pictures, formulas and diagrams render.
SETTLE = 5

user32 = ctypes.windll.user32
dwmapi = ctypes.windll.dwmapi
# Window handles are pointers: without these, ctypes would pass them as ints.
user32.GetWindowThreadProcessId.argtypes = [wintypes.HWND, ctypes.POINTER(wintypes.DWORD)]
user32.IsWindowVisible.argtypes = [wintypes.HWND]
user32.ShowWindow.argtypes = [wintypes.HWND, ctypes.c_int]
user32.SetWindowPos.argtypes = [wintypes.HWND, wintypes.HWND, ctypes.c_int, ctypes.c_int, ctypes.c_int, ctypes.c_int, wintypes.UINT]
user32.SetForegroundWindow.argtypes = [wintypes.HWND]
dwmapi.DwmGetWindowAttribute.argtypes = [wintypes.HWND, wintypes.DWORD, ctypes.c_void_p, wintypes.DWORD]


class DEVMODEW(ctypes.Structure):
    _fields_ = [
        ("dmDeviceName", wintypes.WCHAR * 32),
        ("dmSpecVersion", wintypes.WORD),
        ("dmDriverVersion", wintypes.WORD),
        ("dmSize", wintypes.WORD),
        ("dmDriverExtra", wintypes.WORD),
        ("dmFields", wintypes.DWORD),
        # The display half of the union: dmPosition, orientation, fixed output.
        ("dmPositionX", wintypes.LONG),
        ("dmPositionY", wintypes.LONG),
        ("dmDisplayOrientation", wintypes.DWORD),
        ("dmDisplayFixedOutput", wintypes.DWORD),
        ("dmColor", ctypes.c_short),
        ("dmDuplex", ctypes.c_short),
        ("dmYResolution", ctypes.c_short),
        ("dmTTOption", ctypes.c_short),
        ("dmCollate", ctypes.c_short),
        ("dmFormName", wintypes.WCHAR * 32),
        ("dmLogPixels", wintypes.WORD),
        ("dmBitsPerPel", wintypes.DWORD),
        ("dmPelsWidth", wintypes.DWORD),
        ("dmPelsHeight", wintypes.DWORD),
        ("dmDisplayFlags", wintypes.DWORD),
        ("dmDisplayFrequency", wintypes.DWORD),
        ("dmICMMethod", wintypes.DWORD),
        ("dmICMIntent", wintypes.DWORD),
        ("dmMediaType", wintypes.DWORD),
        ("dmDitherType", wintypes.DWORD),
        ("dmReserved1", wintypes.DWORD),
        ("dmReserved2", wintypes.DWORD),
        ("dmPanningWidth", wintypes.DWORD),
        ("dmPanningHeight", wintypes.DWORD),
    ]


def screen_size() -> tuple[int, int]:
    return user32.GetSystemMetrics(0), user32.GetSystemMetrics(1)


def ensure_screen():
    """At least SCREEN: a CI runner's display starts at 1024x768."""
    width, height = screen_size()
    if width >= SCREEN[0] and height >= SCREEN[1]:
        return
    mode = DEVMODEW()
    mode.dmSize = ctypes.sizeof(DEVMODEW)
    if not user32.EnumDisplaySettingsW(None, -1, ctypes.byref(mode)):  # ENUM_CURRENT_SETTINGS
        raise RuntimeError("cannot read the display mode")
    mode.dmPelsWidth, mode.dmPelsHeight = SCREEN
    mode.dmFields = 0x80000 | 0x100000  # DM_PELSWIDTH | DM_PELSHEIGHT
    result = user32.ChangeDisplaySettingsW(ctypes.byref(mode), 0)
    time.sleep(2)
    print(f"screen {width}x{height} -> {screen_size()[0]}x{screen_size()[1]} (ChangeDisplaySettings {result})", flush=True)
    if screen_size()[0] < X + WIDTH or screen_size()[1] < Y + HEIGHT + 60:
        raise RuntimeError(f"the screen is {screen_size()}, too small for a {WIDTH}x{HEIGHT} window")


def frame(hwnd) -> tuple[int, int, int, int]:
    """The window's visible bounds (no invisible resize borders, no shadow)."""
    rect = wintypes.RECT()
    dwmapi.DwmGetWindowAttribute(hwnd, 9, ctypes.byref(rect), ctypes.sizeof(rect))  # DWMWA_EXTENDED_FRAME_BOUNDS
    return rect.left, rect.top, rect.right, rect.bottom


def window_of(pid: int):
    """The process's biggest visible top-level window, or None."""
    found = []

    @ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
    def each(hwnd, _):
        owner = wintypes.DWORD()
        user32.GetWindowThreadProcessId(hwnd, ctypes.byref(owner))
        if owner.value == pid and user32.IsWindowVisible(hwnd):
            left, top, right, bottom = frame(hwnd)
            if right - left > 300 and bottom - top > 200:
                found.append(((right - left) * (bottom - top), hwnd))
        return True

    user32.EnumWindows(each, 0)
    return max(found)[1] if found else None


def place(hwnd):
    """Visible bounds of exactly WIDTH x HEIGHT at (X, Y)."""
    user32.ShowWindow(hwnd, 9)  # SW_RESTORE
    width, height = WIDTH, HEIGHT
    for _ in range(3):
        user32.SetWindowPos(hwnd, 0, X, Y, width, height, 0x0004 | 0x0010)  # SWP_NOZORDER | SWP_NOACTIVATE
        time.sleep(0.5)
        left, top, right, bottom = frame(hwnd)
        if (right - left, bottom - top) == (WIDTH, HEIGHT):
            break
        width += WIDTH - (right - left)
        height += HEIGHT - (bottom - top)
    user32.SetForegroundWindow(hwnd)


def shoot(exe: str, session: Path, out: Path):
    env = {**os.environ, "WASHI_SESSION_DIR": str(session)}
    app = subprocess.Popen([exe], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        hwnd = None
        for _ in range(100):
            time.sleep(0.2)
            if app.poll() is not None:
                raise RuntimeError(f"washi exited ({app.returncode})")
            hwnd = window_of(app.pid)
            if hwnd:
                break
        if not hwnd:
            raise RuntimeError("washi opened no window")
        place(hwnd)
        time.sleep(SETTLE)
        user32.SetForegroundWindow(hwnd)
        time.sleep(0.5)
        bounds = frame(hwnd)
        ImageGrab.grab(bbox=bounds, include_layered_windows=True).save(out)
        print(f"{out} {bounds[2] - bounds[0]}x{bounds[3] - bounds[1]}", flush=True)
    finally:
        app.kill()
        app.wait(10)


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--exe", required=True, help="the built washi.exe")
    parser.add_argument("langs", nargs="*", default=["en"])
    args = parser.parse_args()
    exe = str(Path(args.exe).resolve())
    try:
        ctypes.windll.shcore.SetProcessDpiAwareness(2)  # per monitor: real pixels
    except OSError:
        user32.SetProcessDPIAware()
    ensure_screen()
    only = os.environ.get("SCENES")
    for lang in args.langs:
        out_dir = OUT / lang
        out_dir.mkdir(parents=True, exist_ok=True)
        for i, (name, note, theme) in enumerate(SCENES, 1):
            if only and name not in only.split(","):
                continue
            tmp, session = stage(lang, note, theme, WIDTH, HEIGHT)
            try:
                shoot(exe, session, out_dir / f"{i:02}-{name}.png")
            finally:
                shutil.rmtree(tmp, ignore_errors=True)


if __name__ == "__main__":
    main()
