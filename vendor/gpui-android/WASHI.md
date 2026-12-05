# gpui-android

GPUI's Android backend: `crates/gpui_android` from the zdroid fork of Zed
(github.com/Dylanmurzello/zed-android-port, commit ade83c3, 2026-12-02),
Apache-2.0 like the rest of GPUI (LICENSE). Only this crate is taken: the
zdroid app and its Kotlin side are GPL-3.0 and are not used; Washi's own
Android shell lives in `crates/mobile/android`.

Changes for Washi:

- Built against `gpui-pre` 0.3.14, the same GPUI snapshot as the iOS app.
- Removed what only zdroid needs: the Linux runtime (Termux-like image,
  DNS bridge, runtime service, loader links, askpass), the self-updater,
  project import, SELinux probe, process hygiene and shared-storage links.
