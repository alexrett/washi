#!/usr/bin/env python3
"""Build the Washi landing page in every language.

    site/build.py [--out target/site] [--images] [LANG ...]

Reads `site/content/<lang>.json` (the landing's own strings) and
`store/content/<lang>/store.json` (store captions and taglines, so the two
read the same), fills `site/template.html`, and writes `/index.html`
(English) plus `/<lang>/index.html`, the pages in PAGES for every language,
the English user guide at `/docs/` from `site/docs/*.md` (see markdown.py),
and around them sitemap.xml, robots.txt,
a web manifest and a 404 page. Links between pages are relative; the SEO
links (canonical, hreflang, sitemap, Open Graph) are absolute, built from
SITE_URL (override with WASHI_SITE_URL).

Screenshots are WebP copies at two widths in `site/img/<lang>/`, which are in
git, so the site builds anywhere (CI included) with no store pipeline.
`--images` remakes them from the store pipeline's raw shots
(`store/out/raw/`) with `cwebp`; run it after reshooting. A language without
shots uses the English ones. `--og` remakes the 1200×630 link previews in
`site/img/og/` with headless Chrome.
"""

import argparse
import functools
import html
import json
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path
from urllib.parse import quote

ROOT = Path(__file__).resolve().parent.parent
SITE = ROOT / "site"
RAW = ROOT / "store/out/raw"
# Rebuild site/img from RAW (set by --images).
REFRESH = False
# Where the site is served. Canonical, hreflang, sitemap and Open Graph links
# must be absolute.
SITE_URL = os.environ.get("WASHI_SITE_URL", "https://washi.malikov.tech/")
VERSION = re.search(r'^version = "([^"]+)"', (ROOT / "Cargo.toml").read_text(), re.M).group(1)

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
# Open Graph locales.
OG_LOCALE = {
    "en": "en_US", "ar": "ar_AR", "ca": "ca_ES", "cs": "cs_CZ", "da": "da_DK", "de": "de_DE",
    "el": "el_GR", "es": "es_ES", "fi": "fi_FI", "fr": "fr_FR", "he": "he_IL", "hi": "hi_IN",
    "hr": "hr_HR", "hu": "hu_HU", "id": "id_ID", "it": "it_IT", "ja": "ja_JP", "ko": "ko_KR",
    "ms": "ms_MY", "nb": "nb_NO", "nl": "nl_NL", "pl": "pl_PL", "pt-BR": "pt_BR", "pt-PT": "pt_PT",
    "ro": "ro_RO", "ru": "ru_RU", "sk": "sk_SK", "sv": "sv_SE", "th": "th_TH", "tr": "tr_TR",
    "uk": "uk_UA", "vi": "vi_VN", "zh-Hans": "zh_CN", "zh-Hant": "zh_TW",
}

LINKS = {
    "repo": "https://github.com/alexrett/washi",
    "mac": "https://github.com/alexrett/washi/releases/latest/download/Washi.dmg",
    "app_store": "https://apps.apple.com/app/id6842877409",
    "play": "https://play.google.com/store/apps/details?id=dev.malikov.washi",
    "ms_store": "https://apps.microsoft.com/detail/9NPTHDZB5XG0",
    # Release files must keep these names for the links to work.
    "windows": "https://github.com/alexrett/washi/releases/latest/download/Washi-windows-x64.msi",
    "linux": "https://github.com/alexrett/washi/releases/latest/download/Washi-linux-x86_64.deb",
    "linux_arm": "https://github.com/alexrett/washi/releases/latest/download/Washi-linux-aarch64.deb",
    # Signed with the upload key, not Play's app signing key: see apk_note.
    "apk": "https://github.com/alexrett/washi/releases/latest/download/Washi-android.apk",
    "license": "https://github.com/alexrett/washi/blob/main/LICENSE",
    # Google Play's closed test: join the group, then accept on Play.
    "play_group": "https://groups.google.com/g/washi-testers",
    "play_test": "https://play.google.com/apps/testing/dev.malikov.washi",
}
# Every download format, for the small links under the Windows and Linux
# buttons: (label, file on the latest release).
RELEASE = "https://github.com/alexrett/washi/releases/latest/download/"
FORMATS = {
    "windows": [("", [(".msi", "Washi-windows-x64.msi"), (".zip", "Washi-windows-x64.zip")])],
    "linux": [("x86_64", [(".deb", "Washi-linux-x86_64.deb"), (".rpm", "Washi-linux-x86_64.rpm"),
                          (".tar.gz", "Washi-linux-x86_64.tar.gz")]),
              ("ARM", [(".deb", "Washi-linux-aarch64.deb"), (".rpm", "Washi-linux-aarch64.rpm"),
                       (".tar.gz", "Washi-linux-aarch64.tar.gz")])],
}


def formats(kind):
    """Links to every package of a platform, one line per architecture."""
    if not LIVE[kind]:
        return ""
    lines = []
    for label, files in FORMATS[kind]:
        links = " · ".join(f'<a href="{esc(RELEASE + name)}">{esc(ext)}</a>' for ext, name in files)
        lines.append(f'<span>{esc(label) + " " if label else ""}{links}</span>')
    return f'<p class="alt-links" dir="ltr">{"".join(lines)}</p>'


PLAY_GROUP = "washi-testers@googlegroups.com"
# Store links carry where the visitor came from: the page language and the
# button's place on the page. Apple counts these in App Analytics > Campaigns
# (pt is the provider ID of the developer account), Google Play in its
# acquisition reports by UTM, Microsoft in Partner Center by cid. Nothing is added to the site itself.
APPLE_PROVIDER = "119710375"


def store_link(kind, lang, place):
    campaign = f"site-{lang.lower()}-{place}"
    if kind == "app_store":
        return f"{LINKS['app_store']}?pt={APPLE_PROVIDER}&ct={campaign}&mt=8"
    if kind == "ms_store":
        return f"{LINKS['ms_store']}?cid={campaign}"
    referrer = quote(f"utm_source=washi.malikov.tech&utm_medium={place}&utm_campaign=site-{lang.lower()}", safe="")
    return f"{LINKS['play']}&referrer={referrer}"


# Flip to True once a store listing or release is live; until then its button
# says "Coming soon" and does not link.
LIVE = {"app_store": True, "play": True, "windows": True, "linux": True}
# While Google Play is not live, invite people to its closed test instead.
PLAY_BETA = True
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
# The full feature list: (group, icon, tag of the whole card, {item: tag}).
# Texts are all_<group>_title and all_<group>_<n>; a tag marks a card or item
# that only the desktop app ("desktop") or only the mobile apps ("mobile") have.
ALL = [
    ("md", "markdown", None, {1: None, 2: None, 3: None, 4: None, 5: None, 6: None, 7: None}),
    ("sci", "functions", None, {1: None, 2: None, 3: None, 4: None, 5: "desktop"}),
    ("links", "links", None, {1: None, 2: None, 3: None, 4: None, 5: "desktop", 6: "desktop"}),
    ("sync", "sync", None, {1: None, 2: None, 3: None, 4: "mobile", 5: None, 6: "mobile"}),
    ("ai", "ai", "desktop", {1: None, 2: None, 3: None, 4: None, 5: None}),
    ("typing", "keyboard", None, {1: None, 2: None, 3: None, 4: None, 5: None}),
    ("yours", "tune", None, {1: None, 2: "desktop", 3: None, 4: "desktop", 5: "desktop", 6: None}),
    ("export", "export", None, {1: None, 2: "desktop", 3: "desktop", 4: "desktop", 5: "desktop"}),
    ("safe", "shield", None, {1: "desktop", 2: None, 3: None, 4: None}),
]

# Pages beyond the landing, each in every language, at <lang>/<path>:
# (key, path, kind). Their texts are in content/pages/<lang>.json, under
# <key>_*. A "platform" page has six points (<key>_p1…6, drawn with the
# icons in POINT_ICONS), install steps and its system's requirements; a
# "compare" page has a table (COMPARE) and how to move notes over.
PAGES = [
    ("mac", "mac/", "platform"),
    ("windows", "windows/", "platform"),
    ("linux", "linux/", "platform"),
    ("typora", "typora-alternative/", "compare"),
    ("obsidian", "obsidian-alternative/", "compare"),
]
POINT_ICONS = {
    "mac": ["laptop", "shield", "apple", "export", "ai", "git"],
    "windows": ["windows", "tune", "markdown", "shield", "export", "git"],
    "linux": ["linux", "tune", "markdown", "keyboard", "git", "ai"],
}
# The user guide, English only: site/docs/<slug>.md at docs/<slug>/, in
# this order ("index" is docs/ itself).
DOCS = ["index", "getting-started", "writing", "shortcuts", "settings", "views", "git",
        "export", "slides", "assistant", "mobile", "faq"]
