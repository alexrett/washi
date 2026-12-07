#!/usr/bin/env python3
"""The App Store listing of Washi for iPhone and iPad, through the App Store
Connect API. Standard library and openssl only, so it runs anywhere (CI
included).

    store/tools/app_store.py version [VERSION] [--build NUMBER] [--wait MINUTES]
        the editable version (made if every version is in review or out):
        its number (default: Cargo.toml's), copyright and build (default:
        the newest valid build of that version); --wait gives a fresh
        upload time to finish processing
    store/tools/app_store.py listing [LANG…]
        texts and screenshots in every store language
    store/tools/app_store.py details
        categories, age rating, content rights, App Review notes and contact
    store/tools/app_store.py show
        what App Store Connect has now
    store/tools/app_store.py submit
        sends the editable version, with its build, to App Review

Credentials: ASC_KEY_ID, ASC_ISSUER_ID and the .p8 key in ASC_KEY_PATH (a
path) or ASC_KEY (the key itself, as CI keeps it). The key needs the App
Manager role. See docs/releasing.md.

Texts come from store/content/<lang>/store.json, screenshots from
store/out/final/{ios-phone,ios-tablet,ios-duo-inner,ios-duo-outer}/<lang>/
(tools/frame.py; APP_STORE_IMAGES overrides the folder). `listing`
replaces a set of screenshots only when its files differ, so a rerun
uploads nothing new.

Only `submit` sends the version to review, and only when asked to. App Privacy ("Data Not Collected") has no API and is answered there
once.
"""

import argparse
import base64
import hashlib
import json
import os
import re
import ssl
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.request
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CONTENT = ROOT / "store" / "content"
IMAGES = Path(os.environ.get("APP_STORE_IMAGES", ROOT / "store" / "out" / "final"))
API = "https://api.appstoreconnect.apple.com"
APP_ID = "6842877409"
COPYRIGHT_HOLDER = "Alex Malikov"
SUPPORT_URL = "https://github.com/alexrett/washi/issues"
MARKETING_URL = "https://alexrett.github.io/washi/"
PRIVACY_URL = "https://alexrett.github.io/washi/privacy/"
# App Review's contact. The phone number stays out of git: ASC_REVIEW_PHONE,
# or what App Store Connect already has.
REVIEW_CONTACT = {"contactFirstName": "Aleksei", "contactLastName": "Malikov",
                  "contactEmail": "alex@malikov.tech"}
REVIEW_NOTES = """Washi is a Markdown notes editor. No sign-in or account is needed, and nothing is unlocked by an account.

How to try it:
1. Launch the app. The note list opens with a welcome note; tap it to edit. Formatting (headings, lists, tables, math, code) renders as you type.
2. Tap + to make a new note or folder. Notes are plain .md files in the app's Documents folder, visible in the Files app (On My iPhone/iPad > Washi).
3. Settings > Keep Notes is optional: it switches storage to iCloud Drive, or to a Git repository (HTTPS address plus a personal access token, SSH, or Sign in with GitHub via GitHub's device code page). The app works fully without it.

On iPad the note list stays beside the note; keyboard shortcuts work with a hardware keyboard.

Privacy: the app collects no data, has no analytics, ads or third-party SDKs. Network use is only Git sync with the server the user enters, and loading web pictures a note links to."""
# Screenshot set → the folders frame.py writes its cards to, taken in turn
# up to the 10 a set holds. APP_IPHONE_67 takes the 6.9" size (1320×2868),
# APP_IPAD_PRO_3GEN_129 the 13" one (2064×2752). APP_IPHONE_DUO takes both
# of the iPhone Duo's screens: the inner one open (2853×2007), the outer one
# closed (1398×2034). Any Duo shots put the "made for iPhone Duo" badge on
# the product page.
SHOTS = {"APP_IPHONE_67": ["ios-phone"], "APP_IPAD_PRO_3GEN_129": ["ios-tablet"],
         "APP_IPHONE_DUO": ["ios-duo-inner", "ios-duo-outer"]}
SET_MAX = 10
# Age rating questionnaire: Washi has none of it.
AGE_NONE = ["alcoholTobaccoOrDrugUseOrReferences", "contests", "gamblingSimulated",
            "gunsOrOtherWeapons", "horrorOrFearThemes", "matureOrSuggestiveThemes",
            "medicalOrTreatmentInformation", "profanityOrCrudeHumor",
            "sexualContentGraphicAndNudity", "sexualContentOrNudity", "violenceCartoonOrFantasy",
            "violenceRealistic", "violenceRealisticProlongedGraphicOrSadistic"]
