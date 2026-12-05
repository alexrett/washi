#![cfg(target_os = "android")]
//! Android backend for the GPUI Platform trait.

pub mod background_mode;
mod back;
pub use back::{back_presses, set_back_enabled};
mod clipboard;
mod credentials;
mod cursor;
mod dispatcher;
mod display;
mod events;
mod ime;
mod insets;
mod jni_env;
mod keyboard;
mod multi_window;
mod open_files;
mod platform;
// gpui only builds its priority queue for its desktop and web backends.
#[allow(dead_code)]
mod queue;
pub mod pointer_authentication;
mod power_mode;
pub mod system_properties;
mod thermal;
mod touch;
mod window;

pub use platform::{AndroidPlatform, PathPrompt, path_prompts};

/// The `AndroidApp` handle `run` registered, for code that runs inside
/// the gpui `App` without access to the one `android_main` received.
pub fn android_app() -> anyhow::Result<&'static android_activity::AndroidApp> {
    jni_env::android_app()
}

/// Push the user's `android_input.on_screen_keyboard` setting into
/// the runtime atomic the IME reconcile loop reads when deciding
/// whether to auto-show the soft keyboard on text-input focus.
///
/// Decoupled from any `Window` because the gate must hold even when
/// no `Pane` has rendered yet (e.g. during onboarding before a
/// project is open — without a Pane render the per-render write
/// path in `workspace::pane` never fires and the atomic stays at
/// its `true` default, defeating the setting). Call this from a
/// `cx.observe_global::<SettingsStore>` hook in the app entry so
/// settings changes propagate regardless of which window is on
/// screen.
pub fn set_on_screen_keyboard_enabled(enabled: bool) {
    ime::ON_SCREEN_KEYBOARD_ENABLED.store(enabled, std::sync::atomic::Ordering::Release);
}

/// Push the user's `android_input.programming_extras_row` setting
/// to the runtime atomic. The platform reconcile loop forwards
/// changes to Kotlin's `Activity.setProgrammingExtrasRowEnabled` so
/// the extras-row view is inflated / torn down without restart.
pub fn set_programming_extras_row_enabled(enabled: bool) {
    ime::EXTRAS_ROW_ENABLED.store(enabled, std::sync::atomic::Ordering::Release);
}

/// Read the current value of the extras-row atomic. Used by the
/// platform reconcile loop to drive the JNI push to Kotlin only on
/// transitions.
pub(crate) fn programming_extras_row_enabled() -> bool {
    ime::EXTRAS_ROW_ENABLED.load(std::sync::atomic::Ordering::Acquire)
}

/// Runs `f` with JNI and the main Activity, from any thread: for an app's
/// own calls into its Activity.
pub fn with_activity<T>(
    f: impl FnOnce(&mut jni::JNIEnv<'_>, &jni::objects::JObject<'_>) -> anyhow::Result<T>,
) -> anyhow::Result<T> {
    jni_env::with_activity(android_app()?, f)
}

/// Dark system bar icons (clock, battery) for a light page, light ones for
/// a dark page: `MainActivity.setLightSystemBars`.
pub fn set_light_system_bars(light: bool) {
    let result = android_app().and_then(|app| {
        jni_env::call_window_method(app, None, "setLightSystemBars", "(Z)V", &[jni::objects::JValue::Bool(light.into())])
    });
    if let Err(error) = result {
        log::warn!("setLightSystemBars: {error:#}");
    }
}

/// Push the user's `android_input.invert_scroll` setting to the runtime
/// atomic that trackpad scrolls and the mouse wheel read. Same
/// independent-of-pane-render rationale as the others.
pub fn set_invert_scroll(enabled: bool) {
    ime::INVERT_SCROLL.store(enabled, std::sync::atomic::Ordering::Release);
}

/// Whether the on-screen keyboard is showing, as Kotlin last reported it
/// (or as just requested, until Kotlin confirms).
pub fn soft_keyboard_visible() -> bool {
    ime::soft_keyboard_visible()
}

/// Whether a connected physical keyboard blocks the on-screen one: mice
/// that also report a keyboard don't count, and neither does any keyboard
/// while Android's "show on-screen keyboard while a physical keyboard is
/// connected" setting is on.
pub fn physical_keyboard_blocks_ime() -> bool {
    ime::physical_keyboard_blocks_ime()
}

use std::rc::Rc;

/// Run a gpui application backed by Android's GameActivity event loop.
///
/// Call this from your `android_main` no_mangle entry point. It constructs
/// the `AndroidPlatform`, hands it to `gpui::Application`, and drives the
/// run loop. Replaces the desktop/web `gpui_platform::application()` path
/// because we need to thread the `AndroidApp` through Platform construction.
///
/// `assets` is the source the SVG renderer uses to resolve `icons/...`,
/// `images/...`, and any other asset paths Zed's UI references. Pass
/// `assets::Assets` (the bundled RustEmbed source) for the typical case;
/// without an asset source icons render as blank rectangles.
pub fn run<A, F>(android_app: android_activity::AndroidApp, assets: A, on_finish_launching: F)
where
    A: gpui::AssetSource,
    F: 'static + FnOnce(&mut gpui::App),
{
    application(android_app, assets).run(on_finish_launching);
}

/// The `gpui::Application` [`run`] drives, for an app that registers
/// callbacks such as `on_open_urls` before running it.
pub fn application<A>(android_app: android_activity::AndroidApp, assets: A) -> gpui::Application
where
    A: gpui::AssetSource,
{
    // For action handlers and the updater's tasks, which run inside the gpui
    // App with no access to the AndroidApp passed in here.
    jni_env::register_android_app(android_app.clone());
    // The emulator's Vulkan driver (gfxstream) crashes in vkQueueSubmit:
    // draw with its OpenGL ES there (vendor/gpui-pre-wgpu/WASHI.md).
    if is_emulator() && std::env::var_os("WGPU_BACKEND").is_none() {
        unsafe { std::env::set_var("WGPU_BACKEND", "gl") };
    }
    let platform: Rc<dyn gpui::Platform> = Rc::new(AndroidPlatform::new(android_app, false));
    gpui::Application::with_platform(platform).with_assets(assets)
}

/// Whether this is the Android emulator (`ro.kernel.qemu` or `ro.boot.qemu`).
fn is_emulator() -> bool {
    ["ro.kernel.qemu", "ro.boot.qemu"].iter().any(|name| {
        let name = std::ffi::CString::new(*name).unwrap();
        let mut value = [0 as libc::c_char; 92];
        let len = unsafe { libc::__system_property_get(name.as_ptr(), value.as_mut_ptr()) };
        len > 0 && value[0] == b'1' as libc::c_char
    })
}
