fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    // Nothing looks the functions of the app up by name.
    if std::env::var("CARGO_CFG_TARGET_OS").is_ok_and(|os| os == "macos") {
        println!("cargo:rustc-link-arg-bins=-Wl,-no_exported_symbols");
    }
}