# Comparison rows: (row label key, Washi's value, the other app's value).
# A value is a key in the pages strings, or "=text" for text kept as it is.
COMPARE = {
    "typora": ("Typora", [
        ("row_price", "val_free", "typora_price"),
        ("row_source", "val_open", "val_closed"),
        ("row_engine", "val_native", "val_electron"),
        ("row_computers", "=Mac, Windows, Linux", "=Mac, Windows, Linux"),
        ("row_mobile", "val_mobile_washi", "val_none"),
        ("row_sync", "washi_sync", "typora_sync"),
        ("row_ai", "val_ai_washi", "val_no"),
        ("row_math", "val_yes", "val_yes"),
        ("row_files", "val_files", "val_files"),
    ]),
    "obsidian": ("Obsidian", [
        ("row_price", "val_free", "obsidian_price"),
        ("row_source", "val_open", "val_closed"),
        ("row_engine", "val_native", "val_electron"),
        ("row_computers", "=Mac, Windows, Linux", "=Mac, Windows, Linux"),
        ("row_mobile", "val_mobile_washi", "val_mobile_washi"),
        ("row_sync", "washi_sync", "obsidian_sync"),
        ("row_plugins", "washi_plugins", "obsidian_plugins"),
        ("row_export", "val_export_washi", "obsidian_export"),
        ("row_math", "val_yes", "val_yes"),
        ("row_files", "val_files", "val_files"),
    ]),
}
# Where a platform page's requirement line comes from (landing strings).
REQUIREMENTS = {"mac": "platform_mac_req", "windows": "platform_windows_req", "linux": "platform_linux_req"}

# Widths each screenshot is kept at, for srcset.
SIZES = {"ios-phone": [320, 640], "ios-tablet": [600, 1200], "mac": [800, 1600]}

