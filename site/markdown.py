"""The small Markdown the documentation in `site/docs/` is written in.

Only what those pages use: front matter, headings (with ids), paragraphs,
lists (nested by two spaces), fenced code, tables, `> ` notes, and inline
code, bold, italic, links and keys. A key is written in keymap syntax,
`<kbd>cmd-shift-f</kbd>`, and drawn twice, the Mac way and the Windows and
Linux way, so the page can show the visitor's own; `<kbd>alt-left|ctrl-left</kbd>`
gives the two when they differ by more than ⌘ and Ctrl, and `mac:ctrl-a` or
`pc:ctrl-y` a key that only one system has.

A link to `/path` is to the site's root (in the page's language) and comes
out relative to the page. Headings carry their ids, `## Text {#id}`, so a
translation keeps the English ones and links between pages still land.
"""

import html
import re

MAC_MODS = [("ctrl", "⌃"), ("alt", "⌥"), ("shift", "⇧"), ("cmd", "⌘")]
PC_MODS = [("ctrl", "Ctrl"), ("cmd", "Ctrl"), ("alt", "Alt"), ("shift", "Shift")]
MAC_KEYS = {"cmd": "⌘", "ctrl": "⌃", "alt": "⌥", "shift": "⇧", "enter": "↩", "backspace": "⌫", "delete": "⌦", "tab": "⇥", "escape": "Esc", "space": "Space",
            "up": "↑", "down": "↓", "left": "←", "right": "→", "home": "Home", "end": "End"}
PC_KEYS = {"cmd": "Ctrl", "ctrl": "Ctrl", "alt": "Alt", "shift": "Shift", "enter": "Enter", "backspace": "Backspace", "delete": "Delete", "tab": "Tab", "escape": "Esc",
           "space": "Space", "up": "↑", "down": "↓", "left": "←", "right": "→", "home": "Home", "end": "End"}


def split_keys(keys):
    """`cmd-shift-[` → ({"cmd", "shift"}, "["); the key may be "-"."""
    mods = set()
    while True:
        for m in ("cmd", "ctrl", "alt", "shift"):
            if keys.startswith(m + "-") and len(keys) > len(m) + 1:
                mods.add(m)
                keys = keys[len(m) + 1:]
                break
        else:
            return mods, keys


def key_name(key, names):
    if key in names:
        return names[key]
    if re.fullmatch(r"f\d+", key):
        return key.upper()
    return key.upper() if len(key) == 1 else key.capitalize()


def mac_keys(keys):
    mods, key = split_keys(keys)
    return "".join(sym for m, sym in MAC_MODS if m in mods) + key_name(key, MAC_KEYS)


def pc_keys(keys):
    mods, key = split_keys(keys)
    names = []
    for m, name in PC_MODS:
        if m in mods and name not in names:
            names.append(name)
    return "+".join(names + [key_name(key, PC_KEYS)])


def kbd(spec):
    # "mac:keys" and "pc:keys" exist on one system only: always drawn so.
    if spec.startswith("mac:"):
        return f"<kbd>{html.escape(mac_keys(spec[4:]))}</kbd>"
    if spec.startswith("pc:"):
        return f"<kbd>{html.escape(pc_keys(spec[3:]))}</kbd>"
    mac, _, pc = spec.partition("|")
    m, p = mac_keys(mac.strip()), pc_keys((pc or mac).strip())
    if m == p:
        return f"<kbd>{html.escape(m)}</kbd>"
    return (f'<kbd class="k"><span class="m">{html.escape(m)}</span>'
            f'<span class="p">{html.escape(p)}</span></kbd>')


def slug(text):
    text = re.sub(r"<[^>]+>", "", text)
    text = re.sub(r"[^\w\s-]", "", text.lower())
    return re.sub(r"[\s_]+", "-", text).strip("-")


class Page:
    def __init__(self, meta, body, toc, faq):
        self.meta = meta  # front matter
        self.body = body  # HTML
        self.toc = toc  # [(id, text)] of the h2s
        self.faq = faq  # [(question, answer text)] on a FAQ page