AGE_FALSE = ["advertising", "ageAssurance", "gambling", "healthOrWellnessTopics", "lootBox",
             "messagingAndChat", "parentalControls", "unrestrictedWebAccess",
             "userGeneratedContent"]

# python.org's Python on macOS has no CA certificates of its own.
_CAFILE = os.environ.get("SSL_CERT_FILE") or ("/etc/ssl/cert.pem" if Path("/etc/ssl/cert.pem").exists() else None)
TLS = ssl.create_default_context(cafile=_CAFILE)

sys.path.insert(0, str(Path(__file__).parent))
from export_texts import APP_STORE as LOCALES  # noqa: E402  Washi's language → App Store locales


# --- API ---------------------------------------------------------------------

def b64url(data: bytes) -> str:
    return base64.urlsafe_b64encode(data).rstrip(b"=").decode()


def der_to_raw(der: bytes) -> bytes:
    """openssl's ECDSA signature (DER) as JWT's r‖s, 32 bytes each."""
    def integer(i):
        assert der[i] == 2
        n = der[i + 1]
        return der[i + 2:i + 2 + n].lstrip(b"\0").rjust(32, b"\0"), i + 2 + n
    i = 2 if der[1] < 0x80 else 3
    r, i = integer(i)
    s, _ = integer(i)
    return r + s


class Api:
    def __init__(self):
        self.key_id = os.environ.get("ASC_KEY_ID") or sys.exit("set ASC_KEY_ID")
        self.issuer = os.environ.get("ASC_ISSUER_ID") or sys.exit("set ASC_ISSUER_ID")
        key = os.environ.get("ASC_KEY")
        if not key:
            path = os.environ.get("ASC_KEY_PATH") or sys.exit("set ASC_KEY_PATH or ASC_KEY")
            key = Path(path).expanduser().read_text()
        fd, self.key_file = tempfile.mkstemp(suffix=".p8")
        os.write(fd, key.encode())
        os.close(fd)
        self.token, self.expires = None, 0

    def __del__(self):
        try:
            os.unlink(self.key_file)
        except OSError:
            pass

    def jwt(self):
        if time.time() > self.expires - 60:
            self.expires = int(time.time()) + 1100
            head = b64url(json.dumps({"alg": "ES256", "kid": self.key_id, "typ": "JWT"}).encode())
            body = b64url(json.dumps({"iss": self.issuer, "exp": self.expires,
                                      "aud": "appstoreconnect-v1"}).encode())
            der = subprocess.run(["openssl", "dgst", "-sha256", "-sign", self.key_file],
                                 input=f"{head}.{body}".encode(), capture_output=True,
                                 check=True).stdout
            self.token = f"{head}.{body}.{b64url(der_to_raw(der))}"
        return self.token

    def call(self, method, path, body=None, query=""):
        url = path if path.startswith("http") else f"{API}{path}{query}"
        data = json.dumps(body).encode() if body is not None else None
        for attempt in range(5):
            req = urllib.request.Request(url, data=data, method=method, headers={
                "Authorization": f"Bearer {self.jwt()}", "Content-Type": "application/json"})
            try:
                with urllib.request.urlopen(req, timeout=120, context=TLS) as r:
                    text = r.read()
                    return json.loads(text) if text else None
            except urllib.error.HTTPError as e:
                if e.code == 429 or e.code >= 500:
                    time.sleep(3 * (attempt + 1))
                    continue
                raise SystemExit(f"{method} {path}: {e.code} {e.read().decode()[:1500]}")
            except OSError:
                # A timeout or dropped connection: a read or a PATCH is safe
                # to repeat, a POST or DELETE might have gone through.
                if method not in ("GET", "PATCH"):
                    raise
                time.sleep(3 * (attempt + 1))
        raise SystemExit(f"{method} {path}: App Store Connect keeps failing")

    def get(self, path, query=""):
        return self.call("GET", path, query=query)

    def all(self, path, query=""):
        out, page = [], self.get(path, query)
        while True:
            out += page["data"]
            nxt = page.get("links", {}).get("next")
            if not nxt:
                return out
            page = self.call("GET", nxt)

    def patch(self, kind, id_, attributes=None, relationships=None):
        data = {"type": kind, "id": id_}
        if attributes:
            data["attributes"] = attributes
        if relationships:
            data["relationships"] = relationships
        return self.call("PATCH", f"/v1/{kind}/{id_}", {"data": data})

    def create(self, kind, attributes, relationships):
        return self.call("POST", f"/v1/{kind}", {"data": {
            "type": kind, "attributes": attributes, "relationships": relationships}})["data"]


