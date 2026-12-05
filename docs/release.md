# Releasing Washi

One run of the workflow **Build** (`.github/workflows/build.yml`), started on `main`, tags the release, builds every app and ships what can be shipped without a person.

## Steps

1. **Set the version.** It lives in one place, `[workspace.package] version` in `Cargo.toml`. The desktop, iPhone/iPad and Android apps all take it from there; Gradle reads it too. Then refresh `Cargo.lock`, because CI builds with `--locked`:
   ```sh
   cargo +1.100.1 update -w
   ```
2. **Write what's new** for the stores, if the release needs it: `store/` (see `store/README.md`).
3. **Commit and push to `main`.**
   ```sh
   git commit -am "Washi 1.6.0"
   git push origin main
   ```
4. **Start the release on `main`:**
   ```sh
   gh workflow run build.yml -R alexrett/washi -r main -f release=true
   ```
   Or Actions → Build → Run workflow, branch `main`, tick **release**. For a test or pre-release add a suffix: `-f suffix=rc1` makes `v1.6.0-rc1`.

   The run's first job, **Version**, reads the version from `Cargo.toml` and tags the commit it runs on `v<version>` (or `v<version>-<suffix>`) on GitHub. Run `git fetch --tags` to see the tag locally. If that tag already names another commit, the run stops there and builds nothing: bump the version, pick another suffix, or delete the old tag (`git push origin :refs/tags/v1.6.0`). If it already names this commit, for a second try at the same build, the run goes on.
5. **Watch the run:** `gh run watch -R alexrett/washi`, or the Actions tab.

**Why from `main`:** the Rust and Gradle caches are saved only by runs on `main`, and a tag's run can read no other tag's caches. A release started on `main` uses the previous release's caches (about 5 to 10 minutes less per build job), and leaves its own for the next one. A `v*` tag pushed by hand (`git tag v1.6.0 && git push origin v1.6.0`) still releases the same way, but it reads only `main`'s caches and saves none.

## What a release does

| App | Built on | Goes to |
|---|---|---|
| macOS | macos-15 | Signed with the Developer ID, notarized, `Washi.dmg` on the GitHub release |
| Windows x64 | windows-2022 | `Washi-windows-x64.zip` on the release |
| Linux x86_64, aarch64 | ubuntu-22.04, ubuntu-22.04-arm | `Washi-linux-<arch>.tar.gz` on the release |
| iPhone/iPad | macos-26 (Xcode 26) | Signed for the App Store, uploaded to **TestFlight**, then attached to the editable App Store version |
| Android | ubuntu-24.04 | `.aab` to Play **internal testing**; the `.apk` on the release. Without a Play service account, both on the release |
| Mac App Store | — | Not planned for now; the `mas` job is a skipped placeholder |

Files on the release have no version in their names (`Washi.dmg`, `Washi-windows-x64.zip`, `Washi-linux-x86_64.tar.gz`, `Washi-android.apk`), so the site's `releases/latest/download/…` links always fetch the newest. The GitHub release is created as a **draft** (and also marked as a pre-release when the tag has a `-suffix`). If a release for the tag already exists, for example one made by hand with notes, the files are added to it, replacing any with the same name.

**Build numbers** rise by themselves:
- iOS `CFBundleVersion` is the UTC time, `YYYYMMDDHHMM`, the same scheme as builds made on the Mac;
- Android `versionCode` is the version's own code plus the run number (see below).

Only a run started by hand (or a pushed `v*` tag) starts the workflow. A release builds and ships without running the tests: run them by hand before (below). To try the builds without releasing, start it without **release** (Actions → Build → Run workflow, or `gh workflow run build.yml -R alexrett/washi -r <branch>`). Such a run makes no tag and ships nothing: the iOS app is signed but not uploaded, and the Android one is signed with the upload key. It runs the tests too, unless **tests** is off (`-f tests=false`), which saves about an hour of runners. With **tests_only** (`gh workflow run build.yml -R alexrett/washi -r <branch> -f tests_only=true`) it runs only the tests, which is much quicker.

**Caches.** Each build job keeps its Rust dependencies in a cache of 1 to 2 GB (`Swatinem/rust-cache`), and the Android job also keeps Gradle's downloads (`gradle/actions/setup-gradle`), so Maven Central is not asked for every one of them again. GitHub keeps 10 GB of caches per repository and drops the least recently used ones beyond that. So that the release builds' caches fit:
- only runs on `main` save caches; runs on other branches and tags read `main`'s;
- the tests' cache keeps only the downloaded crates, not their builds (about 2 GB each).

`gh cache list -R alexrett/washi` shows what's there. A cache scoped to a tag (`refs/tags/…`) is never read again, so it can be deleted: `gh cache delete <id> -R alexrett/washi`.

## What stays manual

- **GitHub release:** check the draft and publish it. Until then, `releases/latest/download/Washi.dmg` (the link on the site) still serves the previous release.
- **Homebrew:** in `alexrett/homebrew-tap`, `Casks/washi.rb` names the version and the DMG's SHA-256. Bump both:
  ```sh
  curl -sL https://github.com/alexrett/washi/releases/download/v<version>/Washi.dmg | shasum -a 256
  ```
- **Site:** once a store page or a download is live, set its `LIVE` entry in `site/build.py` to `True`. Until then, its button reads "Coming soon".
- **App Store:** CI waits up to 30 minutes for the build to be processed, then, with `store/tools/app_store.py version`, attaches it to the editable App Store version. That version's number is set from `Cargo.toml`, and its copyright is set as well. What's left in App Store Connect → Washi — Markdown Notes:
  1. if the run timed out waiting, attach the build yourself: `store/tools/app_store.py version`;
  2. update "What's New" and the rest of the listing: `store/tools/app_store.py listing`, from the Mac, since the screenshots are not in git;
  3. **Submit for Review**: in App Store Connect, or `store/tools/app_store.py submit`.

  External TestFlight groups also need the build added to them.
