#!/usr/bin/env python3
"""Check the landing's translations.

    site/check.py [LANG…]

Every language must have exactly the keys of `en.json`, none empty, and no
text left in English (the same as `en.json`) unless it is only names.
"""

import json
import re
import sys
from pathlib import Path

CONTENT = Path(__file__).resolve().parent / "content"
# Strings that may stay as in English: made only of names, or short enough to be shared.
SAME_OK = re.compile(r"^[\s\W\d]*(Git|GitHub|Markdown|Washi|Export|Slides|Assistant|Apache 2\.0 license)?[\s\W\d]*$")
# Words that are the same in some languages as in English.
SAME_WORDS = {"Open source", "Download", "Questions", "Computer"}
# Names that must survive translation wherever English has them.
# A name may also appear in its local spelling.
ALSO = {"Markdown": ["마크다운"], ".md": ["md"]}
KEEP = ["Washi", "Markdown", "iCloud", "GitHub", "Apache 2.0", "Rust", "Homebrew", "Pandoc", "Ollama", "Mermaid", "LaTeX", ".md",
        "Claude Code", "Codex", "Gemini CLI", "Excel", "Google Sheets", "JSON", "YouTube", "EPUB", "SSH"]


def main():
    en = json.loads((CONTENT / "en.json").read_text("utf-8"))
    langs = sys.argv[1:] or sorted(p.stem for p in CONTENT.glob("*.json") if p.stem != "en")
    bad = 0
    for lang in langs:
        try:
            t = json.loads((CONTENT / f"{lang}.json").read_text("utf-8"))
        except FileNotFoundError:
            print(f"{lang}: missing"); bad += 1; continue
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
            for name in KEEP:
                if name in en[k] and not any(n in v for n in [name, *ALSO.get(name, [])]):
                    problems.append(f"{k} lost {name!r}")
        if problems:
            bad += 1
            print(f"{lang}:")
            for p in problems:
                print(f"  {p}")
    print(f"{len(langs) - bad} of {len(langs)} languages are fine")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
