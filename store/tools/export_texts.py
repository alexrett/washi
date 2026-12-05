#!/usr/bin/env python3
"""The store listing texts as one file per field and store locale, in the
folder layout fastlane's `deliver` (App Store) and `supply` (Google Play)
read, so they can be pasted by hand or uploaded.

    store/tools/export_texts.py

Writes target/store/final/texts/app-store/<locale>/*.txt and
target/store/final/texts/play/<locale>/*.txt.
"""

import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CONTENT = ROOT / "store" / "content"
OUT = ROOT / "target" / "store" / "final" / "texts"

# Washi's language → App Store Connect locales. Spanish, French and English
# fill their regional variants too.
APP_STORE = {
    "ar": ["ar-SA"], "ca": ["ca"], "cs": ["cs"], "da": ["da"], "de": ["de-DE"],
    "el": ["el"], "en": ["en-US", "en-GB", "en-AU", "en-CA"], "es": ["es-ES", "es-MX"],
    "fi": ["fi"], "fr": ["fr-FR", "fr-CA"], "he": ["he"], "hi": ["hi"], "hr": ["hr"],
    "hu": ["hu"], "id": ["id"], "it": ["it"], "ja": ["ja"], "ko": ["ko"], "ms": ["ms"],
    "nb": ["no"], "nl": ["nl-NL"], "pl": ["pl"], "pt-BR": ["pt-BR"], "pt-PT": ["pt-PT"],
    "ro": ["ro"], "ru": ["ru"], "sk": ["sk"], "sv": ["sv"], "th": ["th"], "tr": ["tr"],
    "uk": ["uk"], "vi": ["vi"], "zh-Hans": ["zh-Hans"], "zh-Hant": ["zh-Hant"],
}
# Washi's language → Google Play locales.
PLAY = {
    "ar": ["ar"], "ca": ["ca"], "cs": ["cs-CZ"], "da": ["da-DK"], "de": ["de-DE"],
    "el": ["el-GR"], "en": ["en-US", "en-GB"], "es": ["es-ES", "es-419", "es-US"],
    "fi": ["fi-FI"], "fr": ["fr-FR", "fr-CA"], "he": ["iw-IL"], "hi": ["hi-IN"], "hr": ["hr"],
    "hu": ["hu-HU"], "id": ["id"], "it": ["it-IT"], "ja": ["ja-JP"], "ko": ["ko-KR"],
    "ms": ["ms"], "nb": ["no-NO"], "nl": ["nl-NL"], "pl": ["pl-PL"], "pt-BR": ["pt-BR"],
    "pt-PT": ["pt-PT"], "ro": ["ro"], "ru": ["ru-RU"], "sk": ["sk"], "sv": ["sv-SE"],
    "th": ["th"], "tr": ["tr-TR"], "uk": ["uk"], "vi": ["vi"], "zh-Hans": ["zh-CN"],
    "zh-Hant": ["zh-TW"],
}
APP_STORE_FIELDS = {
    "name": "name.txt", "subtitle": "subtitle.txt", "promotional_text": "promotional_text.txt",
    "keywords": "keywords.txt", "description": "description.txt", "whats_new": "release_notes.txt",
}
PLAY_FIELDS = {
    "title": "title.txt", "short_description": "short_description.txt",
    "full_description": "full_description.txt",
}


def main():
    count = 0
    for folder in sorted(CONTENT.iterdir()):
        if not (folder / "store.json").exists():
            continue
        meta = json.loads((folder / "store.json").read_text())
        for locale in APP_STORE[folder.name]:
            out = OUT / "app-store" / locale
            out.mkdir(parents=True, exist_ok=True)
            for key, name in APP_STORE_FIELDS.items():
                (out / name).write_text(meta["app_store"][key] + "\n")
            count += 1
        for locale in PLAY[folder.name]:
            out = OUT / "play" / locale
            out.mkdir(parents=True, exist_ok=True)
            for key, name in PLAY_FIELDS.items():
                (out / name).write_text(meta["play"][key] + "\n")
            (out / "video.txt").write_text("")
            count += 1
    print(f"{count} locales in {OUT}")


if __name__ == "__main__":
    main()
