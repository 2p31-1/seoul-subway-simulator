use std::{env, process::Command};

fn main() {
    for path in [
        "scripts/routes.mjs",
        "scripts/announcement.mjs",
        "../../public/data/seoul.json",
        "../../src/course.ts",
        "../../src/train/handle-layout.ts",
        "../../src/seoul",
        "../../src/scene/way.ts",
    ] {
        println!("cargo:rerun-if-changed={path}");
    }
    for script in ["scripts/routes.mjs", "scripts/announcement.mjs"] {
        let result = Command::new("node")
            .arg(script)
            .arg(env::var_os("OUT_DIR").unwrap())
            .status()
            .expect("Node.js 22.18+ is required to export the track geometry");
        assert!(result.success(), "{script} failed");
    }
}