# Brand logos (apple, play, github, windows, linux) are Simple Icons, CC0:
# https://simpleicons.org. The rest are drawn for this page.
ICONS = {
    "android": '<svg viewBox="0 0 24 24" aria-hidden="true"><path fill-rule="evenodd" d="M2 19a10 10 0 0 1 20 0ZM7.3 14.6a1.3 1.3 0 1 0 2.6 0a1.3 1.3 0 1 0-2.6 0ZM14.1 14.6a1.3 1.3 0 1 0 2.6 0a1.3 1.3 0 1 0-2.6 0Z"/><path d="M6.6 9.2 4.8 6M17.4 9.2 19.2 6" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/></svg>',
    "apple": '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12.152 6.896c-.948 0-2.415-1.078-3.96-1.04-2.04.027-3.91 1.183-4.961 3.014-2.117 3.675-.546 9.103 1.519 12.09 1.013 1.454 2.208 3.09 3.792 3.039 1.52-.065 2.09-.987 3.935-.987 1.831 0 2.35.987 3.96.948 1.637-.026 2.676-1.48 3.676-2.948 1.156-1.688 1.636-3.325 1.662-3.415-.039-.013-3.182-1.221-3.22-4.857-.026-3.04 2.48-4.494 2.597-4.559-1.429-2.09-3.623-2.324-4.39-2.376-2-.156-3.675 1.09-4.61 1.09zM15.53 3.83c.843-1.012 1.4-2.427 1.245-3.83-1.207.052-2.662.805-3.532 1.818-.78.896-1.454 2.338-1.273 3.714 1.338.104 2.715-.688 3.559-1.701"/></svg>',
    "play": '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M22.018 13.298l-3.919 2.218-3.515-3.493 3.543-3.521 3.891 2.202a1.49 1.49 0 0 1 0 2.594zM1.337.924a1.486 1.486 0 0 0-.112.568v21.017c0 .217.045.419.124.6l11.155-11.087L1.337.924zm12.207 10.065l3.258-3.238L3.45.195a1.466 1.466 0 0 0-.946-.179l11.04 10.973zm0 2.067l-11 10.933c.298.036.612-.016.906-.183l13.324-7.54-3.23-3.21z"/></svg>',
    "github": '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 .297c-6.63 0-12 5.373-12 12 0 5.303 3.438 9.8 8.205 11.385.6.113.82-.258.82-.577 0-.285-.01-1.04-.015-2.04-3.338.724-4.042-1.61-4.042-1.61C4.422 18.07 3.633 17.7 3.633 17.7c-1.087-.744.084-.729.084-.729 1.205.084 1.838 1.236 1.838 1.236 1.07 1.835 2.809 1.305 3.495.998.108-.776.417-1.305.76-1.605-2.665-.3-5.466-1.332-5.466-5.93 0-1.31.465-2.38 1.235-3.22-.135-.303-.54-1.523.105-3.176 0 0 1.005-.322 3.3 1.23.96-.267 1.98-.399 3-.405 1.02.006 2.04.138 3 .405 2.28-1.552 3.285-1.23 3.285-1.23.645 1.653.24 2.873.12 3.176.765.84 1.23 1.91 1.23 3.22 0 4.61-2.805 5.625-5.475 5.92.42.36.81 1.096.81 2.22 0 1.606-.015 2.896-.015 3.286 0 .315.21.69.825.57C20.565 22.092 24 17.592 24 12.297c0-6.627-5.373-12-12-12"/></svg>',
    "check": '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M9.5 16.2 5.3 12l-1.4 1.4 5.6 5.6L20.1 8.4 18.7 7z"/></svg>',
    "export": '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8zm4 18H6V4h7v5h5zm-9.5-4.5 3.5 3.5 3.5-3.5-1.4-1.4-1.1 1.1V11h-2v4.4l-1.1-1.1z"/></svg>',
    "ai": '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M10 2.5 11.6 7l4.4 1.6-4.4 1.6L10 14.6l-1.6-4.4L4 8.6 8.4 7zm8 9 1 2.6 2.5 1-2.5.9-1 2.6-1-2.6-2.5-.9 2.5-1zM7 16l.8 2 2 .8-2 .7L7 21.5l-.8-2-2-.7 2-.8z"/></svg>',
    "git": '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M7 3a3 3 0 0 0-1 5.8v6.4A3 3 0 1 0 8 15.2V13c.9.6 2 1 3.2 1H13a3 3 0 0 0 2.9 2.2A3 3 0 1 0 15 10.4 3 3 0 0 0 13 12h-1.8C9.4 12 8 10.6 8 8.8A3 3 0 0 0 7 3zm0 2a1 1 0 1 1 0 2 1 1 0 0 1 0-2zm9 6.2a1 1 0 1 1 0 2 1 1 0 0 1 0-2zM7 17a1 1 0 1 1 0 2 1 1 0 0 1 0-2z"/></svg>',
    "slides": '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M3 4h18v2h-1v9a2 2 0 0 1-2 2h-4.6l2.3 3.3-1.6 1.2-3.1-4.5-3.1 4.5-1.6-1.2L8.6 17H6a2 2 0 0 1-2-2V6H3zm3 2v9h12V6zm2 2h5v2H8zm0 3h8v2H8z"/></svg>',
    "links": '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M10.6 13.4a1 1 0 0 1 0-1.4l3.5-3.5a3 3 0 0 1 4.2 4.2l-2.1 2.1-1.4-1.4 2.1-2.1a1 1 0 0 0-1.4-1.4L12 13.4a1 1 0 0 1-1.4 0zm2.8-2.8a1 1 0 0 1 0 1.4l-3.5 3.5a3 3 0 0 1-4.2-4.2l2.1-2.1 1.4 1.4-2.1 2.1a1 1 0 0 0 1.4 1.4L12 10.6a1 1 0 0 1 1.4 0z"/></svg>',
    "paste": '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M16 3h-1.2a3 3 0 0 0-5.6 0H8a2 2 0 0 0-2 2v15a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2V5a2 2 0 0 0-2-2zm-4-.5a1 1 0 1 1 0 2 1 1 0 0 1 0-2zM16 20H8V5h1v2h6V5h1zm-6-9h4v2h-4zm0 4h4v2h-4z"/></svg>',
    "windows": '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M0,0H11.377V11.372H0ZM12.623,0H24V11.372H12.623ZM0,12.623H11.377V24H0Zm12.623,0H24V24H12.623"/></svg>',
    "linux": '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12.504 0c-.155 0-.315.008-.48.021-4.226.333-3.105 4.807-3.17 6.298-.076 1.092-.3 1.953-1.05 3.02-.885 1.051-2.127 2.75-2.716 4.521-.278.832-.41 1.684-.287 2.489a.424.424 0 00-.11.135c-.26.268-.45.6-.663.839-.199.199-.485.267-.797.4-.313.136-.658.269-.864.68-.09.189-.136.394-.132.602 0 .199.027.4.055.536.058.399.116.728.04.97-.249.68-.28 1.145-.106 1.484.174.334.535.47.94.601.81.2 1.91.135 2.774.6.926.466 1.866.67 2.616.47.526-.116.97-.464 1.208-.946.587-.003 1.23-.269 2.26-.334.699-.058 1.574.267 2.577.2.025.134.063.198.114.333l.003.003c.391.778 1.113 1.132 1.884 1.071.771-.06 1.592-.536 2.257-1.306.631-.765 1.683-1.084 2.378-1.503.348-.199.629-.469.649-.853.023-.4-.2-.811-.714-1.376v-.097l-.003-.003c-.17-.2-.25-.535-.338-.926-.085-.401-.182-.786-.492-1.046h-.003c-.059-.054-.123-.067-.188-.135a.357.357 0 00-.19-.064c.431-1.278.264-2.55-.173-3.694-.533-1.41-1.465-2.638-2.175-3.483-.796-1.005-1.576-1.957-1.56-3.368.026-2.152.236-6.133-3.544-6.139zm.529 3.405h.013c.213 0 .396.062.584.198.19.135.33.332.438.533.105.259.158.459.166.724 0-.02.006-.04.006-.06v.105a.086.086 0 01-.004-.021l-.004-.024a1.807 1.807 0 01-.15.706.953.953 0 01-.213.335.71.71 0 00-.088-.042c-.104-.045-.198-.064-.284-.133a1.312 1.312 0 00-.22-.066c.05-.06.146-.133.183-.198.053-.128.082-.264.088-.402v-.02a1.21 1.21 0 00-.061-.4c-.045-.134-.101-.2-.183-.333-.084-.066-.167-.132-.267-.132h-.016c-.093 0-.176.03-.262.132a.8.8 0 00-.205.334 1.18 1.18 0 00-.09.4v.019c.002.089.008.179.02.267-.193-.067-.438-.135-.607-.202a1.635 1.635 0 01-.018-.2v-.02a1.772 1.772 0 01.15-.768c.082-.22.232-.406.43-.533a.985.985 0 01.594-.2zm-2.962.059h.036c.142 0 .27.048.399.135.146.129.264.288.344.465.09.199.14.4.153.667v.004c.007.134.006.2-.002.266v.08c-.03.007-.056.018-.083.024-.152.055-.274.135-.393.2.012-.09.013-.18.003-.267v-.015c-.012-.133-.04-.2-.082-.333a.613.613 0 00-.166-.267.248.248 0 00-.183-.064h-.021c-.071.006-.13.04-.186.132a.552.552 0 00-.12.27.944.944 0 00-.023.33v.015c.012.135.037.2.08.334.046.134.098.2.166.268.01.009.02.018.034.024-.07.057-.117.07-.176.136a.304.304 0 01-.131.068 2.62 2.62 0 01-.275-.402 1.772 1.772 0 01-.155-.667 1.759 1.759 0 01.08-.668 1.43 1.43 0 01.283-.535c.128-.133.26-.2.418-.2zm1.37 1.706c.332 0 .733.065 1.216.399.293.2.523.269 1.052.468h.003c.255.136.405.266.478.399v-.131a.571.571 0 01.016.47c-.123.31-.516.643-1.063.842v.002c-.268.135-.501.333-.775.465-.276.135-.588.292-1.012.267a1.139 1.139 0 01-.448-.067 3.566 3.566 0 01-.322-.198c-.195-.135-.363-.332-.612-.465v-.005h-.005c-.4-.246-.616-.512-.686-.71-.07-.268-.005-.47.193-.6.224-.135.38-.271.483-.336.104-.074.143-.102.176-.131h.002v-.003c.169-.202.436-.47.839-.601.139-.036.294-.065.466-.065zm2.8 2.142c.358 1.417 1.196 3.475 1.735 4.473.286.534.855 1.659 1.102 3.024.156-.005.33.018.513.064.646-1.671-.546-3.467-1.089-3.966-.22-.2-.232-.335-.123-.335.59.534 1.365 1.572 1.646 2.757.13.535.16 1.104.021 1.67.067.028.135.06.205.067 1.032.534 1.413.938 1.23 1.537v-.043c-.06-.003-.12 0-.18 0h-.016c.151-.467-.182-.825-1.065-1.224-.915-.4-1.646-.336-1.77.465-.008.043-.013.066-.018.135-.068.023-.139.053-.209.064-.43.268-.662.669-.793 1.187-.13.533-.17 1.156-.205 1.869v.003c-.02.334-.17.838-.319 1.35-1.5 1.072-3.58 1.538-5.348.334a2.645 2.645 0 00-.402-.533 1.45 1.45 0 00-.275-.333c.182 0 .338-.03.465-.067a.615.615 0 00.314-.334c.108-.267 0-.697-.345-1.163-.345-.467-.931-.995-1.788-1.521-.63-.4-.986-.87-1.15-1.396-.165-.534-.143-1.085-.015-1.645.245-1.07.873-2.11 1.274-2.763.107-.065.037.135-.408.974-.396.751-1.14 2.497-.122 3.854a8.123 8.123 0 01.647-2.876c.564-1.278 1.743-3.504 1.836-5.268.048.036.217.135.289.202.218.133.38.333.59.465.21.201.477.335.876.335.039.003.075.006.11.006.412 0 .73-.134.997-.268.29-.134.52-.334.74-.4h.005c.467-.135.835-.402 1.044-.7zm2.185 8.958c.037.6.343 1.245.882 1.377.588.134 1.434-.333 1.791-.765l.211-.01c.315-.007.577.01.847.268l.003.003c.208.199.305.53.391.876.085.4.154.78.409 1.066.486.527.645.906.636 1.14l.003-.007v.018l-.003-.012c-.015.262-.185.396-.498.595-.63.401-1.746.712-2.457 1.57-.618.737-1.37 1.14-2.036 1.191-.664.053-1.237-.2-1.574-.898l-.005-.003c-.21-.4-.12-1.025.056-1.69.176-.668.428-1.344.463-1.897.037-.714.076-1.335.195-1.814.12-.465.308-.797.641-.984l.045-.022zm-10.814.049h.01c.053 0 .105.005.157.014.376.055.706.333 1.023.752l.91 1.664.003.003c.243.533.754 1.064 1.189 1.637.434.598.77 1.131.729 1.57v.006c-.057.744-.48 1.148-1.125 1.294-.645.135-1.52.002-2.395-.464-.968-.536-2.118-.469-2.857-.602-.369-.066-.61-.2-.723-.4-.11-.2-.113-.602.123-1.23v-.004l.002-.003c.117-.334.03-.752-.027-1.118-.055-.401-.083-.71.043-.94.16-.334.396-.4.69-.533.294-.135.64-.202.915-.47h.002v-.002c.256-.268.445-.601.668-.838.19-.201.38-.336.663-.336zm7.159-9.074c-.435.201-.945.535-1.488.535-.542 0-.97-.267-1.28-.466-.154-.134-.28-.268-.373-.335-.164-.134-.144-.333-.074-.333.109.016.129.134.199.2.096.066.215.2.36.333.292.2.68.467 1.167.467.485 0 1.053-.267 1.398-.466.195-.135.445-.334.648-.467.156-.136.149-.267.279-.267.128.016.034.134-.147.332a8.097 8.097 0 01-.69.468zm-1.082-1.583V5.64c-.006-.02.013-.042.029-.05.074-.043.18-.027.26.004.063 0 .16.067.15.135-.006.049-.085.066-.135.066-.055 0-.092-.043-.141-.068-.052-.018-.146-.008-.163-.065zm-.551 0c-.02.058-.113.049-.166.066-.047.025-.086.068-.14.068-.05 0-.13-.02-.136-.068-.01-.066.088-.133.15-.133.08-.031.184-.047.259-.005.019.009.036.03.03.05v.02h.003z"/></svg>',
    "markdown": '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M22.27 19.385H1.73A1.73 1.73 0 010 17.655V6.345a1.73 1.73 0 011.73-1.73h20.54A1.73 1.73 0 0124 6.345v11.308a1.73 1.73 0 01-1.73 1.731zM5.769 15.923v-4.5l2.308 2.885 2.307-2.885v4.5h2.308V8.078h-2.308l-2.307 2.885-2.308-2.885H3.46v7.847zM21.232 12h-2.309V8.077h-2.307V12h-2.308l3.461 4.039z"/></svg>',
    "globe": '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 2a10 10 0 1 0 0 20 10 10 0 0 0 0-20zm6.9 6h-3a15.7 15.7 0 0 0-1.3-3.6A8 8 0 0 1 18.9 8zM12 4c.8 1.2 1.5 2.5 1.9 4h-3.8c.4-1.5 1.1-2.8 1.9-4zM4.3 14a8.2 8.2 0 0 1 0-4h3.4a16.5 16.5 0 0 0 0 4zm.8 2h3c.3 1.3.8 2.5 1.3 3.6A8 8 0 0 1 5.1 16zm3-8h-3a8 8 0 0 1 4.3-3.6C8.9 5.5 8.4 6.7 8.1 8zM12 20c-.8-1.2-1.5-2.5-1.9-4h3.8c-.4 1.5-1.1 2.8-1.9 4zm2.3-6H9.7a14.7 14.7 0 0 1 0-4h4.6a14.7 14.7 0 0 1 0 4zm.3 5.6c.5-1.1 1-2.3 1.3-3.6h3a8 8 0 0 1-4.3 3.6zm1.7-5.6a16.5 16.5 0 0 0 0-4h3.4a8.2 8.2 0 0 1 0 4z"/></svg>',
    # Material Icons, Apache 2.0: https://fonts.google.com/icons
    "functions": '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M18 4H6v2l6.5 6L6 18v2h12v-3h-7l5-5-5-5h7z"/></svg>',
    "sync": '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 4V1L8 5l4 4V6c3.31 0 6 2.69 6 6 0 1.01-.25 1.97-.7 2.8l1.46 1.46C19.54 15.03 20 13.57 20 12c0-4.42-3.58-8-8-8zm0 14c-3.31 0-6-2.69-6-6 0-1.01.25-1.97.7-2.8L5.24 7.74C4.46 8.97 4 10.43 4 12c0 4.42 3.58 8 8 8v3l4-4-4-4v3z"/></svg>',
    "keyboard": '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M20 5H4c-1.1 0-1.99.9-1.99 2L2 17c0 1.1.9 2 2 2h16c1.1 0 2-.9 2-2V7c0-1.1-.9-2-2-2zm-9 3h2v2h-2V8zm0 3h2v2h-2v-2zM8 8h2v2H8V8zm0 3h2v2H8v-2zm-1 2H5v-2h2v2zm0-3H5V8h2v2zm9 7H8v-2h8v2zm0-4h-2v-2h2v2zm0-3h-2V8h2v2zm3 3h-2v-2h2v2zm0-3h-2V8h2v2z"/></svg>',
    "tune": '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M3 17v2h6v-2H3zM3 5v2h10V5H3zm10 16v-2h8v-2h-8v-2h-2v6h2zM7 9v2H3v2h4v2h2V9H7zm14 4v-2H11v2h10zm-6-4h2V7h4V5h-4V3h-2v6z"/></svg>',
    "shield": '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 1 3 5v6c0 5.55 3.84 10.74 9 12 5.16-1.26 9-6.45 9-12V5l-9-4zm-2 16-4-4 1.41-1.41L10 14.17l6.59-6.59L18 9l-8 8z"/></svg>',
    "laptop": '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 5a2 2 0 0 1 2-2h12a2 2 0 0 1 2 2v10H4zm2 0v8h12V5zM2 17h20v1a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2z"/></svg>',
}


