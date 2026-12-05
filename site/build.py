#!/usr/bin/env python3
"""Build the Washi landing page in every language.

    site/build.py [--out target/site] [--images] [LANG ...]

Reads `site/content/<lang>.json` (the landing's own strings) and
`store/content/<lang>/store.json` (store captions and taglines, so the two
read the same), fills `site/template.html`, and writes `/index.html`
(English) plus `/<lang>/index.html`. Every link is relative, so the site
works from any path (GitHub Pages project site or a domain of its own).

Screenshots are the scaled copies in `site/img/<lang>/`, which are in git, so
the site builds anywhere (CI included) with no store pipeline. `--images`
remakes them from the store pipeline's raw shots (`store/out/raw/`) with
`sips`; run it after reshooting. A language without shots uses the English
ones.
"""

import argparse
import html
import json
import re
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SITE = ROOT / "site"
RAW = ROOT / "store/out/raw"
# Rebuild site/img from RAW (set by --images).
REFRESH = False

# Same order and names as crates/l10n/src/lib.rs.
LANGUAGES = [
    ("en", "English"), ("ar", "العربية"), ("ca", "Català"), ("cs", "Čeština"),
    ("da", "Dansk"), ("de", "Deutsch"), ("el", "Ελληνικά"), ("es", "Español"),
    ("fi", "Suomi"), ("fr", "Français"), ("he", "עברית"), ("hi", "हिन्दी"),
    ("hr", "Hrvatski"), ("hu", "Magyar"), ("id", "Bahasa Indonesia"),
    ("it", "Italiano"), ("ja", "日本語"), ("ko", "한국어"), ("ms", "Bahasa Melayu"),
    ("nb", "Norsk bokmål"), ("nl", "Nederlands"), ("pl", "Polski"),
    ("pt-BR", "Português (Brasil)"), ("pt-PT", "Português (Portugal)"),
    ("ro", "Română"), ("ru", "Русский"), ("sk", "Slovenčina"), ("sv", "Svenska"),
    ("th", "ไทย"), ("tr", "Türkçe"), ("uk", "Українська"), ("vi", "Tiếng Việt"),
    ("zh-Hans", "简体中文"), ("zh-Hant", "繁體中文"),
]
RTL = {"ar", "he"}
# BCP 47 tags for <html lang> and hreflang.
TAGS = {"zh-Hans": "zh-Hans", "zh-Hant": "zh-Hant", "nb": "nb", "pt-BR": "pt-BR", "pt-PT": "pt-PT"}

LINKS = {
    "repo": "https://github.com/alexrett/washi",
    "mac": "https://github.com/alexrett/washi/releases/latest/download/Washi.dmg",
    "app_store": "https://apps.apple.com/app/id6842877409",
    "play": "https://play.google.com/store/apps/details?id=dev.malikov.washi",
    "license": "https://github.com/alexrett/washi/blob/main/LICENSE",
}
# Flip to True once a store listing is live; until then its button says
# "Coming soon" and does not link.
LIVE = {"app_store": True, "play": True}
BREW = "brew install --cask alexrett/tap/washi"

# (feature key, caption key in store.json or own title key, device, raw shot)
FEATURES = [
    ("write", "cap:write", "ios-phone", "01-write"),
    ("tables", "cap:tables", "ios-phone", "02-tables"),
    ("math", "cap:math", "ios-phone", "03-math"),
    ("files", "cap:files", "ios-phone", "04-files"),
    ("sync", "feat_sync_title", "ios-phone", "05-sync"),
    ("search", "cap:search", "ios-phone", "07-search"),
    ("dark", "cap:dark", "ios-phone", "06-dark"),
]
HERO_SHOTS = [("ios-tablet", "02-tables"), ("ios-phone", "01-write")]
TABLET_SHOT = ("ios-tablet", "01-write")
MAC_SHOTS = {"light": ("mac", "03-math"), "dark": ("mac", "04-dark")}
MAC_ITEMS = ["export", "ai", "git", "slides", "links", "paste"]

WIDTH = {"ios-phone": 640, "ios-tablet": 1200, "mac": 1600}