def rel(kind, id_):
    return {"data": {"type": kind, "id": id_}}


# --- what is being edited ----------------------------------------------------

def editable_version(api, make=None):
    """The iOS version that can still change (not yet sent for review). With
    `make` (a version number) and none editable, a new version by that
    number: App Store Connect fills it with the live version's texts and
    screenshots. It is released as soon as App Review approves it, like the
    versions before it."""
    for v in api.all(f"/v1/apps/{APP_ID}/appStoreVersions", "?filter[platform]=IOS"):
        if v["attributes"]["appVersionState"] in ("PREPARE_FOR_SUBMISSION", "DEVELOPER_REJECTED",
                                                   "REJECTED", "METADATA_REJECTED"):
            return v
    if make:
        v = api.create("appStoreVersions", {"platform": "IOS", "versionString": make,
                                            "releaseType": "AFTER_APPROVAL"},
                       {"app": rel("apps", APP_ID)})
        print(f"made App Store version {make}")
        return v
    sys.exit("no editable iOS version: make one with `version`")


def editable_info(api):
    for info in api.all(f"/v1/apps/{APP_ID}/appInfos"):
        if info["attributes"]["state"] != "READY_FOR_DISTRIBUTION":
            return info
    return api.all(f"/v1/apps/{APP_ID}/appInfos")[0]


def released(api):
    """Whether an earlier version is out: only then may "What's New" be set."""
    return any(v["attributes"]["appStoreState"] in ("READY_FOR_SALE", "REMOVED_FROM_SALE",
                                                    "DEVELOPER_REMOVED_FROM_SALE")
               for v in api.all(f"/v1/apps/{APP_ID}/appStoreVersions"))


def store_texts():
    """App Store locale → (Washi language, the app_store texts)."""
    out = {}
    for folder in sorted(CONTENT.iterdir()):
        if (folder / "store.json").exists():
            texts = json.loads((folder / "store.json").read_text())["app_store"]
            for locale in LOCALES[folder.name]:
                out[locale] = (folder.name, texts)
    return out


# --- commands ----------------------------------------------------------------

def cmd_version(api, args):
    number = args.version or re.search(r'^version = "(.+)"', (ROOT / "Cargo.toml").read_text(),
                                       re.M).group(1)
    v = editable_version(api, make=number)
    api.patch("appStoreVersions", v["id"], {
        "versionString": number, "copyright": f"{time.gmtime().tm_year} {COPYRIGHT_HOLDER}"})
    query = (f"?filter[app]={APP_ID}&filter[preReleaseVersion.version]={number}"
             f"&filter[processingState]=VALID&sort=-uploadedDate&limit=50")
    deadline = time.time() + 60 * args.wait
    while True:
        builds = api.get("/v1/builds", query)["data"]
        if args.build:
            builds = [b for b in builds if b["attributes"]["version"] == args.build]
        builds = [b for b in builds if not b["attributes"]["expired"]]
        if builds or time.time() > deadline:
            break
        time.sleep(30)  # App Store Connect is still processing the upload
    if not builds:
        sys.exit(f"no valid build of {number}" + (f" numbered {args.build}" if args.build else ""))
    build = builds[0]
    api.call("PATCH", f"/v1/appStoreVersions/{v['id']}/relationships/build",
             {"data": {"type": "builds", "id": build["id"]}})
    print(f"version {number}, build {build['attributes']['version']}")