CURRENT = ' aria-current="page"'


def esc(s):
    return html.escape(s, quote=True)


def rich(text):
    """Escaped text in which `code` is shown as code."""
    return re.sub(r"`([^`]+)`", r'<code dir="ltr">\1</code>', esc(text))


def shot(device, name, lang):
    """The site's copies of a screenshot: returns their path without the
    "-<width>.webp" ending, relative to the site root.

    With --images they are made from the raw shot; otherwise the copies
    already in site/img are used."""
    rel = lambda code, w: f"img/{code}/{device}-{name}-{w}.webp"  # noqa: E731
    top = SIZES[device][-1]
    if REFRESH:
        src = RAW / device / lang / f"{name}.png"
        code = lang
        if not src.exists():
            code = "en"
            src = RAW / device / code / f"{name}.png"
        if not src.exists():
            sys.exit(f"missing screenshot {src}; run store/tools/shoot.py or shoot_mac.py first")
        for w in SIZES[device]:
            dst = SITE / rel(code, w)
            if not dst.exists() or dst.stat().st_mtime < src.stat().st_mtime:
                dst.parent.mkdir(parents=True, exist_ok=True)
                # Mac windows keep their transparent corners: WebP has alpha.
                subprocess.run(["cwebp", "-quiet", "-q", "80", "-m", "6", "-alpha_q", "100",
                                "-resize", str(w), "0", str(src), "-o", str(dst)], check=True)
        return f"img/{code}/{device}-{name}"
    for code in (lang, "en"):
        if (SITE / rel(code, top)).exists():
            return f"img/{code}/{device}-{name}"
    sys.exit(f"missing site/{rel(lang, top)}; run site/build.py --images")


def srcset(prefix, base, device):
    return ", ".join(f"{prefix}{base}-{w}.webp {w}w" for w in SIZES[device])


def img_attrs(prefix, base, device, sizes):
    """src, srcset and sizes of an <img> showing a screenshot."""
    top = SIZES[device][-1]
    return (f'src="{prefix}{base}-{top}.webp" srcset="{srcset(prefix, base, device)}" '
            f'sizes="{sizes}"')


def page_url(code, path=""):
    """The absolute address of a page: path is "" for the landing, or a
    PAGES path such as "windows/"."""
    return (SITE_URL if code == "en" else f"{SITE_URL}{code}/") + path


def load(lang):
    own = json.loads((SITE / "content" / f"{lang}.json").read_text("utf-8"))
    store = json.loads((ROOT / "store/content" / lang / "store.json").read_text("utf-8"))
    return own, store


def load_pages(lang, en_pages):
    """The pages' strings for lang, English where a string is missing."""
    path = SITE / "content/pages" / f"{lang}.json"
    own = json.loads(path.read_text("utf-8")) if path.exists() else {}
    return {**en_pages, **{k: v for k, v in own.items() if v}}


def page_links(p, home, prefix, docs=None, lang="en"):
    """Links to every page, for the footer; home is the language's root,
    docs the guide's address (the English one where it isn't translated).
    The About page is the language's own where it is translated."""
    about = prefix + ("" if lang == "en" or lang not in about_langs() else lang + "/") + "about/"
    return ("".join(f'<li><a href="{home}{path}">{esc(p["link_" + key])}</a></li>' for key, path, _ in PAGES)
            + f'<li><a href="{docs or prefix + "docs/"}">{esc(p["link_docs"])}</a></li>'
            + f'<li><a href="{about}">{esc(p["link_about"])}</a></li>')


def language_links(lang, path, prefix):
    """The language menu: the same page in every language."""
    return "".join(
        f'<li><a href="{prefix}{"" if c == "en" else c + "/"}{path}" hreflang="{TAGS.get(c, c)}" '
        f'lang="{TAGS.get(c, c)}"{CURRENT if c == lang else ""}>{esc(n)}</a></li>'
        for c, n in LANGUAGES)


def button(kind, top, name, href, soon, icon):
    cls = "btn store"
    if href is None:
        return (f'<span class="{cls} soon" aria-disabled="true" data-kind="{kind}">{ICONS[icon]}'
                f'<span><small>{esc(soon)}</small><b>{esc(name)}</b></span></span>')
    return (f'<a class="{cls}" href="{esc(href)}" data-kind="{kind}">{ICONS[icon]}'
            f'<span><small>{esc(top)}</small><b>{esc(name)}</b></span></a>')


