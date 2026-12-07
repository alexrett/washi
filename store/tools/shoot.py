#!/usr/bin/env python3
"""Store screenshots of the app itself, one language at a time.

For each language it puts that language's demo notes (store/content/<lang>/notes)
in the app, sets the app's language and theme in its settings file, writes the
scene to open (`.screenshot-scene.json`, read by `Washi::play_scene`), launches
the app and saves a screenshot.

    store/tools/shoot.py DEVICE [LANG ...]

DEVICE is ios-phone, ios-tablet, ios-duo-outer, ios-duo-inner, android-phone
or android-tablet. Without languages it shoots every folder in store/content.
The app must be built (scripts/ios-sim.sh, scripts/android.sh); the simulator
or emulator must run. Shots go to store/out/raw/DEVICE/LANG/NN-scene.png.

iPhone Duo has two screens and simctl can't fold it: close it (Simulator ›
Device › Posture) before ios-duo-outer, which shoots the outer screen like a
phone, and open it flat before ios-duo-inner, which shoots the inner one like
a tablet.
"""

import json
import os
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CONTENT = ROOT / "store" / "content"
OUT = ROOT / "store" / "out" / "raw"
BUNDLE_IOS = "dev.malikov.washi.mobile"
# The debug app (run-as needs it), installed beside the store app.
PACKAGE = "dev.malikov.washi.dev"
ADB = str(Path.home() / "Library/Android/sdk/platform-tools/adb")

DEVICES = {
    "ios-phone": {"kind": "ios", "udid": os.environ.get("WASHI_SIM_PHONE", "2DC3924D-CE55-4C8D-BF31-8C1EB8050373"), "tablet": False},
    "ios-tablet": {"kind": "ios", "udid": os.environ.get("WASHI_SIM_TABLET", "A4FA64D7-73A6-4DCC-A21A-F3BF86F6EACF"), "tablet": True},
    # iPhone Duo: simctl's display 1 is the outer screen, 3 the inner one.
    "ios-duo-outer": {"kind": "ios", "udid": os.environ.get("WASHI_SIM_DUO", "C6BBE7AD-5056-41E8-89FC-F067C7B4D01E"), "tablet": False, "display": 1},
    "ios-duo-inner": {"kind": "ios", "udid": os.environ.get("WASHI_SIM_DUO", "C6BBE7AD-5056-41E8-89FC-F067C7B4D01E"), "tablet": True, "display": 3},
    "android-phone": {"kind": "android", "tablet": False},
    "android-tablet": {"kind": "android", "tablet": True},
}

# (name, scene, theme). A scene's "note" and "search" name keys of store.json's "files".
# "split" is the split view the app restores at launch (its state.json):
# the note, and "preview" (its PDF), "source" or another note beside it.
PHONE_SCENES = [
    ("write", {"note": "write"}, "light"),
    ("tables", {"note": "tables"}, "light"),
    ("math", {"note": "math"}, "light"),
    ("files", {}, "light"),
    ("sync", {"page": "git"}, "light"),
    ("dark", {"note": "tables"}, "dark"),
    ("search", {"page": "search", "search": "search"}, "light"),
]
TABLET_SCENES = [
    ("write", {"note": "write"}, "light"),
    ("split", {"split": {"note": "tables", "kind": "preview"}}, "light"),
    ("tables", {"note": "tables"}, "light"),
    ("math", {"note": "math"}, "light"),
    ("sync", {"page": "git"}, "light"),
    ("dark", {"note": "tables"}, "dark"),
    ("search", {"note": "write", "page": "search", "search": "search"}, "light"),
]

# On iOS the PDF (and so the split's PDF preview) draws these languages'
# text as empty boxes or with misplaced marks: no split shot for them until
# it draws them.
IOS_PDF_NO_FONT = {"hi", "ja", "ko", "th", "zh-Hans", "zh-Hant"}

# The demo notes' modification times, newest first: the list shows them in
# this order (notes not named here are older).
ORDER = ["write", "tables", "math"]


