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

`packaging/linux/package.sh <washi> <name>` packs a built binary with its
installer, menu entry and icon into `<name>.tar.gz`. In a virtual machine
without GPU support, start Washi with `WGPU_BACKEND=gl`.

### Windows

Install Rust with the MSVC toolchain (Visual Studio Build Tools with the
"Desktop development with C++" workload). Build with an explicit target so
the C runtime is linked statically (see `.cargo/config.toml`), which lets
`washi.exe` run without the Visual C++ Redistributable:

```sh
cargo build --release --locked --target x86_64-pc-windows-msvc -p washi
```

## Tests

CI runs the tests of the crates that build on every desktop system:

```sh
cargo test --locked -p washi -p note-core -p editor -p note-l10n -p note-render \
  -p note-export -p washi-ai -p washi-git -p washi-shared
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

`ANDROID_HOME` defaults to `~/Library/Android/sdk`. A release build needs
the upload key; see [Releasing](releasing.md#android-upload-key).

## Icons

```sh
cargo run -p xtask -- icon      # assets/icon.svg → AppIcon.icns and icon.ico
```

`xtask lproj`, which writes the macOS bundle's language folders, is run by
`scripts/bundle.sh`.
