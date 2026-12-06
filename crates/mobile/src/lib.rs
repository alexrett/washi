//! Washi for iPhone and Android. Notes are Markdown files: in the app's
//! Documents folder (seen in the Files app on iOS), its iCloud Drive folder,
//! or a git repository cloned there; the same block editor as on the Mac.
//! On other systems it builds to nothing.

#![cfg(any(target_os = "ios", target_os = "android"))]

mod app;
mod assets;
mod bar;
mod export;
mod github;
#[cfg(target_os = "ios")]
mod ios;
// What the iPhone does through UIKit, done the Android way (or not yet).
#[cfg(target_os = "android")]
#[path = "android.rs"]
mod ios;
mod link;
mod note;
mod preview;
mod scripts;
mod search;
mod settings;
mod settings_view;
mod sheets;
mod sync;
mod ui;

#[cfg(target_os = "ios")]
pub use app::run;

/// The Android entry point: GameActivity loads `libwashi.so` and calls this.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub fn android_main(android_app: android_activity::AndroidApp) {
    android_logger::init_once(android_logger::Config::default().with_max_level(log::LevelFilter::Info).with_tag("washi"));
    std::panic::set_hook(Box::new(|info| log::error!("panic: {info}")));
    // The app's private files: settings, notes and clones live here.
    if let Some(dir) = android_app.internal_data_path() {
        unsafe { std::env::set_var("HOME", dir) };
    }
    app::run_android(android_app);
}