def run(*args, **kw):
    return subprocess.run(args, check=True, capture_output=True, text=True, **kw).stdout


def stage(lang: str, scene: dict, theme: str, tablet) -> Path:
    """`tablet` is the tablet's kind ("ios", "android") or False."""
    """The app's home folder for one shot, built in a temporary folder."""
    content = CONTENT / lang
    meta = json.loads((content / "store.json").read_text())
    files = meta["files"]
    home = Path(tempfile.mkdtemp(prefix="washi-shot-"))
    # The notes are a clone of a GitHub repository, so the sync scene shows
    # one in use. Nothing syncs: there's no token and auto sync is off.
    docs = home / "Documents" / "notes"
    shutil.copytree(content / "notes", docs)
    shutil.copytree(CONTENT / "shared", docs / "assets")
    now = time.time()
    all_notes = sorted(p for p in docs.rglob("*.md"))
    for i, path in enumerate(all_notes):
        os.utime(path, (now - 86400 * (10 + i), now - 86400 * (10 + i)))
    for i, key in enumerate(ORDER):
        path = docs / files[key]
        os.utime(path, (now - 3600 * (i + 1), now - 3600 * (i + 1)))
    git = ["git", "-C", str(docs), "-c", "user.name=Anna", "-c", "user.email=anna@example.com"]
    run(*git, "init", "-q", "-b", "main")
    run(*git, "remote", "add", "origin", "https://github.com/anna/notes.git")
    run(*git, "add", "-A")
    run(*git, "commit", "-q", "-m", "Notes")
    support = home / "Library" / "Application Support"
    support.mkdir(parents=True)
    mobile = {
        "storage": "git",
        "git": {
            "url": "https://github.com/anna/notes.git",
            "auth": "token",
            "github": "anna",
            "branch": "main",
            "username": "anna",
            "author_name": "Anna",
            "author_email": "anna@users.noreply.github.com",
            "folder": "notes",
            "auto_sync": False,
        },
    }
    (support / "mobile.json").write_text(json.dumps(mobile))
    settings = {
        "theme": theme,
        "language": lang,
        "font_size": 20.0 if tablet == "ios" else 17.0,
        "spell_check": False,
    }
    (support / "settings.json").write_text(json.dumps(settings))
    (support / ".seeded").write_text("")
    played = {}
    if "note" in scene:
        played["note"] = files[scene["note"]]
    if "page" in scene:
        played["page"] = scene["page"]
    if "search" in scene:
        played["search"] = files[scene["search"]]
    (support / ".screenshot-scene.json").write_text(json.dumps(played, ensure_ascii=False))
    if "split" in scene:
        split = scene["split"]
        state = {"note": files[split["note"]], "kind": split["kind"], "active_first": True, "share": 0.5}
        if "other" in split:
            state["other"] = files[split["other"]]
        (support / "state.json").write_text(json.dumps(state, ensure_ascii=False))
    return home


def ios_prepare(udid: str):
    run("xcrun", "simctl", "bootstatus", udid, "-b")
    run("xcrun", "simctl", "install", udid, str(ROOT / "target/ios/Washi.app"))
    run("xcrun", "simctl", "status_bar", udid, "override", "--time", "9:41",
        "--dataNetwork", "wifi", "--wifiMode", "active", "--wifiBars", "3",
        "--cellularMode", "active", "--cellularBars", "4",
        "--batteryState", "charged", "--batteryLevel", "100")


def ios_shoot(udid: str, home: Path, out: Path, tablet: bool, display=None):
    container = Path(run("xcrun", "simctl", "get_app_container", udid, BUNDLE_IOS, "data").strip())
    subprocess.run(["xcrun", "simctl", "terminate", udid, BUNDLE_IOS], capture_output=True)
    for name in ("Documents", "Library/Application Support"):
        shutil.rmtree(container / name, ignore_errors=True)
        shutil.copytree(home / name, container / name, copy_function=shutil.copy2)
    run("xcrun", "simctl", "launch", udid, BUNDLE_IOS)
    time.sleep(4)
    shot = [f"--display={display}"] if display else []
    run("xcrun", "simctl", "io", udid, "screenshot", *shot, str(out))


