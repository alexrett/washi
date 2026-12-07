#!/usr/bin/env python3
"""Store images from the raw screenshots (store/tools/shoot.py): each
screenshot under its language's headline, at the size the store wants, and
Google Play's feature graphic.

    store/tools/frame.py [LANG ...]

Writes store/out/final/DEVICE/LANG/NN-scene.jpg (DEVICE includes mac,
from store/tools/shoot_mac.py) and
store/out/final/play-feature/LANG.jpg.
"""

import json
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CONTENT = ROOT / "store" / "content"
RAW = ROOT / "store" / "out" / "raw"
FINAL = ROOT / "store" / "out" / "final"
TOOL = ROOT / "target" / "store" / "compose"
ICON = ROOT / "crates" / "mobile" / "ios" / "Assets.xcassets" / "AppIcon.appiconset" / "AppIcon.png"

# Device → (width, height): App Store 6.9" iPhone, 13" iPad and iPhone Duo; Google Play
# allows at most 2:1, so the phone is 9:16 and the tablet 16:10; the Mac App
# Store's largest 16:10 size for the Mac.
SIZES = {
    "ios-phone": (1320, 2868),
    "ios-tablet": (2064, 2752),
    # iPhone Duo's own screens: outer (closed) and inner (open flat).
    "ios-duo-outer": (1398, 2034),
    "ios-duo-inner": (2853, 2007),
    "android-phone": (1080, 1920),
    "android-tablet": (2560, 1600),
    "mac": (2880, 1800),
}


def caption_key(device: str, scene: str) -> str:
    if scene == "sync":
        return "sync_ios" if device.startswith("ios") else "sync_android"
    if scene == "write" and device == "ios-tablet":
        return "tablet"
    if scene == "write" and device == "ios-duo-inner":
        return "duo"
    return scene


def main():
    langs = sys.argv[1:] or sorted(p.name for p in CONTENT.iterdir() if (p / "store.json").exists())
    source = ROOT / "store" / "tools" / "compose.swift"
    if not TOOL.exists() or TOOL.stat().st_mtime < source.stat().st_mtime:
        TOOL.parent.mkdir(parents=True, exist_ok=True)
        subprocess.run(["swiftc", "-O", str(source), "-o", str(TOOL)], check=True)
    jobs = []
    for lang in langs:
        meta = json.loads((CONTENT / lang / "store.json").read_text())
        for device, (width, height) in SIZES.items():
            for raw in sorted((RAW / device / lang).glob("*.png")):
                scene = raw.stem.split("-", 1)[1]
                jobs.append({
                    "kind": "shot",
                    "input": str(raw),
                    "output": str(FINAL / device / lang / raw.name),
                    "width": width,
                    "height": height,
                    "caption": meta["captions"][caption_key(device, scene)],
                    "dark": scene == "dark",
                })
        hero = next((p for p in (RAW / "android-phone" / lang / "01-write.png",
                                 RAW / "ios-phone" / lang / "01-write.png") if p.exists()), None)
        if hero:
            jobs.append({
                "kind": "feature",
                "input": str(hero),
                "icon": str(ICON),
                "output": str(FINAL / "play-feature" / f"{lang}.png"),
                "width": 1024,
                "height": 500,
                "title": "Washi",
                "tagline": meta["banner"]["tagline"],
                "points": meta["banner"]["points"],
            })
    with tempfile.NamedTemporaryFile("w", suffix=".json", delete=False) as f:
        json.dump(jobs, f, ensure_ascii=False)
    subprocess.run([str(TOOL), f.name], check=True)
    # Google Play's 512×512 icon.
    icon = FINAL / "play-icon.png"
    subprocess.run(["sips", "-z", "512", "512", str(ICON), "--out", str(icon)], check=True, capture_output=True)
    print(icon)


if __name__ == "__main__":
    main()
