use std::{env, path::Path, process::Command};

/// The web scene code as one script for JavaScriptCore.
fn scene_host(out: &Path) {
    // Directories are watched recursively.
    for path in ["js", "../../src"] {
        println!("cargo:rerun-if-changed={path}");
    }
    // The scene alone for comparisons, and together with the web game.
    for (file, kind) in [("scene-host.js", None), ("scene-app.js", Some("--app")), ("live.js", Some("--live"))] {
        let status = Command::new("node")
            .arg("js/host/build.mjs")
            .arg(out.join(file))
            .arg("--minify")
            .args(kind)
            .status()
            .expect("Node.js is required to bundle the scene");
        assert!(status.success(), "could not bundle the scene code");
    }
}

fn export(script: &str) {
    let result = Command::new("node")
        .arg(script)
        .arg(env::var_os("OUT_DIR").unwrap())
        .status()
        .expect("Node.js 22.18+ is required to export the track geometry");
    assert!(result.success(), "{script} failed");
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    // Nothing looks the functions of the app up by name.
    if env::var("CARGO_CFG_TARGET_OS").is_ok_and(|os| os == "macos") {
        println!("cargo:rustc-link-arg-bins=-Wl,-no_exported_symbols");
    }
    // Only comparisons with the web code run JavaScript.
    if env::var_os("CARGO_FEATURE_WEB_ORACLE").is_some() {
        scene_host(Path::new(&env::var_os("OUT_DIR").unwrap()));
        export("js/game/build.mjs");
    }
}
