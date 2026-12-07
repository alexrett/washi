# Releasing

A release is one run of the **Build** workflow
(`.github/workflows/build.yml`), started on `main`. It tags the commit,
builds every app, publishes the desktop files and the Android APK to a
draft GitHub release, and uploads the mobile apps to TestFlight and Google
Play testing.

## Steps

1. **Set the version** in `[workspace.package] version` in `Cargo.toml`. All
   apps take it from there, Gradle included. Refresh `Cargo.lock`, because
   CI builds with `--locked`:

   ```sh
   cargo update -w
   ```

2. **Update the store texts** in `store/content/<lang>/store.json` if the
   release needs a new "What's new" (see [Store listings](store-listings.md)).

3. **Run the tests** (see [Building](building.md#tests)), commit on a branch,
   open a pull request and merge it. `main` takes changes only through pull
   requests, and only signed commits (see [Repository rules](#repository-rules)).

4. **Start the release:**

   ```sh
   gh workflow run build.yml -R alexrett/washi -r main -f release=true
   ```

   Or Actions → Build → Run workflow on `main` with **release** ticked. Add
   `-f suffix=rc1` for a pre-release tagged `v<version>-rc1`.
   Add `-f app_store=false` to leave the iOS build out of TestFlight and
   App Store Connect, for example while a version is in review.
   Add `-f desktop_only=true` to release only macOS, Windows and Linux:
   iOS and Android are not built, nothing goes to the stores, and the
   GitHub release has no APK.

5. **Watch it** with `gh run watch -R alexrett/washi`.

Nothing is published unless every build passes. The uploads to TestFlight
and Google Play and the GitHub release are separate jobs that wait for all
six builds (macOS, Windows, Linux x86_64 and aarch64, iOS, Android); if
any of them fails, nothing goes to the stores or to GitHub. Fix the cause
and start the release again on the same commit: the tag is reused.

The first job tags the commit `v<version>`. If that tag already points to
another commit, the run stops without building: bump the version, use a
suffix, or delete the old tag (only an admin can, and only while its
release is unpublished). A release run does not run the tests.

Releases start on `main` because only runs on `main` save the Rust and
Gradle caches. A release from `main` reuses the previous release's caches,
which saves 5 to 10 minutes per build job. Pushing a `v*` tag by hand also
releases, but it saves no caches.

## What a release builds

| App | Runner | Result |
|---|---|---|
| macOS | macos-15 | Signed with Developer ID, notarized: `Washi.dmg` |
| Windows x64 | windows-2022 | `Washi-windows-x64.msi` and `.zip`; the Microsoft Store package as the run's `msstore-…` artifact ([Microsoft Store](msstore.md)) |
| Linux x86_64, aarch64 | ubuntu-22.04, ubuntu-22.04-arm | `Washi-linux-<arch>.deb`, `.rpm` and `.tar.gz` |
| iPhone, iPad | xcode-27 (Xcode 27.2, iOS 27.2 SDK) | Uploaded to TestFlight and attached to the App Store version being prepared (made if there is none) |
| Android | ubuntu-24.04 | `.aab` to Google Play internal testing; `Washi-android.apk` |

Each desktop package is installed and started on a clean runner before it
is published. Release files have no version in their names, so the website's
`releases/latest/download/…` links always get the newest release. The
GitHub release is created as a draft. Once published it is immutable: its
files and its tag can no longer change, so a fix needs a new version.

Every release file gets a build provenance attestation, a signed record of
the commit and run that built it:

```sh
gh attestation verify Washi.dmg -R alexrett/washi
```

iOS build numbers are the UTC time (`YYYYMMDDHHMM`). The Android
`versionCode` is `(major·10000 + minor·100 + patch)·1000` plus the CI run
number modulo 1000.

## Test builds

Run the workflow without **release** to build without publishing. Such a
run creates no tag and uploads nothing; it runs the tests unless
`-f tests=false` is given. `-f tests_only=true` runs only the tests.
`-f windows_only=true` builds only the Windows app and runs its installer
test (screenshots of each setup window are in the run's
`screenshot-windows-x64` artifact).

```sh
gh workflow run build.yml -R alexrett/washi -r <branch>
```

## After the run

- **GitHub:** review the draft release and publish it.
- **Homebrew:** in `alexrett/homebrew-tap`, update the version and SHA-256 in
  `Casks/washi.rb`:

  ```sh
  curl -sL https://github.com/alexrett/washi/releases/download/v<version>/Washi.dmg | shasum -a 256
  ```

- **winget:** submit the new version to `microsoft/winget-pkgs` (see
  [winget](#winget)).
- **Website:** when a store page goes live, set its entry in `LIVE` in
  `site/build.py` to `True`.
- **App Store:** update the listing with `store/tools/app_store.py listing`,
  then submit for review in App Store Connect or with
  `store/tools/app_store.py submit`.
- **Google Play:** roll out the internal testing draft (in Play Console, or
  `store/tools/play.py rollout internal`), then promote it to production in
  Play Console.
- **Microsoft Store:** download the run's `msstore-Washi-<version>-windows-x64`
  artifact and submit the `.msix` in Partner Center (see
  [Microsoft Store](msstore.md#submitting)).

> [!WARNING]
> While managed publishing is off in Play Console, every API commit (the CI
> upload, `play.py rollout`, `play.py listing`) also sends all pending
> Console changes for review. Submit or discard unfinished Console changes
> before a release, or turn managed publishing on.

## winget

For the Windows Package Manager, Washi is the package `AlexMalikov.Washi`.
Its manifests go to the community repository, `microsoft/winget-pkgs`; a
version merged there installs with:

```powershell
winget install AlexMalikov.Washi
```

winget checks the MSI's SHA-256 and does not mark the file as downloaded
from the internet, so SmartScreen does not stop the unsigned installer.
The UAC prompt still names an unknown publisher until the MSI is signed.

`packaging/winget/` holds the manifests of the newest release (version,
installer and en-US locale; schema 1.28.0). In `winget-pkgs` they live in
`manifests/a/AlexMalikov/Washi/<version>/`. The installer points to the
versioned release URL,
`https://github.com/alexrett/washi/releases/download/v<version>/Washi-windows-x64.msi`,
not to `releases/latest`, because winget checks the hash. Publish the draft
GitHub release before submitting: a draft's URL does not download.

For each release, update in all three files `PackageVersion`, and in the
installer manifest:

- `InstallerUrl`: the new tag.
- `InstallerSha256`: the MSI's hash, upper case. GitHub shows it as the
  asset's digest:

  ```sh
  gh release view v<version> -R alexrett/washi --json assets --jq '.assets[] | select(.name == "Washi-windows-x64.msi") | .digest | ltrimstr("sha256:") | ascii_upcase'
  ```

- `ProductCode`, in both places: WiX gives every build a new one. Read it
  with `msiinfo export Washi-windows-x64.msi Property | grep ProductCode`
  (`brew install msitools`). `UpgradeCode` never changes.
- `ReleaseDate`, and `ReleaseNotes` and `ReleaseNotesUrl` in the locale
  manifest.

[Komac](https://github.com/russellbanks/Komac) (`brew install komac`, runs on
macOS) and [wingetcreate](https://github.com/microsoft/winget-create)
(Windows) do all of this from the package's last version in `winget-pkgs`
and open the pull request from your fork of it. This works once the first
version is merged there:

```sh
komac update AlexMalikov.Washi --version <version> --urls https://github.com/alexrett/washi/releases/download/v<version>/Washi-windows-x64.msi --submit
```

```powershell
wingetcreate update AlexMalikov.Washi --version <version> --urls https://github.com/alexrett/washi/releases/download/v<version>/Washi-windows-x64.msi --submit
```

Both need a GitHub token (`komac token add`; wingetcreate asks to sign in).
Copy the files they write back into `packaging/winget/`.

The first version, and any edited by hand, is submitted from
`packaging/winget/` as it is: `komac submit packaging/winget` or
`wingetcreate submit packaging/winget`. On Windows,
`winget validate --manifest packaging/winget` checks the files first. In
`winget-pkgs`, a bot checks the pull request and installs the package in a
clean VM, then a moderator merges it.

## Repository rules

GitHub enforces these on `alexrett/washi` (Settings → Rules, Advanced
Security, Actions):

- **`main`** takes changes only through pull requests, cannot be force-pushed
  or deleted, and takes only signed commits. Nobody bypasses these rules.
  Commits are signed with an SSH key (`gpg.format ssh`, `user.signingkey`,
  `commit.gpgsign true` in the clone's git config) that is added to GitHub
  as a *signing* key. Merge a contributor's unsigned commits with **Squash
  and merge**: GitHub signs the squashed commit.
- **`v*` tags** cannot be moved; only an admin can delete one.
- **Releases** are immutable once published.
- **Actions:** only GitHub's own actions and `Swatinem/rust-cache`,
  `taiki-e/install-action` and `gradle/actions/setup-gradle` may run, each
  pinned to a full commit SHA (`uses: owner/action@<sha> # vX.Y.Z`). A new
  action has to be added to the allowed list in Settings → Actions too.
- **Dependabot** sends security updates, and monthly updates of the actions
  and Gradle (`.github/dependabot.yml`). No CI runs on its pull requests:
  start a build by hand when one touches the build.
- **Secret scanning** with push protection is on. Vulnerabilities are
  reported privately ([SECURITY.md](../SECURITY.md)).

## Secrets

The workflow reads these repository secrets. The scripts set them from local
files with `gh secret set` and print no values.

| Secrets | Contents | Set by |
|---|---|---|
| `MACOS_CERT_P12`, `MACOS_CERT_PASSWORD` | Developer ID Application certificate | `scripts/github-signing-secrets.sh` |
| `MACOS_NOTARY_KEY`, `WB_NOTARY_KEY_ID`, `WB_NOTARY_ISSUER_ID` | App Store Connect API key (App Manager), for notarization and TestFlight | `scripts/github-signing-secrets.sh` |
| `IOS_DIST_P12`, `IOS_DIST_P12_PASSWORD`, `IOS_PROFILE` | Apple Distribution certificate and the App Store provisioning profile | `scripts/github-ios-secrets.sh` |
| `ANDROID_UPLOAD_KEYSTORE_B64`, `ANDROID_UPLOAD_KEYSTORE_PASSWORD` | Google Play upload key | `scripts/github-android-secrets.sh` |
| `PLAY_SERVICE_ACCOUNT_JSON` | Google Cloud service account with "Release apps to testing tracks" | `gh secret set PLAY_SERVICE_ACCOUNT_JSON < key.json` |

Repository variables:

- `PLAY_RELEASE_STATUS`: `draft` (default) leaves the internal testing
  release as a draft; `completed` rolls it out at once.
- `MAS_ENABLED`: leave unset. The `mas` job is a placeholder for a Mac App
  Store build, which is not planned.

When a certificate or profile expires, create a new one and run the
matching script again.

### Android upload key

Google Play signs the app with its own key; builds are signed with an
upload key. `scripts/android.sh --release` reads it from
`ANDROID_UPLOAD_KEYSTORE` and `ANDROID_UPLOAD_KEYSTORE_PASSWORD` (see the
script for the defaults). Because Play re-signs its copy, the APK from
GitHub and the app from Google Play cannot update each other.

The first `.aab` of an app must be uploaded by hand in Play Console; after
that, CI uploads through the API.

## Mac App Store

The Mac app is distributed as a notarized DMG and through Homebrew, not
through the Mac App Store. A store build would need the App Sandbox, which
rules out running the `git` and AI command-line tools, downloading Pandoc,
and saving next to a file opened on its own. In App Store Connect, the iPad
app is not offered on Apple silicon Macs.