- **Google Play, before a release:** every API commit (the CI upload, `play.py rollout`, `play.py listing`) also sends **all pending Play Console changes** for review while managed publishing is off. Submit or discard what is half done in the Console first, or turn on managed publishing (Publishing overview).
- **Google Play:**
  1. In Play Console → Testing → Internal testing, the release arrives as a **draft** while `PLAY_RELEASE_STATUS` is `draft`. Check it and roll it out, there or with `store/tools/play.py rollout internal`.
  2. Once Play accepts completed releases from the API, set the repository variable `PLAY_RELEASE_STATUS` to `completed`, and internal testing gets each build straight away.
  3. Promote to production yourself (Release → Production, or "Promote release"), which sends it to review.

## Secrets

Repository secrets (Settings → Secrets and variables → Actions). Scripts set them straight from files, printing nothing.

| Secret | What | Set by |
|---|---|---|
| `MACOS_CERT_P12`, `MACOS_CERT_PASSWORD` | Developer ID Application, 525W3628D2 | `scripts/github-signing-secrets.sh` |
| `MACOS_NOTARY_KEY`, `WB_NOTARY_KEY_ID`, `WB_NOTARY_ISSUER_ID` | App Store Connect API key VJT852NFGG (App Manager): notarization and the TestFlight upload | `scripts/github-signing-secrets.sh` |
| `IOS_DIST_P12`, `IOS_DIST_P12_PASSWORD`, `IOS_PROFILE` | Apple Distribution, 525W3628D2, and the "Washi App Store" profile, from `~/.washi-signing` | `scripts/github-ios-secrets.sh` |
| `ANDROID_UPLOAD_KEYSTORE_B64`, `ANDROID_UPLOAD_KEYSTORE_PASSWORD` | Play upload key (alias `upload`) | `scripts/github-android-secrets.sh` |
| `PLAY_SERVICE_ACCOUNT_JSON` | Google service account allowed to release to testing tracks | the steps below |

Repository variables: `PLAY_RELEASE_STATUS` (`draft` by default, see above) and `MAS_ENABLED` (leave unset until the Mac App Store lane exists).

**When something expires** (the Apple Distribution certificate and the profile on 2027-12-04), make new files and run the script again.

### Android upload key

Play App Signing holds the app's key; Washi signs with an upload key, `~/.washi-signing/android/upload.jks`. Its password is in the macOS Keychain, item `washi-android-upload`.

`scripts/github-android-secrets.sh` puts it into the repository's secrets. CI decodes it and passes it to `scripts/android.sh --release` through the environment variables `crates/android/app/build.gradle.kts` reads. On the Mac the script finds the key by itself:

```sh
scripts/android.sh --release   # target/android/Washi.aab and Washi-release.apk
```

The APK on the GitHub release is signed with the upload key, and Play re-signs its own copy with the app key. So an APK from GitHub and the app from Play can't update each other.

**versionCode** is `(major·10000 + minor·100 + patch)·1000`, so 1.5.2 is 10502000. CI adds its run number modulo 1000, so each build of a version can go to Play.

### Play service account (one time)

1. In [Google Cloud Console](https://console.cloud.google.com/), set things up for the API:
   1. Pick or create a project.
   2. Go to APIs & Services → Library and **enable "Google Play Android Developer API"**.
   3. Go to IAM & Admin → Service accounts → **Create service account** (e.g. `washi-ci`). It needs no Cloud roles.
   4. Open the account → Keys → **Add key → JSON**. A file downloads; it is the only copy.
2. In [Play Console](https://play.google.com/console/), give that account access to the app:
   1. Go to Users and permissions → **Invite new users**.
   2. Enter the service account's e-mail (`…@….iam.gserviceaccount.com`).
   3. Under App permissions, add Washi with **"Release apps to testing tracks"**. Add "Release to production…" only if CI should ever do that.
   4. Invite. It takes effect at once, though Google sometimes needs up to a day.
3. Put the key into the repository and delete the file:
   ```sh
   gh secret set PLAY_SERVICE_ACCOUNT_JSON -R alexrett/washi < ~/Downloads/<key>.json
   rm ~/Downloads/<key>.json
   ```

Play takes uploads through the API only for an app that already has a build. The **first** `.aab` has to be uploaded by hand in Play Console, for example the one CI attaches to the release. CI uploads with `store/tools/play.py upload <aab> internal --status draft`.

## Mac App Store

Not planned for now; the reasons and what a Mac App Store build would take are in `docs/mac-app-store.md`. The Mac ships as the Developer ID DMG and through Homebrew. The `mas` job in `build.yml` only keeps the lane's place; it runs only when the repository variable `MAS_ENABLED` is `true`, and then fails on purpose until the lane is written.

## A test run

A release with a suffix (`-f release=true -f suffix=ci1`, making `v1.5.2-ci1`) goes through everything for real:
- **GitHub:** a draft pre-release;
- **TestFlight:** a build;
- **Play:** a draft on internal testing.

Before one, check Play Console for pending changes (see "Google Play, before a release"): the Play upload commits them for review too. Afterwards delete the tag and the draft:

```sh
gh release delete v1.5.2-ci1 -R alexrett/washi --cleanup-tag
```

The TestFlight build stays; it can be expired in App Store Connect.