ICONS = {
    "apple": '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M16.4 12.6c0-2.6 2.1-3.8 2.2-3.9-1.2-1.8-3.1-2-3.7-2-1.6-.2-3.1.9-3.9.9-.8 0-2-.9-3.3-.9-1.7 0-3.3 1-4.2 2.5-1.8 3.1-.5 7.7 1.3 10.2.9 1.2 1.9 2.6 3.2 2.6 1.3-.1 1.8-.8 3.3-.8s2 .8 3.3.8c1.4 0 2.3-1.3 3.1-2.5 1-1.4 1.4-2.8 1.4-2.9 0 0-2.7-1-2.7-4zM13.9 5c.7-.8 1.2-2 1-3.1-1 0-2.2.7-2.9 1.5-.6.7-1.2 1.9-1 3 1.1.1 2.2-.6 2.9-1.4z"/></svg>',
    "play": '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4.2 2.4 13.9 12l-9.7 9.6c-.3-.2-.5-.6-.5-1.1V3.5c0-.5.2-.9.5-1.1zm10.8 10.7 2.4 2.4-11.2 6.4 8.8-8.8zm3.6-4.5 2.7 1.6c.8.5.8 1.2 0 1.7l-2.7 1.6-2.6-2.5 2.6-2.4zM6.2 2.1l11.2 6.4-2.4 2.4-8.8-8.8z"/></svg>',
    "github": '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 .5a11.5 11.5 0 0 0-3.6 22.4c.6.1.8-.3.8-.6v-2c-3.2.7-3.9-1.5-3.9-1.5-.5-1.3-1.3-1.7-1.3-1.7-1-.7.1-.7.1-.7 1.2.1 1.8 1.2 1.8 1.2 1 1.8 2.8 1.3 3.5 1 .1-.8.4-1.3.7-1.6-2.6-.3-5.3-1.3-5.3-5.7 0-1.3.5-2.3 1.2-3.1-.1-.3-.5-1.5.1-3.1 0 0 1-.3 3.2 1.2a11 11 0 0 1 5.8 0c2.2-1.5 3.2-1.2 3.2-1.2.6 1.6.2 2.8.1 3.1.8.8 1.2 1.8 1.2 3.1 0 4.4-2.7 5.4-5.3 5.7.4.4.8 1.1.8 2.2v3.3c0 .3.2.7.8.6A11.5 11.5 0 0 0 12 .5z"/></svg>',
    "check": '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M9.5 16.2 5.3 12l-1.4 1.4 5.6 5.6L20.1 8.4 18.7 7z"/></svg>',
    "export": '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8zm4 18H6V4h7v5h5zm-9.5-4.5 3.5 3.5 3.5-3.5-1.4-1.4-1.1 1.1V11h-2v4.4l-1.1-1.1z"/></svg>',
    "ai": '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M10 2.5 11.6 7l4.4 1.6-4.4 1.6L10 14.6l-1.6-4.4L4 8.6 8.4 7zm8 9 1 2.6 2.5 1-2.5.9-1 2.6-1-2.6-2.5-.9 2.5-1zM7 16l.8 2 2 .8-2 .7L7 21.5l-.8-2-2-.7 2-.8z"/></svg>',
    "git": '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M7 3a3 3 0 0 0-1 5.8v6.4A3 3 0 1 0 8 15.2V13c.9.6 2 1 3.2 1H13a3 3 0 0 0 2.9 2.2A3 3 0 1 0 15 10.4 3 3 0 0 0 13 12h-1.8C9.4 12 8 10.6 8 8.8A3 3 0 0 0 7 3zm0 2a1 1 0 1 1 0 2 1 1 0 0 1 0-2zm9 6.2a1 1 0 1 1 0 2 1 1 0 0 1 0-2zM7 17a1 1 0 1 1 0 2 1 1 0 0 1 0-2z"/></svg>',
    "slides": '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M3 4h18v2h-1v9a2 2 0 0 1-2 2h-4.6l2.3 3.3-1.6 1.2-3.1-4.5-3.1 4.5-1.6-1.2L8.6 17H6a2 2 0 0 1-2-2V6H3zm3 2v9h12V6zm2 2h5v2H8zm0 3h8v2H8z"/></svg>',
    "links": '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M10.6 13.4a1 1 0 0 1 0-1.4l3.5-3.5a3 3 0 0 1 4.2 4.2l-2.1 2.1-1.4-1.4 2.1-2.1a1 1 0 0 0-1.4-1.4L12 13.4a1 1 0 0 1-1.4 0zm2.8-2.8a1 1 0 0 1 0 1.4l-3.5 3.5a3 3 0 0 1-4.2-4.2l2.1-2.1 1.4 1.4-2.1 2.1a1 1 0 0 0 1.4 1.4L12 10.6a1 1 0 0 1 1.4 0z"/></svg>',
    "paste": '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M16 3h-1.2a3 3 0 0 0-5.6 0H8a2 2 0 0 0-2 2v15a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2V5a2 2 0 0 0-2-2zm-4-.5a1 1 0 1 1 0 2 1 1 0 0 1 0-2zM16 20H8V5h1v2h6V5h1zm-6-9h4v2h-4zm0 4h4v2h-4z"/></svg>',
    "laptop": '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 5a2 2 0 0 1 2-2h12a2 2 0 0 1 2 2v10H4zm2 0v8h12V5zM2 17h20v1a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2z"/></svg>',
}


