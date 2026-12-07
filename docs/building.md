# Building

All apps build from this Cargo workspace. CI uses Rust 1.100.1 (the
`RUST_TOOLCHAIN` variable in `.github/workflows/build.yml`); a newer stable
Rust works too.

## Desktop

```sh
cargo run -p washi                       # debug build
cargo build --release --locked -p washi  # target/release/washi
```

### macOS

Xcode's command-line tools are enough. The scripts make a real app bundle:

```sh
scripts/dev-bundle.sh [file.md]   # debug build as an .app, started at once
scripts/bundle.sh                 # dist/app.noindex/Washi.app and dist/Washi.dmg
```

The debug app has its own bundle id (`dev.malikov.washi.dev`), so it does
not take over `.md` files from the installed Washi. `bundle.sh` signs with
a Developer ID certificate when the keychain has one, and notarizes when
given an App Store Connect API key; see the comment at the top of the
script. Without a certificate it signs ad hoc, which runs only on the
building Mac.

### Linux

Install the system libraries. On Debian and Ubuntu:

```sh
sudo apt-get install pkg-config cmake libxkbcommon-dev libxkbcommon-x11-dev \
  libfontconfig-dev libfreetype-dev libwayland-dev libvulkan-dev \
  libx11-xcb-dev libxcb1-dev
```

In a virtual machine without GPU support, start Washi with
`WGPU_BACKEND=gl`.

Packages, from a release build for `<target>` (for example
`x86_64-unknown-linux-gnu`):

```sh
cargo install cargo-deb cargo-generate-rpm
packaging/linux/package.sh target/<target>/release/washi <name>   # <name>.tar.gz
packaging/linux/build-packages.sh <target> <name>                 # <name>.deb, <name>.rpm
```

The package metadata (files, dependencies, description) is in
`crates/app/Cargo.toml`; both tools add the shared libraries the binary
links to as dependencies. `packaging/linux/test-packages.sh <name>` installs
and removes both packages, the `.rpm` in a Fedora container.

### Windows

Install Rust with the MSVC toolchain (Visual Studio Build Tools with the
"Desktop development with C++" workload). Build with an explicit target so
the C runtime is linked statically (see `.cargo/config.toml`), which lets
`washi.exe` run without the Visual C++ Redistributable:

```sh
cargo build --release --locked --target x86_64-pc-windows-msvc -p washi
```

The installer is built with [WiX](https://wixtoolset.org/) 5 from
`packaging/windows/washi.wxs`:

```powershell
dotnet tool install --global wix --version 5.0.2
wix extension add -g WixToolset.UI.wixext/5.0.2
wix extension add -g WixToolset.Util.wixext/5.0.2
packaging/windows/build-msi.ps1 -Exe target/x86_64-pc-windows-msvc/release/washi.exe -Out Washi.msi
```

It installs Washi for all users in Program Files, adds a Start menu
shortcut, and offers Washi for `.md` files under Open with and in Default
apps. The setup has three windows (welcome, ready to install, finish); on
the last one **Launch Washi** is ticked, so Finish starts the app.
`packaging/windows/test-msi.ps1` installs it quietly, starts the installed
app and uninstalls it, then goes through the setup windows the way a person
would and checks that Finish starts Washi.

The Microsoft Store package is an MSIX of the same `washi.exe`, made with
the Windows SDK's `makeappx` (see [Microsoft Store](msstore.md)):

```powershell
packaging/windows/build-msix.ps1 -Exe target/x86_64-pc-windows-msvc/release/washi.exe -Out Washi.msix
```

## Tests

CI runs the tests of the crates that build on every desktop system:

```sh
cargo test --locked -p washi -p note-core -p editor -p note-l10n -p note-render \
  -p note-export -p washi-ai -p washi-gitsync -p washi-shared
```

`roundtrip_check` opens real notes and reports any that a save without edits
would change. It writes nothing:

```sh
cargo run -p editor --example roundtrip_check -- ~/notes
```

## iPhone and iPad

The app is `crates/mobile` (bundle id `dev.malikov.washi.mobile`). It needs
Xcode and the iOS Rust targets:

```sh
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
scripts/ios-sim.sh              # target/ios/Washi.app for the simulator
xcrun simctl install booted target/ios/Washi.app
```

`scripts/ios-device.sh` builds a signed `.ipa` for App Store Connect. It
reads the signing identity, provisioning profile and API key from
environment variables listed at the top of the script; none of them are in
the repository.

## Android

The app is `crates/android` (application id `dev.malikov.washi`): a Rust
library loaded by a small Kotlin activity. It needs the Android SDK with
NDK 27, JDK 17 and `cargo-ndk`:

```sh
rustup target add aarch64-linux-android
cargo install cargo-ndk
scripts/android.sh --install    # debug APK, installed on the running device
scripts/android.sh --release    # signed .aab and .apk for release
```

The debug app has its own application id (`dev.malikov.washi.dev`) and is
called Washi Dev, so it installs beside the app from Google Play.

`ANDROID_HOME` defaults to `~/Library/Android/sdk`. A release build needs
the upload key; see [Releasing](releasing.md#android-upload-key).

## Icons

```sh
cargo run -p xtask -- icon      # assets/icon.svg → AppIcon.icns and icon.ico
```

`xtask lproj`, which writes the macOS bundle's language folders, is run by
`scripts/bundle.sh`.