def convert(source, prefix, lang="en", anchor="Link to this section", faq=False):
    """A Page from Markdown; prefix leads from the page to the site root,
    and links to the site go to lang's version of each page (the privacy
    policy is English only). anchor labels a heading's # link.
    With faq, every ### is a question that opens to its answer."""
    local = "" if lang == "en" else lang + "/"
    meta = {}
    lines = source.split("\n")
    if lines[0] == "---":
        end = lines.index("---", 1)
        for line in lines[1:end]:
            k, _, v = line.partition(":")
            meta[k.strip()] = v.strip()
        lines = lines[end + 1:]
    faq = faq or meta.get("faq") == "true"

    def inline(text):
        out = []
        for i, part in enumerate(re.split(r"(`[^`]+`)", text)):
            if i % 2:
                out.append(f"<code>{html.escape(part[1:-1])}</code>")
                continue
            keys = []

            def keep(m):
                key, punct = kbd(m.group(1)), html.escape(m.group(2))
                # Punctuation after a key stays on its line.
                keys.append(f'<span class="nw">{key}{punct}</span>' if punct else key)
                return f"\x00{len(keys) - 1}\x00"
            part = re.sub(r"<kbd>(.+?)</kbd>([.,:;!?)]*)", keep, part)
            part = html.escape(part, quote=False)
            part = re.sub(r"\*\*(.+?)\*\*", r"<strong>\1</strong>", part)
            part = re.sub(r"~~(.+?)~~", r"<del>\1</del>", part)
            part = re.sub(r"(?<![\w*])\*(?!\s)(.+?)(?<!\s)\*(?![\w*])", r"<em>\1</em>", part)

            def link(m):
                href = m.group(2)
                if href.startswith("/"):
                    path = href[1:]
                    href = prefix + ("" if path.startswith("privacy/") else local) + path
                return f'<a href="{html.escape(href)}">{m.group(1)}</a>'
            part = re.sub(r"\[([^\]]+)\]\(([^)\s]+)\)", link, part)
            part = re.sub(r"\x00(\d+)\x00", lambda m: keys[int(m.group(1))], part)
            out.append(part)
        return "".join(out)

    html_out, toc, questions = [], [], []
    i = 0
    open_q = False

    def close_q():
        nonlocal open_q
        if open_q:
            html_out.append("</div></details>")
            open_q = False

    def plain(fragment):
        return html.unescape(re.sub(r"<[^>]+>", "", fragment))

    while i < len(lines):
        line = lines[i]
        if not line.strip():
            i += 1
            continue
        if line.startswith("```"):
            lang = line[3:].strip()
            j = i + 1
            while not lines[j].startswith("```"):
                j += 1
            code = html.escape("\n".join(lines[i + 1:j]))
            cls = f' class="language-{lang}"' if lang else ""
            html_out.append(f'<pre dir="ltr"><code{cls}>{code}</code></pre>')
            i = j + 1
            continue
        m = re.match(r"(#{2,4}) (.+?)(?: \{#([\w-]+)\})?$", line)
        if m:
            level, text = len(m.group(1)), m.group(2)
            hid = m.group(3) or slug(inline(text))
            if faq and level == 3:
                close_q()
                questions.append([plain(inline(text)), []])
                html_out.append(f'<details class="q" id="{hid}"><summary><span>{inline(text)}</span></summary><div>')
                open_q = True
            else:
                close_q()
                if level == 2:
                    toc.append((hid, plain(inline(text))))
                html_out.append(f'<h{level} id="{hid}">{inline(text)}'
                                f'<a class="anchor" href="#{hid}" aria-label="{html.escape(anchor)}">#</a></h{level}>')
            i += 1
            continue
        if line.startswith("|"):
            rows = []
            while i < len(lines) and lines[i].startswith("|"):
                # A key may hold "|" (Mac keys|other keys): not a cell border.
                row = re.sub(r"<kbd>.*?</kbd>", lambda m: m.group(0).replace("|", "\x01"), lines[i].strip())
                rows.append([c.strip().replace("\x01", "|") for c in row.strip("|").split("|")])
                i += 1
            head, body = rows[0], [r for r in rows[1:] if not all(re.fullmatch(r":?-+:?", c) for c in r)]
            th = "".join(f'<th scope="col">{inline(c)}</th>' for c in head)
            trs = "".join("<tr>" + "".join(f"<td>{inline(c)}</td>" for c in r) + "</tr>" for r in body)
            html_out.append(f'<div class="tbl"><table><thead><tr>{th}</tr></thead><tbody>{trs}</tbody></table></div>')
            continue
        if line.startswith("> "):
            text = []
            while i < len(lines) and lines[i].startswith(">"):
                text.append(lines[i][1:].strip())
                i += 1
            paras = " ".join(text).split("  ")
            html_out.append('<aside class="note">' + "".join(f"<p>{inline(p)}</p>" for p in paras) + "</aside>")
            if questions:
                questions[-1][1].append(plain(inline(" ".join(text))))
            continue
        if re.match(r"(- |\d+\. )", line):
            block = []
            while i < len(lines) and (re.match(r"\s*(- |\d+\. )", lines[i]) or lines[i].startswith("  ")) and lines[i].strip():
                block.append(lines[i])
                i += 1
            html_out.append(render_list(block, inline))
            if questions:
                questions[-1][1].append(plain(render_list(block, inline)))
            continue
        if line.startswith("<") and not line.startswith("<kbd>"):
            j = i
            while j < len(lines) and lines[j].strip():
                j += 1
            html_out.append("\n".join(lines[i:j]))
            i = j
            continue
        text = []
        while i < len(lines) and lines[i].strip() and not re.match(r"(#{2,4} |```|\||> |- |\d+\. |<(?!kbd>))", lines[i]):
            text.append(lines[i].strip())
            i += 1
        para = inline(" ".join(text))
        html_out.append(f"<p>{para}</p>")
        if questions:
            questions[-1][1].append(plain(para))
    close_q()
    faq_items = [(q, " ".join(a)) for q, a in questions]
    return Page(meta, "\n".join(html_out), toc, faq_items)


def render_list(block, inline):
    """Lines of a list → HTML. An item's lines indented by two spaces may
    hold more text, a sub-list or a fenced code block."""
    ordered = bool(re.match(r"\d+\. ", block[0]))
    items = []
    for line in block:
        if re.match(r"(- |\d+\. )", line):
            items.append([re.sub(r"^(- |\d+\. )", "", line)])
        else:
            items[-1].append(line[2:])
    out = []
    for item in items:
        text, parts, sub = [item[0]], [], []
        lines = item[1:]
        i = 0
        while i < len(lines):
            line = lines[i]
            if line.startswith("```"):
                j = i + 1
                while not lines[j].startswith("```"):
                    j += 1
                lang = line[3:].strip()
                cls = f' class="language-{lang}"' if lang else ""
                parts.append(f'<pre dir="ltr"><code{cls}>{html.escape(chr(10).join(lines[i + 1:j]))}</code></pre>')
                i = j + 1
            elif sub or re.match(r"(- |\d+\. )", line):
                sub.append(line)
                i += 1
            else:
                text.append(line.strip())
                i += 1
        body = inline(" ".join(text)) + "".join(parts)
        if sub:
            body += render_list(sub, inline)
        out.append(f"<li>{body}</li>")
    tag = "ol" if ordered else "ul"
    return f"<{tag}>{''.join(out)}</{tag}>"
