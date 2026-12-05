//! Simulator builds are signed ad hoc, which can't carry entitlements; like
//! Xcode, put them in the binary instead. Without an application identifier
//! every Keychain call fails with errSecMissingEntitlement.

fn main() {
    println!("cargo:rerun-if-changed=ios/Washi-simulator.entitlements");
    let target = std::env::var("TARGET").unwrap_or_default();
    if target.ends_with("-ios-sim") {
        let dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
        println!("cargo:rustc-link-arg-bins=-Wl,-sectcreate,__TEXT,__entitlements,{dir}/ios/Washi-simulator.entitlements");
    }
}