def android_prepare(tablet: bool):
    run(ADB, "shell", "settings", "put", "global", "sysui_demo_allowed", "1")
    for extra in (
        ["-e", "command", "enter"],
        ["-e", "command", "clock", "-e", "hhmm", "0941"],
        ["-e", "command", "battery", "-e", "level", "100", "-e", "plugged", "false"],
        ["-e", "command", "network", "-e", "wifi", "show", "-e", "level", "4"],
        ["-e", "command", "network", "-e", "mobile", "hide"],
        ["-e", "command", "notifications", "-e", "visible", "false"],
    ):
        run(ADB, "shell", "am", "broadcast", "-a", "com.android.systemui.demo", *extra)


def android_shoot(home: Path, out: Path, tablet: bool):
    remote = "/data/local/tmp/washi-shot"
    # One script copies the notes in and sets their times again (adb push and
    # cp drop the times the list sorts by); a file spares the quoting of names
    # like "Lizbon'da hafta sonu.md" through adb, run-as and sh.
    def quote(text: str) -> str:
        return "'" + text.replace("'", "'\\''") + "'"
    lines = [
        "set -e",
        "rm -rf files/Documents 'files/Library/Application Support'",
        f"cp -r {remote}/Documents files/",
        "mkdir -p files/Library",
        f"cp -r '{remote}/Library/Application Support' files/Library/",
    ]
    for path in home.joinpath("Documents").rglob("*.md"):
        if ".git" in path.parts:
            continue
        stamp = time.strftime("%Y%m%d%H%M.%S", time.localtime(path.stat().st_mtime))
        lines.append(f"touch -t {stamp} " + quote("files/" + path.relative_to(home).as_posix()))
    (home / "setup.sh").write_text("\n".join(lines) + "\n")
    for path in home.rglob("*"):
        path.chmod(0o777 if path.is_dir() else 0o666)
    home.chmod(0o777)
    run(ADB, "shell", "rm", "-rf", remote)
    run(ADB, "push", str(home), remote)
    run(ADB, "shell", "am", "force-stop", PACKAGE)
    run(ADB, "shell", f"run-as {PACKAGE} sh {remote}/setup.sh")
    run(ADB, "shell", "am", "start", "-n", f"{PACKAGE}/dev.malikov.washi.MainActivity")
    time.sleep(5)
    with open(out, "wb") as f:
        subprocess.run([ADB, "exec-out", "screencap", "-p"], check=True, stdout=f)


def main():
    if len(sys.argv) < 2 or sys.argv[1] not in DEVICES:
        sys.exit(__doc__)
    name = sys.argv[1]
    device = DEVICES[name]
    langs = sys.argv[2:] or sorted(p.name for p in CONTENT.iterdir() if (p / "store.json").exists())
    scenes = TABLET_SCENES if device["tablet"] else PHONE_SCENES
    only = os.environ.get("SCENES")
    if device["kind"] == "ios":
        ios_prepare(device["udid"])
    else:
        android_prepare(device["tablet"])
    for lang in langs:
        out_dir = OUT / name / lang
        out_dir.mkdir(parents=True, exist_ok=True)
        for i, (scene_name, scene, theme) in enumerate(scenes, 1):
            if only and scene_name not in only.split(","):
                continue
            if scene_name == "split" and device["kind"] == "ios" and lang in IOS_PDF_NO_FONT:
                continue
            home = stage(lang, scene, theme, device["tablet"] and device["kind"])
            out = out_dir / f"{i:02}-{scene_name}.png"
            try:
                if device["kind"] == "ios":
                    ios_shoot(device["udid"], home, out, device["tablet"], device.get("display"))
                else:
                    android_shoot(home, out, device["tablet"])
            finally:
                shutil.rmtree(home, ignore_errors=True)
            print(out, flush=True)


if __name__ == "__main__":
    main()
