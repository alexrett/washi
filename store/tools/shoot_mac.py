#!/usr/bin/env python3
"""Screenshots of the Mac app, one language at a time.

For each shot it copies the language's demo notes (store/content/<lang>/notes)
to a temporary folder and starts a private copy of the app on them: its own
data folder (WASHI_SESSION_DIR), so the Washi you work in is not touched. The
settings set the language and theme, the session file opens the scene's note
in a 1440×900 window with the folder in the sidebar. The window alone is
captured (2880×1800 on a Retina screen, transparent corners, no shadow).

    store/tools/shoot_mac.py [LANG ...]

Without languages it shoots every folder in store/content. `SCENES=math,dark`
limits a run. The app comes from /Applications/Washi.app unless WASHI_APP
names another binary. Each window shows on screen for a few seconds.
Shots go to store/out/raw/mac/LANG/NN-scene.png.
"""

import json
import os
import shutil
import signal
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CONTENT = ROOT / "store" / "content"
OUT = ROOT / "store" / "out" / "raw" / "mac"
APP = os.environ.get("WASHI_APP", "/Applications/Washi.app/Contents/MacOS/washi")
WINDOW_ID = ROOT / "target" / "store" / "window_id"
L10N = ROOT / "crates" / "l10n" / "locales"

# (name, note key of store.json's "files", theme)
SCENES = [
    ("write", "write", "light"),
    ("tables", "tables", "light"),
    ("math", "math", "light"),
    ("dark", "math", "dark"),
]
WIDTH, HEIGHT = 1440, 900
# Seconds after the window appears: pictures, formulas and diagrams render.
SETTLE = 2.5


def window_id_tool() -> Path:
    src = Path(__file__).with_name("window_id.swift")
    if not WINDOW_ID.exists() or WINDOW_ID.stat().st_mtime < src.stat().st_mtime:
        WINDOW_ID.parent.mkdir(parents=True, exist_ok=True)
        subprocess.run(["swiftc", "-O", str(src), "-o", str(WINDOW_ID)], check=True)
    return WINDOW_ID


def stage(lang: str, note_key: str, theme: str, width: int = WIDTH, height: int = HEIGHT) -> tuple[Path, Path]:
    """A temporary folder with the notes and the app's data; returns (temp, session dir).
    Also used by shoot_windows.py."""
    meta = json.loads((CONTENT / lang / "store.json").read_text(encoding="utf-8"))
    tmp = Path(tempfile.mkdtemp(prefix="washi-mac-shot-"))
    # The sidebar shows the folder's name: use the app's own word for notes.
    words = json.loads((L10N / f"{lang}.json").read_text(encoding="utf-8"))
    notes = tmp / words.get("mobile.notes", "Notes")
    shutil.copytree(CONTENT / lang / "notes", notes)
    shutil.copytree(CONTENT / "shared", notes / "assets")
    data = tmp / "data"
    session = data / "session"
    session.mkdir(parents=True)
    settings = {"theme": theme, "language": lang, "font_size": 16.0, "content_width": 48.0, "spell_check": False}
    (data / "settings.json").write_text(json.dumps(settings), encoding="utf-8")
    note = str(notes / meta["files"][note_key])
    state = {
        "version": 1,
        "tabs": [{"id": "shot-0", "path": note, "caret": {"leaf": 0, "offset": 0}, "scroll_y": 0.0, "source_mode": False}],
        "active": 0,
        "ui": {
            "zoom": 1.0,
            "dark": None,
            "sidebar_visible": True,
            "sidebar_root": str(notes),
            "sidebar_tab": "files",
            "sidebar_width": 240.0,
            "window": {"x": 120.0, "y": 60.0, "width": float(width), "height": float(height)},
            "typewriter": False,
            "focus_mode": False,
            "assistant_visible": False,
            "assistant_width": 340.0,
            "recent_files": [note],
            "recent_folders": [str(notes)],
        },
    }
    (session / "session.json").write_text(json.dumps(state, ensure_ascii=False), encoding="utf-8")
    return tmp, session


def shoot(session: Path, out: Path, tool: Path):
    env = {**os.environ, "WASHI_SESSION_DIR": str(session)}
    app = subprocess.Popen([APP], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        win = None
        for _ in range(50):
            time.sleep(0.2)
            r = subprocess.run([str(tool), str(app.pid)], capture_output=True, text=True)
            if r.returncode == 0:
                win = r.stdout.strip()
                break
        if not win:
            raise RuntimeError("the app opened no window")
        time.sleep(SETTLE)
        subprocess.run(["screencapture", "-x", "-o", "-l", win, str(out)], check=True)
    finally:
        app.send_signal(signal.SIGTERM)
        try:
            app.wait(5)
        except subprocess.TimeoutExpired:
            app.kill()


def main():
    langs = sys.argv[1:] or sorted(p.name for p in CONTENT.iterdir() if (p / "store.json").exists())
    only = os.environ.get("SCENES")
    tool = window_id_tool()
    for lang in langs:
        out_dir = OUT / lang
        out_dir.mkdir(parents=True, exist_ok=True)
        for i, (name, note, theme) in enumerate(SCENES, 1):
            if only and name not in only.split(","):
                continue
            tmp, session = stage(lang, note, theme)
            out = out_dir / f"{i:02}-{name}.png"
            try:
                shoot(session, out, tool)
            finally:
                shutil.rmtree(tmp, ignore_errors=True)
            print(out, flush=True)


if __name__ == "__main__":
    main()
