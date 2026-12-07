#!/usr/bin/env python3
"""Google Play through the Play Developer Publishing API: the store listing
in every language, and the bundle on a track. Standard library and openssl
only, so it runs anywhere (CI included).

    store/tools/play.py listing [LANG…]        texts, screenshots, feature graphic, icon
    store/tools/play.py details                contact e-mail, website, default language
    store/tools/play.py upload AAB TRACK [--status draft|completed] [--notes-from-store]
    store/tools/play.py rollout TRACK [CODE]   roll the newest draft (or CODE) out on TRACK
    store/tools/play.py promote FROM TO [CODE] [--notes-from-store]
                                               the newest build on FROM (or CODE) on TO, completed
    store/tools/play.py show                   what Play has now (tracks, languages)

Credentials: a service account's JSON key in PLAY_SERVICE_ACCOUNT_JSON (the
JSON itself, as CI keeps it) or PLAY_SERVICE_ACCOUNT (a path). The service
account must be invited in Play Console → Users and permissions with
release and store presence rights for Washi.

Every command works in one edit and commits it at the end, so a failure
leaves Play as it was; `listing` commits each language on its own, so a long
run that fails keeps the languages it finished (Play drops an open edit when
another edit is opened meanwhile: in Play Console, or by `show` — it starts
the language again then). Images come from store/out/final (tools/frame.py;
PLAY_IMAGES overrides the folder), texts from store/content/<lang>/store.json.
`listing` replaces each language's images, so a rerun does not pile up copies.
"""

import argparse
import base64
import json
import mimetypes
import os
import ssl
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CONTENT = ROOT / "store" / "content"
IMAGES = Path(os.environ.get("PLAY_IMAGES", ROOT / "store" / "out" / "final"))
PACKAGE = "dev.malikov.washi"
API = f"https://androidpublisher.googleapis.com/androidpublisher/v3/applications/{PACKAGE}"
UPLOAD = f"https://androidpublisher.googleapis.com/upload/androidpublisher/v3/applications/{PACKAGE}"
CONTACT_EMAIL = "alex@malikov.tech"
WEBSITE = "https://alexrett.github.io/washi/"

# python.org's Python on macOS has no CA certificates of its own.
_CAFILE = os.environ.get("SSL_CERT_FILE") or ("/etc/ssl/cert.pem" if Path("/etc/ssl/cert.pem").exists() else None)
TLS = ssl.create_default_context(cafile=_CAFILE)

sys.path.insert(0, str(Path(__file__).parent))
from export_texts import PLAY as LOCALES  # noqa: E402  Washi's language → Play locales


def service_account():
    raw = os.environ.get("PLAY_SERVICE_ACCOUNT_JSON")
    if not raw:
        path = os.environ.get("PLAY_SERVICE_ACCOUNT")
        if not path:
            sys.exit("set PLAY_SERVICE_ACCOUNT (path) or PLAY_SERVICE_ACCOUNT_JSON")
        raw = Path(path).expanduser().read_text()
    return json.loads(raw)


def b64url(data: bytes) -> str:
    return base64.urlsafe_b64encode(data).rstrip(b"=").decode()


def access_token(sa) -> str:
    """OAuth token for the service account: an RS256 JWT signed by openssl."""
    now = int(time.time())
    header = b64url(json.dumps({"alg": "RS256", "typ": "JWT"}).encode())
    claims = b64url(json.dumps({
        "iss": sa["client_email"],
        "scope": "https://www.googleapis.com/auth/androidpublisher",
        "aud": sa["token_uri"],
        "iat": now,
        "exp": now + 3600,
    }).encode())
    signing_input = f"{header}.{claims}".encode()
    with tempfile.TemporaryDirectory() as tmp:
        key = Path(tmp) / "key.pem"
        key.touch(mode=0o600)
        key.write_text(sa["private_key"])
        sig = subprocess.run(["openssl", "dgst", "-sha256", "-sign", str(key)],
                             input=signing_input, capture_output=True, check=True).stdout
    jwt = f"{header}.{claims}.{b64url(sig)}"
    body = urllib.parse.urlencode({
        "grant_type": "urn:ietf:params:oauth:grant-type:jwt-bearer", "assertion": jwt,
    }).encode()
    with urllib.request.urlopen(urllib.request.Request(sa["token_uri"], data=body), context=TLS) as r:
        return json.load(r)["access_token"]


class PlayError(Exception):
    pass