CURRENT = ' aria-current="page"'


def esc(s):
    return html.escape(s, quote=True)


def shot(device, name, lang, out):
    """The site's copy of a screenshot; returns its URL relative to the site root.

    With --images it is made from the raw shot; otherwise the copy already in
    site/img is used."""
    # Mac windows keep their transparent corners, so they stay PNG.
    fmt = "png" if device == "mac" else "jpeg"
    ext = "png" if fmt == "png" else "jpg"
    rel = lambda code: f"img/{code}/{device}-{name}.{ext}"  # noqa: E731
    if not REFRESH:
        for code in (lang, "en"):
            if (SITE / rel(code)).exists():
                return rel(code)
        sys.exit(f"missing site/{rel(lang)}; run site/build.py --images")
    src = RAW / device / lang / f"{name}.png"
    if not src.exists():
        lang = "en"
        src = RAW / device / lang / f"{name}.png"
    if not src.exists():
        sys.exit(f"missing screenshot {src}; run store/tools/shoot.py or shoot_mac.py first")
    dst = SITE / rel(lang)
    if not dst.exists() or dst.stat().st_mtime < src.stat().st_mtime:
        dst.parent.mkdir(parents=True, exist_ok=True)
        opts = [] if fmt == "png" else ["-s", "formatOptions", "82"]
        subprocess.run(
            ["sips", "-s", "format", fmt, *opts,
             "--resampleWidth", str(WIDTH[device]), str(src), "--out", str(dst)],
            check=True, capture_output=True)
    return rel(lang)


def load(lang):
    own = json.loads((SITE / "content" / f"{lang}.json").read_text("utf-8"))
    store = json.loads((ROOT / "store/content" / lang / "store.json").read_text("utf-8"))
    return own, store


def button(kind, top, name, href, soon, icon):
    cls = "btn store"
    if href is None:
        return (f'<span class="{cls} soon" aria-disabled="true">{ICONS[icon]}'
                f'<span><small>{esc(soon)}</small><b>{esc(name)}</b></span></span>')
    return (f'<a class="{cls}" href="{esc(href)}" data-kind="{kind}">{ICONS[icon]}'
            f'<span><small>{esc(top)}</small><b>{esc(name)}</b></span></a>')


