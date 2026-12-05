//! `libwashi.so`: the Android app's code. GameActivity loads it and calls
//! `android_main`, which is in `washi-mobile` with the rest of the app.

#[cfg(target_os = "android")]
pub use washi_mobile::android_main;