class Play:
    def __init__(self):
        self.token = access_token(service_account())
        self.edit = None

    def call(self, method, url, body=None, data=None, content_type=None):
        headers = {"Authorization": f"Bearer {self.token}"}
        if body is not None:
            data = json.dumps(body).encode()
            content_type = "application/json"
        if content_type:
            headers["Content-Type"] = content_type
        for attempt in range(4):
            req = urllib.request.Request(url, data=data, method=method, headers=headers)
            try:
                with urllib.request.urlopen(req, timeout=600, context=TLS) as r:
                    text = r.read()
                return json.loads(text) if text else {}
            except urllib.error.HTTPError as e:
                # Play answers 500/503 now and then; the same call a little later works.
                if e.code in (500, 502, 503, 504) and attempt < 3:
                    time.sleep(5 * 2 ** attempt)
                    continue
                raise PlayError(f"{method} {url.split('?')[0]}: {e.code} {e.read().decode(errors='replace')}")

    def begin(self):
        self.edit = self.call("POST", f"{API}/edits", body={})["id"]

    def e(self, path):
        return f"{API}/edits/{self.edit}/{path}"

    def u(self, path, **query):
        q = urllib.parse.urlencode({"uploadType": "media", **query})
        return f"{UPLOAD}/edits/{self.edit}/{path}?{q}"

    def commit(self):
        self.call("POST", f"{API}/edits/{self.edit}:commit")
        print("committed")

    def put_image(self, locale, kind, path):
        mime = mimetypes.guess_type(path.name)[0]
        self.call("POST", self.u(f"listings/{locale}/{kind}"), data=path.read_bytes(), content_type=mime)


def store_json(lang):
    return json.loads((CONTENT / lang / "store.json").read_text("utf-8"))


def langs(selected):
    all_langs = sorted(p.name for p in CONTENT.iterdir() if (p / "store.json").exists())
    return [lang for lang in all_langs if not selected or lang in selected]


def put_listing(lang, text, phone, tablet, feature, icon):
    """One language's texts and images, in an edit of its own."""
    play = Play()  # a token lasts an hour; a run over every language can take longer
    play.begin()
    for locale in LOCALES[lang]:
        play.call("PUT", play.e(f"listings/{locale}"), body={
            "language": locale,
            "title": text["title"],
            "shortDescription": text["short_description"],
            "fullDescription": text["full_description"],
        })
        for kind, files in (("phoneScreenshots", phone), ("sevenInchScreenshots", tablet),
                            ("tenInchScreenshots", tablet), ("featureGraphic", [feature]),
                            ("icon", [icon])):
            play.call("DELETE", play.e(f"listings/{locale}/{kind}"))
            for f in files[:8]:
                play.put_image(locale, kind, f)
    play.commit()


def cmd_listing(args):
    icon = IMAGES / "play-icon.png"
    for lang in langs(args.langs):
        text = store_json(lang)["play"]
        phone = sorted((IMAGES / "android-phone" / lang).glob("*.jpg"))
        tablet = sorted((IMAGES / "android-tablet" / lang).glob("*.jpg"))
        feature = IMAGES / "play-feature" / f"{lang}.jpg"
        if not (phone and tablet and feature.exists()):
            sys.exit(f"{lang}: images missing in {IMAGES} (run tools/frame.py)")
        for attempt in range(3):
            try:
                put_listing(lang, text, phone, tablet, feature, icon)
                break
            except PlayError as e:
                if "Edit has been deleted" not in str(e) or attempt == 2:
                    raise
                print(f"{lang}: the edit was dropped (another edit opened), again", flush=True)
        print(f"{lang} ({' '.join(LOCALES[lang])}): {len(phone)} phone, {len(tablet)} tablet shots", flush=True)


def cmd_details(_args):
    play = Play()
    play.begin()
    play.call("PATCH", play.e("details"), body={
        "contactEmail": CONTACT_EMAIL, "contactWebsite": WEBSITE, "defaultLanguage": "en-US",
    })
    play.commit()


def store_notes():
    """Release notes from store.json's play.whats_new, every Play locale."""
    notes = []
    for lang in langs(None):
        whats_new = store_json(lang).get("play", {}).get("whats_new")
        if whats_new:
            notes += [{"language": loc, "text": whats_new[:500]} for loc in LOCALES[lang]]
    return notes