def render(lang, template, out, en):
    t, store = load(lang)
    t = {**en, **{k: v for k, v in t.items() if v}}  # a missing string falls back to English
    cap = store["captions"]
    prefix = "" if lang == "en" else "../"
    src = lambda rel: prefix + rel  # noqa: E731

    def title(key):
        return cap[key[4:]] if key.startswith("cap:") else t[key]

    buttons = {
        "mac": button("mac", t["btn_mac_top"], "macOS", LINKS["mac"], t["soon"], "apple"),
        "app_store": button("app_store", t["btn_store_top"], "App Store",
                            LINKS["app_store"] if LIVE["app_store"] else None, t["soon"], "apple"),
        "play": button("play", t["btn_play_top"], "Google Play",
                       LINKS["play"] if LIVE["play"] else None, t["soon"], "play"),
    }

    features = []
    for i, (key, title_key, device, name) in enumerate(FEATURES):
        features.append(
            f'<article class="feature">'
            f'<div class="shot phone"><img src="{src(shot(device, name, lang, out))}" '
            f'alt="{esc(title(title_key))}" loading="lazy" width="640" height="1391"></div>'
            f'<h3>{esc(title(title_key))}</h3><p>{esc(t["feat_" + key])}</p></article>')

    mac_items = "".join(
        f'<li>{ICONS[k]}<div><h3>{esc(t[f"mac_{k}_title"])}</h3><p>{esc(t[f"mac_{k}"])}</p></div></li>'
        for k in MAC_ITEMS)

    ribbon = "".join(f"<li>{ICONS['check']}{esc(t['ribbon_' + k])}</li>"
                     for k in ["free", "open", "account", "tracking"])

    faq = "".join(
        f'<details><summary>{esc(t[f"faq_{k}_q"])}</summary><p>{esc(t[f"faq_{k}_a"])}</p></details>'
        for k in ["free", "where", "md"])

    def lang_href(code):
        if code == lang:
            return "./"
        if lang == "en":
            return f"{code}/"
        return "../" if code == "en" else f"../{code}/"

    languages = "".join(
        f'<li><a href="{lang_href(c)}" hreflang="{TAGS.get(c, c)}" lang="{TAGS.get(c, c)}"'
        f'{CURRENT if c == lang else ""}>{esc(n)}</a></li>'
        for c, n in LANGUAGES)
    current_name = dict(LANGUAGES)[lang]

    alternates = "\n".join(
        f'<link rel="alternate" hreflang="{TAGS.get(c, c)}" href="{lang_href(c)}">'
        for c, _ in LANGUAGES) + f'\n<link rel="alternate" hreflang="x-default" href="{lang_href("en")}">'

    hero = [src(shot(d, n, lang, out)) for d, n in HERO_SHOTS]
    tablet = src(shot(*TABLET_SHOT, lang, out))
    mac = {k: src(shot(*v, lang, out)) for k, v in MAC_SHOTS.items()}

    values = {
        **{k: esc(v) for k, v in t.items()},
        "lang": TAGS.get(lang, lang),
        "dir": "rtl" if lang in RTL else "ltr",
        "prefix": prefix,
        "name": esc(store["app_store"]["name"]),
        "tagline": esc(store["banner"]["tagline"]),
        "cap_tablet": esc(cap["tablet"]),
        "btn_mac": buttons["mac"],
        "btn_app_store": buttons["app_store"],
        "btn_play": buttons["play"],
        "brew": esc(BREW),
        "ribbon": ribbon,
        "features": "".join(features),
        "mac_items": mac_items,
        "faq": faq,
        "languages": languages,
        "current_language": esc(current_name),
        "alternates": alternates,
        "hero_tablet": hero[0],
        "hero_phone": hero[1],
        "tablet_shot": tablet,
        "mac_light": mac["light"],
        "mac_dark": mac["dark"],
        "repo": LINKS["repo"],
        "license_url": LINKS["license"],
        "icon_github": ICONS["github"],
        "icon_laptop": ICONS["laptop"],
        "icon_apple": ICONS["apple"],
        "icon_play": ICONS["play"],
        "redirect": REDIRECT if lang == "en" else "",
    }

    def fill(m):
        key = m.group(1)
        if key not in values:
            sys.exit(f"template asks for unknown key {key!r}")
        return values[key]

    page = re.sub(r"\{\{(\w+)\}\}", fill, template)
    dst = out / ("index.html" if lang == "en" else f"{lang}/index.html")
    dst.parent.mkdir(parents=True, exist_ok=True)
    dst.write_text(page, "utf-8")


# On the English root only: send a first-time visitor to their language once.
# A choice made in the language menu is remembered and wins.
REDIRECT = """<script>
(function () {
  try {
    if (localStorage.getItem("washi-lang")) return;
    localStorage.setItem("washi-lang", "auto");
  } catch (e) { return; }
  var have = %s;
  var map = {"zh-cn": "zh-Hans", "zh-sg": "zh-Hans", "zh-hans": "zh-Hans", "zh-tw": "zh-Hant",
    "zh-hk": "zh-Hant", "zh-mo": "zh-Hant", "zh-hant": "zh-Hant", "zh": "zh-Hans", "pt-br": "pt-BR",
    "pt": "pt-PT", "no": "nb", "nn": "nb", "iw": "he", "in": "id"};
  var langs = navigator.languages || [navigator.language || "en"];
  for (var i = 0; i < langs.length; i++) {
    var l = langs[i].toLowerCase(), base = l.split("-")[0];
    var code = map[l] || map[base] || (have.indexOf(base) >= 0 ? base : null);
    if (code === "en") return;
    if (code) { location.replace(code + "/"); return; }
  }
})();
</script>""" % json.dumps([c for c, _ in LANGUAGES])


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", default=str(ROOT / "target/site"))
    ap.add_argument("--images", action="store_true", help="remake site/img from store/out/raw")
    ap.add_argument("langs", nargs="*")
    args = ap.parse_args()
    global REFRESH
    REFRESH = args.images
    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)

    template = (SITE / "template.html").read_text("utf-8")
    shutil.copy(SITE / "style.css", out / "style.css")
    shutil.copy(SITE / "menu.js", out / "menu.js")
    shutil.copy(ROOT / "assets/icon.png", out / "icon.png")
    (out / ".nojekyll").write_text("")

    en = json.loads((SITE / "content/en.json").read_text("utf-8"))
    built = []
    for code, _ in LANGUAGES:
        if args.langs and code not in args.langs:
            continue
        if not (SITE / "content" / f"{code}.json").exists():
            print(f"skip {code}: no site/content/{code}.json")
            continue
        render(code, template, out, en)
        built.append(code)
    # The pages point at img/<lang>/…: ship site/img as it is now.
    shutil.copytree(SITE / "img", out / "img", dirs_exist_ok=True)
    print(f"built {len(built)} languages into {out}")


if __name__ == "__main__":
    main()