def cmd_listing(api, args):
    v = editable_version(api)
    info = editable_info(api)
    texts = store_texts()
    if args.langs:
        texts = {loc: t for loc, t in texts.items() if t[0] in args.langs or loc in args.langs}
    whats_new = released(api)
    # App info first: making its localization also makes the version's.
    have = {l["attributes"]["locale"]: l["id"]
            for l in api.all(f"/v1/appInfos/{info['id']}/appInfoLocalizations")}
    for locale, (_, t) in texts.items():
        attrs = {"name": t["name"], "subtitle": t["subtitle"], "privacyPolicyUrl": PRIVACY_URL}
        if locale in have:
            api.patch("appInfoLocalizations", have[locale], attrs)
        else:
            api.create("appInfoLocalizations", {"locale": locale, **attrs},
                       {"appInfo": rel("appInfos", info["id"])})
    have = {l["attributes"]["locale"]: l
            for l in api.all(f"/v1/appStoreVersions/{v['id']}/appStoreVersionLocalizations")}
    for locale, (_, t) in texts.items():
        attrs = {"description": t["description"], "keywords": t["keywords"],
                 "promotionalText": t["promotional_text"], "supportUrl": SUPPORT_URL,
                 "marketingUrl": MARKETING_URL}
        if whats_new:
            attrs["whatsNew"] = t["whats_new"]
        if locale in have:
            api.patch("appStoreVersionLocalizations", have[locale]["id"], attrs)
        else:
            have[locale] = api.create("appStoreVersionLocalizations", {"locale": locale, **attrs},
                                      {"appStoreVersion": rel("appStoreVersions", v["id"])})
    print(f"texts: {len(texts)} locales" + ("" if whats_new else " (no What's New on a first version)"))

    def shots(locale):
        loc, lang = have[locale], texts[locale][0]
        sets = {s["attributes"]["screenshotDisplayType"]: s["id"] for s in
                api.all(f"/v1/appStoreVersionLocalizations/{loc['id']}/appScreenshotSets")}
        done = []
        for display, folders in SHOTS.items():
            files = [f for folder in folders for f in sorted((IMAGES / folder / lang).glob("*.jpg"))]
            files = files[:SET_MAX]
            if not files:
                done.append(f"{display}: no shots in {IMAGES / folders[0] / lang}")
                continue
            if display not in sets:
                sets[display] = api.create("appScreenshotSets", {"screenshotDisplayType": display}, {
                    "appStoreVersionLocalization": rel("appStoreVersionLocalizations", loc["id"])})["id"]
            old = api.all(f"/v1/appScreenshotSets/{sets[display]}/appScreenshots")
            sums = [hashlib.md5(f.read_bytes()).hexdigest() for f in files]
            if [o["attributes"]["sourceFileChecksum"] for o in old] == sums and all(
                    o["attributes"]["assetDeliveryState"]["state"] == "COMPLETE" for o in old):
                done.append(f"{display}: unchanged")
                continue
            for o in old:
                api.call("DELETE", f"/v1/appScreenshots/{o['id']}")
            for f in files:
                upload(api, sets[display], f)
            done.append(f"{display}: {len(files)}")
        return f"{locale}: " + ", ".join(done)

    with ThreadPoolExecutor(6) as pool:
        for line in pool.map(shots, texts):
            print(line, flush=True)


def upload(api, set_id, path):
    data = path.read_bytes()
    shot = api.create("appScreenshots", {"fileName": path.name, "fileSize": len(data)},
                      {"appScreenshotSet": rel("appScreenshotSets", set_id)})
    for op in shot["attributes"]["uploadOperations"]:
        chunk = data[op["offset"]:op["offset"] + op["length"]]
        headers = {h["name"]: h["value"] for h in op["requestHeaders"]}
        for attempt in range(4):
            try:
                urllib.request.urlopen(urllib.request.Request(
                    op["url"], data=chunk, method=op["method"], headers=headers), timeout=300, context=TLS)
                break
            except OSError:  # URLError, or a timeout while reading the answer
                if attempt == 3:
                    raise
                time.sleep(3)
    api.patch("appScreenshots", shot["id"], {
        "uploaded": True, "sourceFileChecksum": hashlib.md5(data).hexdigest()})


