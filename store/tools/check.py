#!/usr/bin/env python3
"""Checks store/content/<lang>: store.json's fields and limits, and that the
notes it names exist. Usage: store/tools/check.py [LANG ...]"""
import json, re, sys
from pathlib import Path

CONTENT = Path(__file__).resolve().parents[1] / "content"
LIMITS = {
    ("app_store", "name"): 30, ("app_store", "subtitle"): 30,
    ("app_store", "promotional_text"): 170, ("app_store", "keywords"): 100,
    ("app_store", "description"): 4000, ("app_store", "whats_new"): 4000,
    ("play", "title"): 30, ("play", "short_description"): 80, ("play", "full_description"): 4000,
    ("play", "whats_new"): 500,
}
CAPTIONS = ["write", "tables", "math", "files", "sync_ios", "sync_android", "dark", "search", "tablet", "split", "duo"]


def check(lang):
    errors = []
    d = CONTENT / lang
    en = json.loads((CONTENT / "en" / "store.json").read_text())
    try:
        meta = json.loads((d / "store.json").read_text())
    except Exception as e:
        return [f"store.json: {e}"]
    for (group, key), limit in LIMITS.items():
        value = meta.get(group, {}).get(key)
        if not value:
            errors.append(f"{group}.{key}: missing")
        elif len(value) > limit:
            errors.append(f"{group}.{key}: {len(value)} > {limit} characters")
    kw = meta.get("app_store", {}).get("keywords", "")
    if ", " in kw:
        errors.append("app_store.keywords: no spaces after commas")
    for key in CAPTIONS:
        value = meta.get("captions", {}).get(key)
        if not value:
            errors.append(f"captions.{key}: missing")
        elif len(value) > 40:
            errors.append(f"captions.{key}: {len(value)} > 40 characters (it goes on a banner)")
    for key in ("tagline", "points"):
        if not meta.get("banner", {}).get(key):
            errors.append(f"banner.{key}: missing")
    files = meta.get("files", {})
    for key in ("write", "tables", "math"):
        if not (d / "notes" / files.get(key, "?")).is_file():
            errors.append(f"files.{key}: notes/{files.get(key)} doesn't exist")
    notes = sorted((d / "notes").rglob("*.md"))
    if len(notes) != len(list((CONTENT / "en" / "notes").rglob("*.md"))):
        errors.append(f"notes: {len(notes)} files, English has {len(list((CONTENT / 'en' / 'notes').rglob('*.md')))}")
    query = files.get("search", "")
    write = (d / "notes" / files.get("write", "?"))
    if write.is_file():
        text = write.read_text()
        if not query or query.lower() not in text.lower():
            errors.append(f"files.search: {query!r} isn't in the {files.get('write')} note")
        if "assets/azulejos.png" not in text:
            errors.append("the write note lost its picture (assets/azulejos.png)")
        names = {p.stem for p in notes}
        for link in re.findall(r"\[\[([^\]]+)\]\]", text):
            if link not in names:
                errors.append(f"[[{link}]] names no note")
    math = d / "notes" / files.get("math", "?")
    if math.is_file() and "```mermaid" not in math.read_text():
        errors.append("the math note lost its mermaid block")
    return errors


langs = sys.argv[1:] or sorted(p.name for p in CONTENT.iterdir() if (p / "store.json").exists())
bad = 0
for lang in langs:
    errors = check(lang)
    bad += bool(errors)
    print(f"{lang}: " + ("ok" if not errors else "\n  " + "\n  ".join(errors)))
sys.exit(1 if bad else 0)
