#!/usr/bin/env python3
"""Check the site's translations: the landing (`content/<lang>.json`) and the
other pages (`content/pages/<lang>.json`); and the user guide (`docs/<lang>/*.md`), which
must keep the English one's heading ids, keys, links, code fences and tables.

    site/check.py [LANG…]

Every language must have exactly the keys of `en.json`, none empty, and no
text left in English (the same as `en.json`) unless it is only names. Titles
and descriptions for search results must fit: 60 and 160 characters.
"""

import json
import re
import sys
from pathlib import Path

CONTENT = Path(__file__).resolve().parent / "content"
# Strings that may stay as in English: made only of names, or short enough to be shared.
SAME_OK = re.compile(r"^[\s\W\d]*(Git|GitHub|Markdown|Washi|Export|Slides|Assistant|Apache 2\.0 license)?[\s\W\d]*$")
# Words that are the same in some languages as in English.
SAME_WORDS = {"Open source", "Download", "Questions", "Computer", "Windows, Linux", "Docs"}
# Names that must survive translation wherever English has them.
# A name may also appear in its local spelling.
ALSO = {"Markdown": ["마크다운"], ".md": ["md"]}
KEEP = ["Washi", "Markdown", "iCloud", "GitHub", "Apache 2.0", "Rust", "Homebrew", "winget", "Pandoc", "Ollama", "Mermaid", "LaTeX", ".md",
        "Claude Code", "Codex", "Gemini CLI", "Excel", "Google Sheets", "JSON", "YouTube", "EPUB", "SSH",
        "Typora", "Obsidian", "Electron", "DirectX", "Vulkan", "OpenGL", "Hunspell", "Wayland", "X11", "AirDrop",
        "Windows", "Linux", "washi.exe", "glibc", "xdg-desktop-portal"]
TITLE_MAX, DESCRIPTION_MAX = 60, 160


def main():
    langs = sys.argv[1:] or sorted(p.stem for p in CONTENT.glob("*.json") if p.stem != "en")
    bad = 0
    for p in check_docs("en"):
        bad += 1
        print(f"en: {p}")
    for lang in langs:
        problems = []
        for folder in (CONTENT, CONTENT / "pages"):
            problems += check(folder, lang)
        problems += check_docs(lang)
        if problems:
            bad += 1
            print(f"{lang}:")
            for p in problems:
                print(f"  {p}")
    print(f"{len(langs) - bad} of {len(langs)} languages are fine")
    sys.exit(1 if bad else 0)


def check(folder, lang):
    """The problems with one language's file in `folder`, named by file."""
    en = json.loads((folder / "en.json").read_text("utf-8"))
    name = (folder / f"{lang}.json").relative_to(CONTENT)
    try:
        t = json.loads((folder / f"{lang}.json").read_text("utf-8"))
    except FileNotFoundError:
        return [f"{name} is missing"]
    problems = []
    if missing := [k for k in en if k not in t]:
        problems.append(f"missing keys {missing}")
    if extra := [k for k in t if k not in en]:
        problems.append(f"unknown keys {extra}")
    for k, v in t.items():
        if k not in en:
            continue
        if not v.strip():
            problems.append(f"{k} is empty")
        elif v == en[k] and not SAME_OK.match(v) and v not in SAME_WORDS:
            problems.append(f"{k} is still English")
        # `code` samples are typed as they are, in every language.
        for code in re.findall(r"`[^`]+`", en[k]):
            if code not in v:
                problems.append(f"{k} lost {code}")
        for word in KEEP:
            if word in en[k] and not any(n in v for n in [word, *ALSO.get(word, [])]):
                problems.append(f"{k} lost {word!r}")
        if k.endswith("meta_title") and len(v) > TITLE_MAX:
            problems.append(f"{k} is {len(v)} characters, over {TITLE_MAX}")
        if k.endswith("meta_description") and len(v) > DESCRIPTION_MAX:
            problems.append(f"{k} is {len(v)} characters, over {DESCRIPTION_MAX}")
    return [f"{name}: {p}" for p in problems]


DOCS = CONTENT.parent / "docs"
DOC_KEYS = ("title", "description", "nav", "h1", "lead")


def doc_parts(text):
    """What a translation must keep from the English page: front matter
    keys, heading ids by level, keys, links, inline code, code fences and
    table rows."""
    lines = text.split("\n")
    end = lines.index("---", 1)
    meta = dict(line.split(": ", 1) for line in lines[1:end] if ": " in line)
    body = "\n".join(lines[end + 1:])
    fences = re.findall(r"^\s*(```+\w*)", body, re.M)
    prose = re.sub(r"^(\s*)(```+)\w*\n.*?^\1\2\s*$", "", body, flags=re.M | re.S)
    return meta, {
        "headings": sorted(re.findall(r"^(#{2,4}) .*\{#([\w-]+)\}\s*$", prose, re.M)),
        "headings without an id": [h for h in re.findall(r"^#{2,4} .*$", prose, re.M) if not re.search(r"\{#[\w-]+\}\s*$", h)],
        "keys": sorted(re.findall(r"<kbd>(.+?)</kbd>", prose)),
        "links": sorted(re.findall(r"\]\(([^)\s]+)\)", prose)),
        "code fences": fences,
        "table rows": len(re.findall(r"^\|", prose, re.M)),
    }


def check_docs(lang):
    """The guide in lang (site/docs/<lang>/*.md) and the About page
    (site/about/<lang>.md) against the English ones."""
    problems = []
    folder = DOCS / lang
    if folder.exists():
        for en_path in sorted((DOCS / "en").glob("*.md")):
            problems += check_page(en_path, folder / en_path.name, f"docs/{lang}/{en_path.name}", lang)
    about = DOCS.parent / "about"
    if (about / f"{lang}.md").exists():
        problems += check_page(about / "en.md", about / f"{lang}.md", f"about/{lang}.md", lang)
    return problems


def check_page(en_path, path, name, lang):
    """One translated Markdown page against its English one."""
    problems = []
    if not path.exists():
        return [f"{name} is missing"]
    en_meta, en_parts = doc_parts(en_path.read_text("utf-8"))
    try:
        meta, parts = doc_parts(path.read_text("utf-8"))
    except (ValueError, IndexError):
        return [f"{name}: no front matter"]
    for key in DOC_KEYS + (("faq",) if "faq" in en_meta else ()):
        if not meta.get(key, "").strip():
            problems.append(f"{name}: no {key}")
        elif lang != "en" and key != "faq" and meta[key] == en_meta[key]:
            problems.append(f"{name}: {key} is still English")
    if len(meta.get("title", "")) > TITLE_MAX:
        problems.append(f"{name}: title is {len(meta['title'])} characters, over {TITLE_MAX}")
    if len(meta.get("description", "")) > DESCRIPTION_MAX:
        problems.append(f"{name}: description is {len(meta['description'])} characters, over {DESCRIPTION_MAX}")
    if parts["headings without an id"]:
        problems.append(f"{name}: headings without {{#id}}: {parts['headings without an id'][:3]}")
    for what in ("headings", "keys", "links", "code fences", "table rows"):
        if parts[what] != en_parts[what]:
            if isinstance(en_parts[what], int):
                problems.append(f"{name}: {parts[what]} {what}, English has {en_parts[what]}")
                continue
            lost = [x for x in en_parts[what] if x not in parts[what]]
            extra = [x for x in parts[what] if x not in en_parts[what]]
            problems.append(f"{name}: {what} differ; missing {lost[:4]}, extra {extra[:4]}")
    return problems


if __name__ == "__main__":
    main()