def render(lang, template, out, en, en_pages):
    t, store = load(lang)
    pages = load_pages(lang, en_pages)
    t = {**en, **{k: v for k, v in t.items() if v}}  # a missing string falls back to English
    cap = store["captions"]
    prefix = "" if lang == "en" else "../"
    docs = "docs/" if lang in docs_langs() else prefix + "docs/"  # the guide, in English if not in lang

    def title(key):
        return cap[key[4:]] if key.startswith("cap:") else t[key]

    def live(kind):
        return LINKS[kind] if LIVE[kind] else None

    buttons = {
        "mac": button("mac", t["btn_mac_top"], "macOS", LINKS["mac"], t["soon"], "apple"),
        "windows": button("windows", t["btn_mac_top"], "Windows", live("windows"), t["soon"], "windows"),
        "linux": button("linux", t["btn_mac_top"], "Linux", live("linux"), t["soon"], "linux"),
        "app_store_hero": button("app_store", t["btn_store_top"], "App Store",
                                 store_link("app_store", lang, "hero") if LIVE["app_store"] else None,
                                 t["soon"], "apple"),
        "app_store": button("app_store", t["btn_store_top"], "App Store",
                            store_link("app_store", lang, "platforms") if LIVE["app_store"] else None,
                            t["soon"], "apple"),
        "ms_store_hero": button("ms_store", t["btn_play_top"], "Microsoft Store",
                                store_link("ms_store", lang, "hero"), t["soon"], "windows"),
        "ms_store": button("ms_store", t["btn_play_top"], "Microsoft Store",
                           store_link("ms_store", lang, "platforms"), t["soon"], "windows"),
        "play_hero": button("play", t["btn_play_top"], "Google Play",
                            store_link("play", lang, "hero") if LIVE["play"] else None, t["soon"], "play"),
        "play": button("play", t["btn_play_top"], "Google Play",
                       store_link("play", lang, "platforms") if LIVE["play"] else None, t["soon"], "play"),
    }
    play_beta = PLAY_BETA and not LIVE["play"]
    beta = ""
    if play_beta:
        # The hero button leads to the invitation in the Android card.
        buttons["play_hero"] = (
            f'<a class="btn store beta" href="#android-test" data-kind="play">{ICONS["play"]}'
            f'<span><small>{esc(t["beta_top"])}</small><b>Google Play</b></span></a>')
        beta = (
            f'<div class="play-test" id="android-test"><h4>{esc(t["beta_title"])}</h4>'
            f'<p>{esc(t["beta_text"])}</p><ol>'
            f'<li><a href="{esc(LINKS["play_group"])}">{esc(t["beta_step1"])}</a> '
            f'<code dir="ltr">{esc(PLAY_GROUP)}</code></li>'
            f'<li><a href="{esc(LINKS["play_test"])}">{esc(t["beta_step2"])}</a></li>'
            f'</ol><p class="beta-note">{esc(t["beta_note"])}</p></div>')

    features = []
    for i, (key, title_key, device, name) in enumerate(FEATURES):
        features.append(
            f'<article class="feature">'
            f'<div class="stage"><div class="shot phone"><img '
            f'{img_attrs(prefix, shot(device, name, lang), device, FEATURE_SIZES)} '
            f'alt="{esc(title(title_key))}" loading="lazy" decoding="async" width="640" height="1391"></div></div>'
            f'<h3>{esc(title(title_key))}</h3><p>{esc(t["feat_" + key])}</p></article>')

    def tag(kind):
        return f' <span class="tag {kind}">{esc(t["tag_" + kind])}</span>' if kind else ""

    all_cards = "".join(
        f'<article class="all-card">'
        f'<span class="shape" aria-hidden="true">{ICONS[icon]}</span>'
        f'<h3>{esc(t[f"all_{g}_title"])}{tag(card_tag)}</h3>'
        f'<ul>' + "".join(f'<li>{rich(t[f"all_{g}_{n}"])}{tag(item_tag)}</li>' for n, item_tag in items.items())
        + '</ul></article>'
        for g, icon, card_tag, items in ALL)

    # Drawn as a Markdown task list: every box is ticked.
    ribbon = "".join(f'<li><span class="box" aria-hidden="true"></span>{esc(t["ribbon_" + k])}</li>'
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

    hero = [shot(d, n, lang) for d, n in HERO_SHOTS]
    tablet = shot(*TABLET_SHOT, lang)
    mac = {k: shot(*v, lang) for k, v in MAC_SHOTS.items()}
    faq_items = [(t[f"faq_{k}_q"], t[f"faq_{k}_a"]) for k in ["free", "where", "md"]]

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
        "btn_app_store_hero": buttons["app_store_hero"],
        "btn_ms_store": buttons["ms_store"],
        "btn_ms_store_hero": buttons["ms_store_hero"],
        "btn_play": buttons["play"],
        "btn_play_hero": buttons["play_hero"],
        "play_beta": beta,
        "btn_windows": buttons["windows"],
        "btn_linux": buttons["linux"],
        "windows_formats": formats("windows"),
        "apk_link": button("apk", t["btn_mac_top"], "Android APK", LINKS["apk"], t["soon"], "android"),
        "apk_note": esc(t["apk_note"]),
        "linux_formats": formats("linux"),
        "os_detect": OS_DETECT,
        "brew": esc(BREW),
        "ribbon": ribbon,
        "features": "".join(features),
        "all_cards": all_cards,
        "faq": faq,
        "languages": languages,
        "current_language": esc(current_name),
        "head": head(lang, t["meta_title"], t["meta_description"], prefix, "", [
            app_node(lang, page_url(lang), t["meta_description"]),
            {"@type": "WebSite", "@id": f"{SITE_URL}#site", "name": "Washi", "url": SITE_URL,
             "inLanguage": [TAGS.get(c, c) for c, _ in LANGUAGES]},
            faq_node(lang, faq_items),
        ]),
        "styles": styles(prefix),
        "hero_tablet": img_attrs(prefix, hero[0], "ios-tablet", "(max-width: 900px) 78vw, 470px"),
        "hero_phone": img_attrs(prefix, hero[1], "ios-phone", "(max-width: 900px) 27vw, 160px"),
        "tablet_shot": img_attrs(prefix, tablet, "ios-tablet", "(max-width: 900px) 88vw, 560px"),
        "mac_light": img_attrs(prefix, mac["light"], "mac", MAC_SIZES),
        "mac_dark": srcset(prefix, mac["dark"], "mac"),
        "mac_sizes": MAC_SIZES,
        "repo": LINKS["repo"],
        "license_url": LINKS["license"],
        "icon_github": ICONS["github"],
        "icon_laptop": ICONS["laptop"],
        "icon_apple": ICONS["apple"],
        "icon_play": ICONS["play"],
        "icon_windows": ICONS["windows"],
        "icon_linux": ICONS["linux"],
        "icon_globe": ICONS["globe"],
        "page_links": page_links(pages, "", prefix, docs, lang),
        "nav_docs": esc(pages["link_docs"]),
        "docs_url": docs,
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


def render_page(lang, key, path, kind, template, out, en, en_pages):
    """One of PAGES in one language."""
    t, store = load(lang)
    t = {**en, **{k: v for k, v in t.items() if v}}
    p = load_pages(lang, en_pages)
    prefix = "../" if lang == "en" else "../../"
    home = "../"  # the language's landing
    docs = home + "docs/" if lang in docs_langs() else prefix + "docs/"

    def val(k):
        return esc(k[1:]) if k.startswith("=") else esc(p[k])

    hero_btn = lambda kind_, name, icon: button(kind_, t["btn_mac_top"], name, LINKS[kind_], t["soon"], icon)  # noqa: E731
    pick = ""
    if key == "mac":
        buttons = hero_btn("mac", "macOS", "apple")
    elif key == "windows":
        buttons = (hero_btn("windows", "Windows", "windows")
                   + button("ms_store", t["btn_play_top"], "Microsoft Store",
                            store_link("ms_store", lang, "windows-page"), t["soon"], "windows")
                   + formats("windows"))
    elif key == "linux":
        buttons = (hero_btn("linux", "Linux", "linux")
                   + f'<a class="btn store beta" href="{esc(LINKS["linux_arm"])}" data-kind="linux_arm">{ICONS["linux"]}'
                   f'<span><small>{esc(t["linux_arm"])}</small><b>Linux ARM</b></span></a>'
                   + formats("linux"))
    else:
        pick = " desktop-pick"
        buttons = (hero_btn("mac", "macOS", "apple") + hero_btn("windows", "Windows", "windows")
                   + hero_btn("linux", "Linux", "linux"))

    if key in ("windows", "linux"):
        tablet = shot(*TABLET_SHOT, lang)
        art = (f'<div class="sub-art shot tablet"><img {img_attrs(prefix, tablet, "ios-tablet", "(max-width: 900px) 92vw, 860px")} '
               f'alt="" width="1200" height="1600" fetchpriority="high"></div>')
    else:
        mac = {k: shot(*v, lang) for k, v in MAC_SHOTS.items()}
        art = (f'<picture class="mac-shot sub-art"><source srcset="{srcset(prefix, mac["dark"], "mac")}" sizes="{MAC_SIZES}" '
               f'media="(prefers-color-scheme: dark)"><img {img_attrs(prefix, mac["light"], "mac", MAC_SIZES)} alt="" '
               f'width="1600" height="1000" fetchpriority="high"></picture>')

    def steps(prefix_key):
        return "".join(f"<li>{rich(p[f'{prefix_key}_step{n}'])}</li>" for n in (1, 2, 3))

    if kind == "platform":
        points = "".join(
            f'<article class="all-card"><span class="shape" aria-hidden="true">{ICONS[icon]}</span>'
            f'<h3>{esc(p[f"{key}_p{n}_title"])}</h3><p>{rich(p[f"{key}_p{n}"])}</p></article>'
            for n, icon in enumerate(POINT_ICONS[key], 1))
        body = (f'<section class="points"><div class="wrap"><h2>{esc(p["why_title"])}</h2>'
                f'<div class="all-grid">{points}</div></div></section>'
                f'<section class="install"><div class="wrap narrow"><h2>{esc(p["install_title"])}</h2>'
                f'<ol class="steps">{steps(key)}</ol>'
                f'<p class="req"><b>{esc(p["req_title"])}:</b> {esc(t[REQUIREMENTS[key]])}</p></div></section>')
    else:
        other, rows = COMPARE[key]
        table = "".join(f'<tr><th scope="row">{esc(p[label])}</th><td>{val(a)}</td><td>{val(b)}</td></tr>'
                        for label, a, b in rows)
        body = (f'<section class="compare"><div class="wrap"><h2>{esc(p["compare_title"])}</h2>'
                f'<div class="table-wrap"><table><thead><tr><td></td><th scope="col">Washi</th>'
                f'<th scope="col">{other}</th></tr></thead><tbody>{table}</tbody></table></div>'
                f'<div class="better"><h3>{esc(p[f"{key}_better_title"])}</h3><p>{esc(p[f"{key}_better"])}</p></div>'
                f'</div></section>'
                f'<section class="install"><div class="wrap narrow"><h2>{esc(p["switch_title"])}</h2>'
                f'<ol class="steps">{steps(key)}</ol></div></section>')

    n_faq = 3 if kind == "platform" else 2
    faq_items = [(p[f"{key}_faq{n}_q"], p[f"{key}_faq{n}_a"]) for n in range(1, n_faq + 1)]
    faq = "".join(f'<details><summary>{esc(q)}</summary><p>{rich(a)}</p></details>' for q, a in faq_items)
    more = "".join(f'<li><a href="{home}{other_path}">{esc(p["link_" + other_key])}</a></li>'
                   for other_key, other_path, _ in PAGES if other_key != key)
    more += f'<li><a href="{home}">{esc(t["meta_title"])}</a></li>'

    url = page_url(lang, path)
    crumb = p[f"link_{key}"]
    graph = [
        app_node(lang, url, p[f"{key}_meta_description"],
                 *({"mac": ("macOS", LINKS["mac"]), "windows": ("Windows", LINKS["windows"]),
                    "linux": ("Linux", LINKS["linux"])}.get(key, ()))),
        {"@type": "BreadcrumbList", "itemListElement": [
            {"@type": "ListItem", "position": 1, "name": "Washi", "item": page_url(lang)},
            {"@type": "ListItem", "position": 2, "name": crumb, "item": url}]},
        faq_node(lang, faq_items),
    ]
    values = {
        **{k: esc(v) for k, v in t.items()},
        "lang": TAGS.get(lang, lang),
        "dir": "rtl" if lang in RTL else "ltr",
        "prefix": prefix,
        "home": home,
        "meta_title": esc(p[f"{key}_meta_title"]),
        "meta_description": esc(p[f"{key}_meta_description"]),
        "head": head(lang, p[f"{key}_meta_title"], p[f"{key}_meta_description"], prefix, path, graph),
        "styles": styles(prefix),
        "os_detect": OS_DETECT,
        "crumb": esc(crumb),
        "h1": esc(p[f"{key}_h1"]),
        "lead": esc(p[f"{key}_lead"]),
        "pick": pick,
        "buttons": buttons,
        "free_line": esc(p["free_line"]),
        "hero_art": art,
        "body": body,
        "faq": faq,
        "more_title": esc(p["more_title"]),
        "more": more,
        "languages": language_links(lang, path, prefix),
        "current_language": esc(dict(LANGUAGES)[lang]),
        "page_links": page_links(p, home, prefix, docs, lang),
        "nav_docs": esc(p["link_docs"]),
        "docs_url": docs,
        "repo": LINKS["repo"],
        "license_url": LINKS["license"],
        "icon_github": ICONS["github"],
        "icon_globe": ICONS["globe"],
    }

    def fill(m):
        k = m.group(1)
        if k not in values:
            sys.exit(f"page.html asks for unknown key {k!r}")
        return values[k]

    dst = out / ("" if lang == "en" else lang) / path / "index.html"
    dst.parent.mkdir(parents=True, exist_ok=True)
    dst.write_text(re.sub(r"\{\{(\w+)\}\}", fill, template), "utf-8")


# Docs pages: draw shortcuts for the visitor's system (Mac, or Windows and
# Linux), or the one they picked; before the first paint.
KEYS_DETECT = """<script>
(function () {
  var d = document.documentElement, k;
  try { k = localStorage.getItem("washi-keys"); } catch (e) {}
  d.setAttribute("data-keys", k || (d.getAttribute("data-os") ? "pc" : "mac"));
})();
</script>"""


def docs_langs():
    """Languages the guide is in: English and every translation that has
    all of DOCS."""
    return [c for c, _ in LANGUAGES
            if all((SITE / "docs" / c / f"{slug}.md").exists() for slug in DOCS)]


# The guide's languages offered to search engines. The other translations are
# for readers who come from the app or the site: noindex, not in the sitemap.
# All 34 made two thirds of the site help pages: too many for a young domain,
# where they compete with the landing for a place in the index.
DOCS_INDEXED = ["en"]


def docs_url(code, slug):
    return page_url(code, "docs/" if slug == "index" else f"docs/{slug}/")


def render_docs(code, out, en, en_pages, langs):
    """The user guide in one language: every page of DOCS, from Markdown."""
    import markdown
    template = (SITE / "docs.html").read_text("utf-8")
    t, _ = load(code)
    t = {**en, **{k: v for k, v in t.items() if v}}
    p = load_pages(code, en_pages)
    depth = 0 if code == "en" else 1
    pages = {}
    for slug in DOCS:
        prefix = "../" * (depth + (1 if slug == "index" else 2))
        src = (SITE / "docs" / code / f"{slug}.md").read_text("utf-8")
        pages[slug] = markdown.convert(src, prefix, code, p["docs_anchor"])
    for n, slug in enumerate(DOCS):
        page = pages[slug]
        meta = page.meta
        rel = "docs/" if slug == "index" else f"docs/{slug}/"
        prefix = "../" * (depth + (1 if slug == "index" else 2))
        home = "../" if slug == "index" else "../../"  # the language's landing
        docs = "./" if slug == "index" else "../"
        url = docs_url(code, slug)

        def href(other):
            return docs if other == "index" else f"{docs}{other}/"
        nav = ""
        for other in DOCS:
            current = CURRENT if other == slug else ""
            nav += f'<li><a href="{href(other)}"{current}>{esc(pages[other].meta["nav"])}</a>'
            if other == slug and page.toc and not page.faq:
                nav += "<ul>" + "".join(f'<li><a href="#{i}">{esc(x)}</a></li>' for i, x in page.toc) + "</ul>"
            nav += "</li>"
        pager = ""
        if n > 0:
            prev = DOCS[n - 1]
            pager += f'<a class="prev" href="{href(prev)}"><small>{esc(p["docs_prev"])}</small>{esc(pages[prev].meta["nav"])}</a>'
        if n + 1 < len(DOCS):
            nxt = DOCS[n + 1]
            pager += f'<a class="next" href="{href(nxt)}"><small>{esc(p["docs_next"])}</small>{esc(pages[nxt].meta["nav"])}</a>'
        sep = ' <span aria-hidden="true">/</span> '
        crumbs = f'<a href="{home}">Washi</a>{sep}'
        trail = [{"@type": "ListItem", "position": 1, "name": "Washi", "item": page_url(code)},
                 {"@type": "ListItem", "position": 2, "name": p["link_docs"], "item": docs_url(code, "index")}]
        if slug == "index":
            crumbs += f'<span aria-current="page">{esc(p["link_docs"])}</span>'
        else:
            crumbs += f'<a href="{docs}">{esc(p["link_docs"])}</a>{sep}<span aria-current="page">{esc(meta["nav"])}</span>'
            trail.append({"@type": "ListItem", "position": 3, "name": meta["nav"], "item": url})
        lang_tag = TAGS.get(code, code)
        changed = last_changed(f"site/docs/{code}/{slug}.md")
        graph = [{"@type": "TechArticle", "headline": meta["h1"], "description": meta["description"],
                  "url": url, "inLanguage": lang_tag,
                  **({"dateModified": changed} if changed else {}),
                  "about": {"@id": f"{SITE_URL}#app"}, "isPartOf": {"@type": "WebSite", "name": "Washi", "url": SITE_URL}},
                 {"@type": "BreadcrumbList", "itemListElement": trail}]
        if page.faq:
            graph.append(faq_node(code, page.faq))
        languages = "".join(
            f'<li><a href="{"../" * (depth + (1 if slug == "index" else 2))}{"" if c == "en" else c + "/"}{rel}" '
            f'hreflang="{TAGS.get(c, c)}" lang="{TAGS.get(c, c)}"{CURRENT if c == code else ""}>{esc(name)}</a></li>'
            for c, name in LANGUAGES if c in langs)
        values = {
            "lang": lang_tag,
            "dir": "rtl" if code in RTL else "ltr",
            "meta_title": esc(meta["title"]),
            "meta_description": esc(meta["description"]),
            "head": docs_head(code, slug, meta["title"], meta["description"], prefix, graph, DOCS_INDEXED,
                              index=code in DOCS_INDEXED),
            "styles": styles(prefix),
            "os_detect": OS_DETECT,
            "keys_detect": KEYS_DETECT,
            "prefix": prefix,
            "home": home,
            "docs": docs,
            "crumbs": crumbs,
            "h1": esc(meta["h1"]),
            "lead": esc(meta["lead"]),
            "nav": nav,
            "body": page.body,
            "pager": pager,
            "repo": LINKS["repo"],
            "license_url": LINKS["license"],
            "page_links": page_links(p, home, prefix, docs, code),
            "languages": languages,
            "current_language": esc(dict(LANGUAGES)[code]),
            "icon_globe": ICONS["globe"],
            **{k: esc(t[k]) for k in ("nav_features", "nav_download", "nav_source", "nav_language",
                                       "footer_license", "footer_privacy")},
            **{k: esc(p[k]) for k in ("docs_contents", "docs_keys_label", "docs_keys_pc", "docs_pager", "docs_report")},
            "nav_docs": esc(p["link_docs"]),
        }

        def fill(m):
            k = m.group(1)
            if k not in values:
                sys.exit(f"docs.html asks for unknown key {k!r}")
            return values[k]
        dst = out / ("" if code == "en" else code) / rel / "index.html"
        dst.parent.mkdir(parents=True, exist_ok=True)
        dst.write_text(re.sub(r"\{\{(\w+)\}\}", fill, template), "utf-8")


def docs_head(code, slug, title, desc, prefix, graph, langs, index=True):
    """head() for a page of the guide: alternates only to langs, the languages
    search engines may show; index=False keeps this page out of them."""
    url = docs_url(code, slug)
    title, desc = esc(title), esc(desc)
    og_image = og_image_url(code)
    ld = {"@context": "https://schema.org", "@graph": graph}
    lines = [f'<link rel="canonical" href="{url}">']
    if not index:
        lines.append('<meta name="robots" content="noindex, follow">')
    elif len(langs) > 1:
        lines += [f'<link rel="alternate" hreflang="{TAGS.get(c, c)}" href="{docs_url(c, slug)}">' for c in langs]
        lines.append(f'<link rel="alternate" hreflang="x-default" href="{docs_url("en", slug)}">')
    lines += [
        '<meta property="og:type" content="article">',
        '<meta property="og:site_name" content="Washi">',
        f'<meta property="og:url" content="{url}">',
        f'<meta property="og:title" content="{title}">',
        f'<meta property="og:description" content="{desc}">',
        f'<meta property="og:locale" content="{OG_LOCALE[code]}">',
        f'<meta property="og:image" content="{og_image}">',
        '<meta property="og:image:width" content="1200">',
        '<meta property="og:image:height" content="630">',
        '<meta name="twitter:card" content="summary_large_image">',
        f'<meta name="twitter:title" content="{title}">',
        f'<meta name="twitter:description" content="{desc}">',
        f'<meta name="twitter:image" content="{og_image}">',
        f'<link rel="icon" href="{prefix}img/icons/icon-32.png" sizes="32x32" type="image/png">',
        f'<link rel="apple-touch-icon" href="{prefix}img/icons/icon-180.png">',
        f'<link rel="manifest" href="{prefix}manifest.webmanifest">',
        '<script type="application/ld+json">' + json.dumps(ld, ensure_ascii=False).replace("</", "<\\/") + "</script>",
    ]
    return "\n".join(lines)


def about_langs():
    """Languages the About page is in: site/about/<lang>.md."""
    return [c for c, _ in LANGUAGES if (SITE / "about" / f"{c}.md").exists()]


def render_about(code, out, en, en_pages, langs):
    """The About page in one language, from site/about/<lang>.md."""
    import markdown
    template = (SITE / "about.html").read_text("utf-8")
    t, _ = load(code)
    t = {**en, **{k: v for k, v in t.items() if v}}
    p = load_pages(code, en_pages)
    depth = 0 if code == "en" else 1
    prefix = "../" * (depth + 1)
    home = "../"
    page = markdown.convert((SITE / "about" / f"{code}.md").read_text("utf-8"), prefix, code, p["docs_anchor"])
    meta = page.meta
    url = page_url(code, "about/")
    docs = "../docs/" if code in docs_langs() else prefix + "docs/"
    sep = ' <span aria-hidden="true">/</span> '
    crumbs = f'<a href="{home}">Washi</a>{sep}<span aria-current="page">{esc(meta["nav"])}</span>'
    lang_tag = TAGS.get(code, code)
    graph = [{"@type": "AboutPage", "name": meta["h1"], "description": meta["description"], "url": url,
              "inLanguage": lang_tag, "about": {"@id": f"{SITE_URL}#app"},
              "isPartOf": {"@type": "WebSite", "name": "Washi", "url": SITE_URL}},
             {"@type": "BreadcrumbList", "itemListElement": [
                 {"@type": "ListItem", "position": 1, "name": "Washi", "item": page_url(code)},
                 {"@type": "ListItem", "position": 2, "name": meta["nav"], "item": url}]}]
    head_html = docs_head(code, "index", meta["title"], meta["description"], prefix, graph, langs)
    # docs_head speaks of the guide's addresses: point them at this page.
    for c in [code, *langs, "en"]:
        head_html = head_html.replace(f'href="{docs_url(c, "index")}"', f'href="{page_url(c, "about/")}"')
        head_html = head_html.replace(f'content="{docs_url(c, "index")}"', f'content="{page_url(c, "about/")}"')
    languages = "".join(
        f'<li><a href="{prefix}{"" if c == "en" else c + "/"}about/" hreflang="{TAGS.get(c, c)}" '
        f'lang="{TAGS.get(c, c)}"{CURRENT if c == code else ""}>{esc(name)}</a></li>'
        for c, name in LANGUAGES if c in langs)
    values = {
        "lang": lang_tag,
        "dir": "rtl" if code in RTL else "ltr",
        "meta_title": esc(meta["title"]),
        "meta_description": esc(meta["description"]),
        "head": head_html,
        "styles": styles(prefix),
        "os_detect": OS_DETECT,
        "prefix": prefix,
        "home": home,
        "docs": docs,
        "crumbs": crumbs,
        "h1": esc(meta["h1"]),
        "lead": esc(meta["lead"]),
        "body": page.body,
        "repo": LINKS["repo"],
        "license_url": LINKS["license"],
        "page_links": page_links(p, home, prefix, docs, code),
        "languages": languages,
        "current_language": esc(dict(LANGUAGES)[code]),
        "icon_globe": ICONS["globe"],
        **{k: esc(t[k]) for k in ("nav_features", "nav_download", "nav_source", "nav_language",
                                   "footer_license", "footer_privacy")},
        **{k: esc(p[k]) for k in ("docs_report",)},
        "nav_docs": esc(p["link_docs"]),
    }

    def fill(m):
        k = m.group(1)
        if k not in values:
            sys.exit(f"about.html asks for unknown key {k!r}")
        return values[k]
    dst = out / ("" if code == "en" else code) / "about" / "index.html"
    dst.parent.mkdir(parents=True, exist_ok=True)
    dst.write_text(re.sub(r"\{\{(\w+)\}\}", fill, template), "utf-8")


FEATURE_SIZES = "(max-width: 640px) 38vw, (max-width: 1000px) 26vw, 210px"
MAC_SIZES = "(max-width: 1100px) 90vw, 980px"
STYLE = (SITE / "style.css").read_text("utf-8")


def styles(prefix):
    """The stylesheet, inlined: one request less before the first paint.
    Its url()s are relative to the site root, so they get the page's prefix."""
    css = re.sub(r"/\*.*?\*/", "", STYLE, flags=re.S)
    css = re.sub(r"\s+", " ", css)
    css = re.sub(r" ?([{};,>]) ?", r"\1", css).replace(";}", "}")
    return "<style>" + css.replace('url("img/', f'url("{prefix}img/') + "</style>"


def head(lang, title, desc, prefix, path, graph):
    """Canonical and hreflang links, Open Graph and Twitter cards, icons and
    JSON-LD (the nodes in graph) for one language's page at path."""
    url = page_url(lang, path)
    og_image = og_image_url(lang)
    lines = [f'<link rel="canonical" href="{url}">']
    lines += [f'<link rel="alternate" hreflang="{TAGS.get(c, c)}" href="{page_url(c, path)}">' for c, _ in LANGUAGES]
    lines.append(f'<link rel="alternate" hreflang="x-default" href="{page_url("en", path)}">')
    title, desc = esc(title), esc(desc)
    lines += [
        '<meta property="og:type" content="website">',
        '<meta property="og:site_name" content="Washi">',
        f'<meta property="og:url" content="{url}">',
        f'<meta property="og:title" content="{title}">',
        f'<meta property="og:description" content="{desc}">',
        f'<meta property="og:locale" content="{OG_LOCALE[lang]}">',
        *[f'<meta property="og:locale:alternate" content="{OG_LOCALE[c]}">' for c, _ in LANGUAGES if c != lang],
        f'<meta property="og:image" content="{og_image}">',
        '<meta property="og:image:type" content="image/jpeg">',
        '<meta property="og:image:width" content="1200">',
        '<meta property="og:image:height" content="630">',
        f'<meta property="og:image:alt" content="{title}">',
        '<meta name="twitter:card" content="summary_large_image">',
        f'<meta name="twitter:title" content="{title}">',
        f'<meta name="twitter:description" content="{desc}">',
        f'<meta name="twitter:image" content="{og_image}">',
        f'<link rel="icon" href="{prefix}img/icons/icon-32.png" sizes="32x32" type="image/png">',
        f'<link rel="icon" href="{prefix}img/icons/icon-192.png" sizes="192x192" type="image/png">',
        f'<link rel="apple-touch-icon" href="{prefix}img/icons/icon-180.png">',
        f'<link rel="manifest" href="{prefix}manifest.webmanifest">',
    ]
    ld = {"@context": "https://schema.org", "@graph": graph}
    lines.append('<script type="application/ld+json">'
                 + json.dumps(ld, ensure_ascii=False).replace("</", "<\\/") + "</script>")
    return "\n".join(lines)


def og_image_url(lang):
    return f"{SITE_URL}img/og/{lang if (SITE / f'img/og/{lang}.jpg').exists() else 'en'}.jpg"


def app_node(lang, url, desc, systems="macOS, Windows, Linux, iOS, iPadOS, Android", download=LINKS["mac"]):
    """The app, for JSON-LD."""
    return {
        "@type": "SoftwareApplication",
        "@id": f"{SITE_URL}#app",
        "name": "Washi",
        "url": url,
        "description": desc,
        "inLanguage": TAGS.get(lang, lang),
        "applicationCategory": "ProductivityApplication",
        "applicationSubCategory": "Markdown editor",
        "operatingSystem": systems,
        "softwareVersion": VERSION,
        "isAccessibleForFree": True,
        "license": "https://www.apache.org/licenses/LICENSE-2.0",
        "offers": {"@type": "Offer", "price": "0", "priceCurrency": "USD"},
        "downloadUrl": download,
        "image": f"{SITE_URL}img/icons/icon-512.png",
        "screenshot": og_image_url(lang),
        "sameAs": [LINKS["repo"]],
    }


def faq_node(lang, items):
    return {
        "@type": "FAQPage",
        "inLanguage": TAGS.get(lang, lang),
        "mainEntity": [{"@type": "Question", "name": q,
                        "acceptedAnswer": {"@type": "Answer", "text": a.replace("`", "")}} for q, a in items],
    }


# Every page: mark the visitor's desktop system on <html data-os>, before the
# first paint, so the hero offers its download instead of the Mac one.
OS_DETECT = """<script>
(function () {
  var p = (navigator.userAgentData && navigator.userAgentData.platform) || navigator.platform || "";
  var ua = navigator.userAgent, os = "";
  if (/Win/i.test(p)) os = "windows";
  else if (/Linux|X11/i.test(p + " " + ua) && !/Android|CrOS/i.test(ua)) os = "linux";
  if (os) document.documentElement.setAttribute("data-os", os);
})();
</script>"""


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
    ap.add_argument("--og", action="store_true", help="remake the link previews in site/img/og")
    ap.add_argument("langs", nargs="*")
    args = ap.parse_args()
    global REFRESH
    REFRESH = args.images
    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    if args.og:
        make_og([c for c, _ in LANGUAGES if not args.langs or c in args.langs])

    template = (SITE / "template.html").read_text("utf-8")
    shutil.copy(SITE / "style.css", out / "style.css")
    shutil.copy(SITE / "menu.js", out / "menu.js")
    # Kept at the old address for links made before the icons moved.
    shutil.copy(SITE / "img/icons/icon-512.png", out / "icon.png")
    (out / ".nojekyll").write_text("")

    en = json.loads((SITE / "content/en.json").read_text("utf-8"))
    en_pages = json.loads((SITE / "content/pages/en.json").read_text("utf-8"))
    page_template = (SITE / "page.html").read_text("utf-8")
    built = []
    for code, _ in LANGUAGES:
        if args.langs and code not in args.langs:
            continue
        if not (SITE / "content" / f"{code}.json").exists():
            print(f"skip {code}: no site/content/{code}.json")
            continue
        render(code, template, out, en, en_pages)
        for key, path, kind in PAGES:
            render_page(code, key, path, kind, page_template, out, en, en_pages)
        built.append(code)
    langs = docs_langs()
    for code in langs:
        if not args.langs or code in args.langs:
            render_docs(code, out, en, en_pages, langs)
    langs = about_langs()
    for code in langs:
        if not args.langs or code in args.langs:
            render_about(code, out, en, en_pages, langs)
    # The privacy policy the stores link to: one English page, /privacy/.
    (out / "privacy").mkdir(exist_ok=True)
    shutil.copy(SITE / "privacy.html", out / "privacy" / "index.html")
    shutil.copy(SITE / "404.html", out / "404.html")
    write_extras(out)
    # The pages point at img/<lang>/…: ship site/img as it is now.
    shutil.copytree(SITE / "img", out / "img", dirs_exist_ok=True)
    print(f"built {len(built)} languages into {out}")


CHROME = os.environ.get("CHROME", "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome")


def make_og(langs):
    """Render site/img/og/<lang>.jpg, the 1200×630 link previews, with headless Chrome."""
    import tempfile
    template = (SITE / "og.html").read_text("utf-8")
    (SITE / "img/og").mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as tmp:
        for code in langs:
            t, store = load(code)
            phone = shot("ios-phone", "01-write", code)
            page = (template.replace("{{lang}}", TAGS.get(code, code))
                    .replace("{{dir}}", "rtl" if code in RTL else "ltr")
                    .replace("{{icon}}", (SITE / "img/icons/icon-180.png").as_uri())
                    .replace("{{phone}}", (SITE / f"{phone}-640.webp").as_uri())
                    .replace("{{title}}", esc(t["hero_title"]))
                    .replace("{{tagline}}", esc(store["banner"]["tagline"])))
            src = Path(tmp) / f"{code}.html"
            src.write_text(page, "utf-8")
            png = Path(tmp) / f"{code}.png"
            subprocess.run([CHROME, "--headless=new", "--disable-gpu", "--hide-scrollbars",
                            "--allow-file-access-from-files", "--window-size=1200,630",
                            f"--screenshot={png}", src.as_uri()], check=True, capture_output=True)
            subprocess.run(["sips", "-s", "format", "jpeg", "-s", "formatOptions", "84", str(png),
                            "--out", str(SITE / f"img/og/{code}.jpg")], check=True, capture_output=True)
            print("og", code)


@functools.cache
def git_dates():
    """{path: date of its last commit} for the site's sources. Empty without
    the full history (no git, a shallow clone): no date beats a wrong one."""
    def git(*args):
        return subprocess.run(["git", "-c", "core.quotePath=false", *args], cwd=ROOT, check=True,
                              capture_output=True, encoding="utf-8").stdout
    try:
        if git("rev-parse", "--is-shallow-repository").strip() != "false":
            print("shallow clone: no dates in the sitemap")
            return {}
        log = git("log", "--format=commit %cs", "--name-only", "--", "site", "store/content")
    except (OSError, subprocess.CalledProcessError):
        print("no git history: no dates in the sitemap")
        return {}
    dates, day = {}, ""
    for line in log.splitlines():
        if line.startswith("commit "):
            day = line.removeprefix("commit ")
        elif line:
            dates[line] = max(day, dates.get(line, ""))
    return dates


def last_changed(*paths):
    """The day the text in these files last changed, or "" if unknown. Only
    texts count: Google stops trusting dates that move with every deploy."""
    return max((git_dates().get(p, "") for p in paths), default="")


def sitemap_url(loc, alts, *sources):
    day = last_changed(*sources)
    return f"<url><loc>{loc}</loc>{f'<lastmod>{day}</lastmod>' if day else ''}{alts}</url>\n"


def write_extras(out):
    """sitemap.xml (every page for search engines, with its alternates),
    robots.txt and the web manifest."""
    urls = ""
    for path in ["", *[p for _, p, _ in PAGES]]:
        alts = "".join(f'<xhtml:link rel="alternate" hreflang="{TAGS.get(c, c)}" href="{page_url(c, path)}"/>'
                       for c, _ in LANGUAGES)
        alts += f'<xhtml:link rel="alternate" hreflang="x-default" href="{page_url("en", path)}"/>'
        urls += "".join(
            sitemap_url(page_url(c, path), alts, *([f"site/content/pages/{c}.json"] if path else
                                                   [f"site/content/{c}.json", f"store/content/{c}/store.json"]))
            for c, _ in LANGUAGES)
    langs = DOCS_INDEXED
    for d in DOCS:
        alts = ""
        if len(langs) > 1:
            alts = "".join(f'<xhtml:link rel="alternate" hreflang="{TAGS.get(c, c)}" href="{docs_url(c, d)}"/>' for c in langs)
            alts += f'<xhtml:link rel="alternate" hreflang="x-default" href="{docs_url("en", d)}"/>'
        urls += "".join(sitemap_url(docs_url(c, d), alts, f"site/docs/{c}/{d}.md") for c in langs)
    langs = about_langs()
    alts = ""
    if len(langs) > 1:
        alts = "".join(f'<xhtml:link rel="alternate" hreflang="{TAGS.get(c, c)}" href="{page_url(c, "about/")}"/>' for c in langs)
        alts += f'<xhtml:link rel="alternate" hreflang="x-default" href="{page_url("en", "about/")}"/>'
    urls += "".join(sitemap_url(page_url(c, "about/"), alts, f"site/about/{c}.md") for c in langs)
    urls += sitemap_url(f"{SITE_URL}privacy/", "", "site/privacy.html")
    (out / "sitemap.xml").write_text(
        '<?xml version="1.0" encoding="UTF-8"?>\n'
        '<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" '
        'xmlns:xhtml="http://www.w3.org/1999/xhtml">\n' + urls + "</urlset>\n", "utf-8")
    (out / "robots.txt").write_text(f"User-agent: *\nAllow: /\n\nSitemap: {SITE_URL}sitemap.xml\n")
    (out / "manifest.webmanifest").write_text(json.dumps({
        "name": "Washi", "short_name": "Washi", "start_url": "./", "display": "browser",
        "background_color": "#f6f6fc", "theme_color": "#4b4fe6",
        "icons": [{"src": "img/icons/icon-192.png", "sizes": "192x192", "type": "image/png"},
                  {"src": "img/icons/icon-512.png", "sizes": "512x512", "type": "image/png"}],
    }, indent=2) + "\n")


if __name__ == "__main__":
    main()
