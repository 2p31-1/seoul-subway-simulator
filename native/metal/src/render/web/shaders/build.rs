// The GLSL of three.js and of the web scene, taken from the sources at build time.
fn main() {
    let root = "../../../../../..";
    let script = format!("{root}/native/metal/scripts/web-shaders.mjs");
    for path in [&*script, &format!("{root}/src/scene/post.ts"), &format!("{root}/src/scene/weather.ts"), &format!("{root}/package-lock.json")] {
        println!("cargo:rerun-if-changed={path}");
    }
    let status = std::process::Command::new("node")
        .arg(&script)
        .arg(std::env::var_os("OUT_DIR").unwrap())
        .status()
        .expect("Node.js 22.18+ is required to export the shaders");
    assert!(status.success(), "{script} failed");
}
