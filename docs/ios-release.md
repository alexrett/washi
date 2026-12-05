# Washi for iPhone: TestFlight and the App Store

The app is `crates/mobile`, bundle id `dev.malikov.washi.mobile`. The version comes from `[workspace.package]` in `Cargo.toml`; the build number is the UTC time of the build.

## Apple account setup (done 2026-12-04)

Washi is published under the team **Alex Malikov (525W3628D2)**. In App Store Connect, pick that team in the account menu; the same Apple ID also sees another team.

- **Certificate:** Apple Distribution: Alex Malikov (525W3628D2), valid until 2027-12-04. The key was made on this Mac.
- **iCloud container:** `iCloud.dev.malikov.washi` ("Washi Notes").
- **App ID:** `dev.malikov.washi.mobile` ("Washi for iPhone"), with iCloud and the container assigned.
- **Profile:** "Washi App Store" (App Store), valid until 2027-12-04.
- **App Store Connect app:** "Washi — Markdown Notes", SKU `washi-ios`. "Washi" alone was taken.
- **API key:** the team's existing App Manager key (`ASC_KEY_ID` below).

Outside the repository, in `~/.washi-signing` (mode 700):
- the key and certificate (`distribution.key`, `.cer`);
- the profile (`Washi_AppStore.mobileprovision`);
- `washi-signing.keychain-db`, a keychain holding only the signing identity, and its password (`keychain-password`). It lets `codesign` sign without asking for the login password. Keep the identity out of the login keychain: a second copy there makes `codesign` stop at a password dialog.

When the certificate or profile expires, make new ones in the same places and replace the files.

## Every build

A pushed `v*` tag does this in CI and uploads to TestFlight (`docs/release.md`). By hand, on this Mac:

```sh
export WASHI_IOS_IDENTITY="Apple Distribution: Alex Malikov (525W3628D2)"
export WASHI_IOS_PROFILE=~/.washi-signing/Washi_AppStore.mobileprovision
export WASHI_IOS_KEYCHAIN=~/.washi-signing/washi-signing.keychain-db
export WASHI_IOS_KEYCHAIN_PASSWORD_FILE=~/.washi-signing/keychain-password
export ASC_KEY_ID=VJT852NFGG ASC_ISSUER_ID=32f440e7-df9a-42e3-941c-76aeed2a2569
export ASC_KEY_PATH=~/Downloads/AuthKey_VJT852NFGG.p8
scripts/ios-device.sh --validate   # build, sign, check with App Store Connect
scripts/ios-device.sh --upload     # the same, then upload to TestFlight
```

The script refuses a profile that:
- is for another bundle id, or
- has no iCloud.

The build shows up in TestFlight after processing, which takes 5–30 minutes. Export compliance is answered in `Info.plist` (`ITSAppUsesNonExemptEncryption` = NO; only the system's HTTPS is used), so testers can install right away.

## Store listing

Everything in the listing except App Privacy is set by `store/tools/app_store.py` with the same `ASC_*` variables as above (use `/usr/bin/python3` if your Python has no CA certificates):

```sh
store/tools/app_store.py version          # version number from Cargo.toml, newest valid build of it
store/tools/app_store.py listing          # texts and screenshots, 39 store locales
store/tools/app_store.py details          # categories, age rating, content rights, App Review
store/tools/app_store.py show
```

`details` needs `ASC_REVIEW_PHONE` the first time (App Review's contact phone; it is kept out of git).

What it sets, and what was set by hand once (2026-12-05):

- **Category:** Productivity (secondary: Utilities). **Age rating:** 4+ (every answer "none").
- **Price:** free. **Availability:** every country except mainland China, which needs an ICP filing number; new countries are added automatically.
- **Content rights:** no third-party content.
- **Export compliance:** answered by the build (`ITSAppUsesNonExemptEncryption` = NO; only the system's HTTPS is used).
- **App Privacy:** Data Not Collected. Washi has no accounts, analytics or ads. Notes stay on the device, in the user's own iCloud Drive, or in the Git server the user names. There is no API for this; it is answered in App Store Connect → App Privacy.
- **Privacy policy:** https://alexrett.github.io/washi/privacy/ (`site/privacy.html`). **Support:** GitHub issues. **Marketing:** the landing page.
- **App Review notes:** no sign-in needed; how to try the editor, the Files folder and the optional sync. The text is in `app_store.py`.
- "What's New" is left out on the first version (the API refuses it there) and is sent from the next one on.

`PrivacyInfo.xcprivacy` declares the required-reason APIs:
- file timestamps: C617.1;
- system boot time: 35F9.1.

### Texts and screenshots

The listing texts (name, subtitle, promotional text, keywords, description, what's new) and the screenshots, in all 34 of the app's languages, are made from `store/`; see `store/README.md`. The 6.9" iPhone (1320×2868) and 13" iPad (2064×2752) sets come from the iPhone 17 Pro Max and iPad Pro 13-inch simulators.
