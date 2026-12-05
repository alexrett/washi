//! The iPhone app's executable; Android loads the library instead.

#[cfg(target_os = "ios")]
fn main() {
    washi_mobile::run();
}

#[cfg(not(target_os = "ios"))]
fn main() {
    eprintln!("washi-mobile runs on iOS (scripts/ios-sim.sh) and Android (scripts/android.sh)");
}