def cmd_upload(args):
    play = Play()
    play.begin()
    aab = Path(args.aab)
    bundle = play.call("POST", play.u("bundles"), data=aab.read_bytes(),
                       content_type="application/octet-stream")
    code = bundle["versionCode"]
    print(f"uploaded versionCode {code}")
    release = {"versionCodes": [str(code)], "status": args.status}
    if args.notes_from_store and store_notes():
        release["releaseNotes"] = store_notes()
    play.call("PUT", play.e(f"tracks/{args.track}"), body={"track": args.track, "releases": [release]})
    play.commit()


def cmd_promote(args):
    """Puts a build already on one track (the newest there, or CODE) on
    another as its one completed release: CI uploads to internal testing,
    and the closed test (alpha) gets the same bundle without a new upload."""
    play = Play()
    play.begin()
    releases = play.call("GET", play.e(f"tracks/{args.source}")).get("releases", [])
    if args.code:
        pick = [r for r in releases if args.code in r.get("versionCodes", [])]
    else:
        pick = sorted(releases, key=lambda r: max(int(c) for c in r.get("versionCodes", ["0"])))[-1:]
    if not pick:
        raise PlayError(f"nothing on {args.source}" + (f" with versionCode {args.code}" if args.code else ""))
    release = {k: v for k, v in pick[0].items() if k in ("name", "versionCodes", "releaseNotes")}
    release["status"] = "completed"
    if args.notes_from_store and store_notes():
        release["releaseNotes"] = store_notes()
    play.call("PUT", play.e(f"tracks/{args.target}"), body={"track": args.target, "releases": [release]})
    play.commit()
    print(f"{args.target}: {release['versionCodes']} completed")


def cmd_rollout(args):
    """Rolls a track's draft out: the newest draft (or the given versionCode)
    becomes the track's one completed release, keeping its notes."""
    play = Play()
    play.begin()
    releases = play.call("GET", play.e(f"tracks/{args.track}")).get("releases", [])
    if args.code:
        pick = [r for r in releases if args.code in r.get("versionCodes", [])]
    else:
        pick = sorted((r for r in releases if r.get("status") == "draft"),
                      key=lambda r: max(int(c) for c in r["versionCodes"]))[-1:]
    if not pick:
        raise PlayError(f"no draft on {args.track}" + (f" with versionCode {args.code}" if args.code else ""))
    release = {k: v for k, v in pick[0].items() if k in ("name", "versionCodes", "releaseNotes")}
    release["status"] = "completed"
    play.call("PUT", play.e(f"tracks/{args.track}"), body={"track": args.track, "releases": [release]})
    play.commit()
    print(f"{args.track}: {release['versionCodes']} completed")


def cmd_show(_args):
    play = Play()
    play.begin()
    for t in play.call("GET", play.e("tracks")).get("tracks", []):
        print(t["track"], [(r.get("status"), r.get("versionCodes")) for r in t.get("releases", [])])
    listings = play.call("GET", play.e("listings")).get("listings", [])
    print(len(listings), "languages:", " ".join(sorted(x["language"] for x in listings)))
    print(play.call("GET", play.e("details")))
    play.call("DELETE", f"{API}/edits/{play.edit}")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    p = sub.add_parser("listing")
    p.add_argument("langs", nargs="*")
    p.set_defaults(fn=cmd_listing)
    sub.add_parser("details").set_defaults(fn=cmd_details)
    p = sub.add_parser("upload")
    p.add_argument("aab")
    p.add_argument("track", help="internal, alpha (closed testing), beta (open testing), production")
    p.add_argument("--status", default="completed", choices=["draft", "completed"])
    p.add_argument("--notes-from-store", action="store_true", help="release notes from store.json play.whats_new")
    p.set_defaults(fn=cmd_upload)
    p = sub.add_parser("promote", help="put a build from one track on another (completed)")
    p.add_argument("source", help="the track the build is on, e.g. internal")
    p.add_argument("target", help="the track to put it on, e.g. alpha (closed testing)")
    p.add_argument("code", nargs="?", help="versionCode (default: the newest on the source track)")
    p.add_argument("--notes-from-store", action="store_true", help="release notes from store.json play.whats_new")
    p.set_defaults(fn=cmd_promote)
    p = sub.add_parser("rollout", help="roll a track's draft out (completed)")
    p.add_argument("track")
    p.add_argument("code", nargs="?", help="versionCode (default: the newest draft)")
    p.set_defaults(fn=cmd_rollout)
    sub.add_parser("show").set_defaults(fn=cmd_show)
    args = ap.parse_args()
    try:
        args.fn(args)
    except PlayError as e:
        sys.exit(str(e))


if __name__ == "__main__":
    main()