def cmd_details(api, args):
    v = editable_version(api)
    info = editable_info(api)
    api.patch("appInfos", info["id"], relationships={
        "primaryCategory": rel("appCategories", "PRODUCTIVITY"),
        "secondaryCategory": rel("appCategories", "UTILITIES")})
    api.patch("ageRatingDeclarations", info["id"],
              {**{k: "NONE" for k in AGE_NONE}, **{k: False for k in AGE_FALSE}})
    api.patch("apps", APP_ID, {"contentRightsDeclaration": "DOES_NOT_USE_THIRD_PARTY_CONTENT"})
    review = {**REVIEW_CONTACT, "demoAccountRequired": False, "notes": REVIEW_NOTES}
    if os.environ.get("ASC_REVIEW_PHONE"):
        review["contactPhone"] = os.environ["ASC_REVIEW_PHONE"]
    current = api.get(f"/v1/appStoreVersions/{v['id']}/appStoreReviewDetail")["data"]
    if current:
        api.patch("appStoreReviewDetails", current["id"], review)
    else:
        if "contactPhone" not in review:
            sys.exit("set ASC_REVIEW_PHONE: App Review needs a phone number")
        api.create("appStoreReviewDetails", review,
                   {"appStoreVersion": rel("appStoreVersions", v["id"])})
    rating = api.get(f"/v1/appInfos/{info['id']}")["data"]["attributes"]["appStoreAgeRating"]
    print(f"categories, age rating ({rating}), content rights and App Review details set")


def cmd_show(api, args):
    app = api.get(f"/v1/apps/{APP_ID}")["data"]["attributes"]
    print(f"{app['name']} ({app['bundleId']})")
    for v in api.all(f"/v1/apps/{APP_ID}/appStoreVersions"):
        a = v["attributes"]
        build = api.get(f"/v1/appStoreVersions/{v['id']}/build")["data"]
        locs = api.all(f"/v1/appStoreVersions/{v['id']}/appStoreVersionLocalizations")
        print(f"  {a['platform']} {a['versionString']}: {a['appStoreState']}, "
              f"build {build['attributes']['version'] if build else '—'}, {len(locs)} locales")


def cmd_submit(api, args):
    """Sends the editable iOS version to App Review: a review submission
    (an open one is reused) with that version as its item."""
    versions = [v for v in api.all(f"/v1/apps/{APP_ID}/appStoreVersions")
                if v["attributes"]["platform"] == "IOS"
                and v["attributes"]["appStoreState"] in ("PREPARE_FOR_SUBMISSION", "DEVELOPER_REJECTED", "REJECTED", "METADATA_REJECTED")]
    if not versions:
        sys.exit("no editable iOS version to submit")
    version = versions[0]
    build = api.get(f"/v1/appStoreVersions/{version['id']}/build")["data"]
    if not build:
        sys.exit(f"version {version['attributes']['versionString']} has no build: run `version` first")
    open_ones = api.all(f"/v1/apps/{APP_ID}/reviewSubmissions",
                        "?filter[platform]=IOS&filter[state]=READY_FOR_REVIEW")
    if open_ones:
        sub_id = open_ones[0]["id"]
    else:
        sub_id = api.call("POST", "/v1/reviewSubmissions", {"data": {
            "type": "reviewSubmissions", "attributes": {"platform": "IOS"},
            "relationships": {"app": {"data": {"type": "apps", "id": APP_ID}}}}})["data"]["id"]
    items = api.all(f"/v1/reviewSubmissions/{sub_id}/items")
    if not items:
        api.call("POST", "/v1/reviewSubmissionItems", {"data": {
            "type": "reviewSubmissionItems",
            "relationships": {
                "reviewSubmission": {"data": {"type": "reviewSubmissions", "id": sub_id}},
                "appStoreVersion": {"data": {"type": "appStoreVersions", "id": version["id"]}}}}})
    state = api.call("PATCH", f"/v1/reviewSubmissions/{sub_id}", {"data": {
        "type": "reviewSubmissions", "id": sub_id,
        "attributes": {"submitted": True}}})["data"]["attributes"]["state"]
    print(f"{version['attributes']['versionString']} (build {build['attributes']['version']}): {state}")


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    sub = ap.add_subparsers(dest="cmd", required=True)
    p = sub.add_parser("version")
    p.add_argument("version", nargs="?")
    p.add_argument("--build")
    p.add_argument("--wait", type=int, default=0, metavar="MINUTES",
                   help="wait this long for the build to finish processing")
    p = sub.add_parser("listing")
    p.add_argument("langs", nargs="*")
    sub.add_parser("details")
    sub.add_parser("show")
    sub.add_parser("submit")
    args = ap.parse_args()
    api = Api()
    {"version": cmd_version, "listing": cmd_listing, "details": cmd_details,
     "show": cmd_show, "submit": cmd_submit}[args.cmd](api, args)


if __name__ == "__main__":
    main()
