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

**Category:** Productivity (secondary: Utilities). **Age rating:** 4+.

**App Privacy:** Data Not Collected. Washi has no accounts, analytics or ads. Notes stay on the device, in the user's own iCloud Drive, or in the Git server the user names.

`PrivacyInfo.xcprivacy` declares the required-reason APIs:
- file timestamps: C617.1;
- system boot time: 35F9.1.

**Privacy policy URL:** required. The text below can be published as a page.

### Texts and screenshots

The listing texts (name, subtitle, promotional text, keywords, description, what's new) and the screenshots, in all 34 of the app's languages, are made from `store/`; see `store/README.md`. The 6.9" iPhone (1320×2868) and 13" iPad (2064×2752) sets come from the iPhone 17 Pro Max and iPad Pro 13-inch simulators.

### App Review notes

> No sign-in is needed. Notes are Markdown files in the app's Documents folder (visible in Files). Settings → Keep Notes switches to iCloud Drive or to a Git repository (HTTPS address plus a personal access token); both are optional.

## Privacy policy (text for the page)

> **Washi for iPhone — Privacy Policy**
>
> Washi does not collect, store or share any personal data. It has no accounts, analytics, advertising or tracking.
>
> Your notes are files on your device. If you choose iCloud Drive, they are stored in your own iCloud account by Apple. If you connect a Git repository, Washi exchanges your notes only with the server you enter, using the access token you provide. The token is kept in the iPhone's Keychain.
>
> When a note links to a picture on the web, Washi downloads that picture to show it, like a browser would.
>
> Questions: <contact address>.
