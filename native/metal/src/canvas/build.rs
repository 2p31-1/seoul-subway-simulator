//! The web fonts of the page, embedded by font.rs.
use std::{env, fs, path::Path};

fn main() {
    let out = env::var_os("OUT_DIR").unwrap();
    for (name, source) in [
        ("inter-latin", "@fontsource-variable/inter/files/inter-latin-wght-normal"),
        ("inter-latin-ext", "@fontsource-variable/inter/files/inter-latin-ext-wght-normal"),
        ("barlow-condensed", "@fontsource/barlow-condensed/files/barlow-condensed-latin-600-normal"),
    ] {
        let source = format!("../../../../node_modules/{source}.woff2");
        println!("cargo:rerun-if-changed={source}");
        fs::copy(&source, Path::new(&out).join(name).with_extension("woff2")).unwrap_or_else(|e| panic!("{source}: {e}"));
    }
    println!("cargo:rerun-if-changed=build.rs");
}
