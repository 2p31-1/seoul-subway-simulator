use std::{env, fs, path::Path, process::Command};

// Shared with the app, so selection and span merging match run time.
#[path = "src/fonts/bake.rs"]
mod bake;
#[path = "src/fonts/rules.rs"]
#[allow(dead_code)]
mod rules;
#[path = "build/station_art.rs"]
mod station_art;

// Use macOS's decoder at build time. The app only needs the packed mip
// chain, not ImageMagick, Node, or a runtime JPEG decoder.
fn channel(out: &Path, name: &str, kind: &str) -> Vec<u8> {
    let source = format!("../../public/materials/{name}_{kind}.jpg");
    println!("cargo:rerun-if-changed={source}");
    let path = out.join("material.png");
    let status = Command::new("sips")
        .args(["-s", "format", "png", "-z", "512", "512", &source, "--out"])
        .arg(&path)
        .status()
        .expect("sips is required to build the macOS materials");
    assert!(status.success(), "could not decode {source}");
    let data = fs::read(path).unwrap();
    let mut png = png::Decoder::new(std::io::Cursor::new(data))
        .read_info()
        .unwrap();
    let mut bytes = vec![0; png.output_buffer_size().unwrap()];
    let info = png.next_frame(&mut bytes).unwrap();
    assert_eq!(
        (info.width, info.height, info.bit_depth),
        (512, 512, png::BitDepth::Eight)
    );
    let stride = info.color_type.samples();
    bytes
        .chunks_exact(stride)
        .flat_map(|v| {
            if stride < 3 {
                [v[0]; 3]
            } else {
                [v[0], v[1], v[2]]
            }
        })
        .collect()
}

fn materials(out: &Path) {
    let mut bytes = Vec::new();
    for name in [
        "granite_tile_03",
        "long_white_tiles",
        "concrete_wall_009",
        "gravel_floor",
        "concrete_floor_03",
    ] {
        let diffuse = channel(out, name, "Diffuse");
        let normal = channel(out, name, "nor_gl");
        let rough = channel(out, name, "Rough");
        for (layer, map) in [diffuse, normal].into_iter().enumerate() {
            let mut pixels: Vec<[u8; 4]> = map
                .chunks_exact(3)
                .enumerate()
                .map(|(i, p)| [p[0], p[1], p[2], rough[3 * i]])
                .collect();
            let mut size = 512;
            loop {
                bytes.extend_from_slice(pixels.as_flattened());
                if size == 1 {
                    break;
                }
                let mut next = Vec::with_capacity(size * size / 4);
                for y in (0..size).step_by(2) {
                    for x in (0..size).step_by(2) {
                        let k = y * size + x;
                        let pixel: [u8; 4] = std::array::from_fn(|ch| {
                            let linearize = layer == 0 && ch < 3;
                            let sum = [k, k + 1, k + size, k + size + 1]
                                .into_iter()
                                .map(|i| {
                                    let v = pixels[i][ch] as f32;
                                    if linearize { v * v } else { v }
                                })
                                .sum::<f32>()
                                * 0.25;
                            (if linearize { sum.sqrt() } else { sum }).round() as u8
                        });
                        next.push(pixel);
                    }
                }
                pixels = next;
                size /= 2;
            }
        }
    }
    fs::write(out.join("surfaces.rgba"), bytes).unwrap();
}

/// The web scene code as one script for JavaScriptCore.
fn scene_host(out: &Path) {
    // Directories are watched recursively.
    for path in ["js/host", "../../src"] {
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

/// Faces of the web build, which CoreText reads as they are.
fn web_fonts(out: &Path) {
    for (name, source) in [
        ("inter-latin", "@fontsource-variable/inter/files/inter-latin-wght-normal"),
        ("inter-latin-ext", "@fontsource-variable/inter/files/inter-latin-ext-wght-normal"),
        ("barlow-condensed", "@fontsource/barlow-condensed/files/barlow-condensed-latin-600-normal"),
    ] {
        let source = format!("../../node_modules/{source}.woff2");
        println!("cargo:rerun-if-changed={source}");
        fs::copy(&source, out.join(name).with_extension("woff2"))
            .unwrap_or_else(|e| panic!("{source}: {e}"));
    }
}

fn main() {
    web_fonts(Path::new(&env::var_os("OUT_DIR").unwrap()));
    scene_host(Path::new(&env::var_os("OUT_DIR").unwrap()));
    materials(Path::new(&env::var_os("OUT_DIR").unwrap()));
    for path in [
        "js/game",
        "scripts/routes.mjs",
        "scripts/announcement.mjs",
        "scripts/hanyang.mjs",
        "scripts/commuters.mjs",
        "scripts/seated.mjs",
        "scripts/environment.mjs",
        "scripts/guro.mjs",
        "scripts/cameras.mjs",
        "scripts/web-shaders.mjs",
        "../../src/scene/post.ts",
        "../../package-lock.json",
        "../../src/scene/buffer-stop.ts",
        "../../src/train/crew-window.ts",
        "../../src/train/fleet.ts",
        "../../src/scene/guro-junction.ts",
        "../../src/scene/guil.ts",
        "../../public/materials/kloofendal_38d_partly_cloudy_puresky.hdr",
        "../../public/materials/qwantani_dusk_1_puresky.hdr",
        "../../public/materials/dresden_station_night.hdr",
        "../../src/scene/passengers.ts",
        "../../src/scene/hanyang-seoul.ts",
        "../../src/scene/campus.ts",
        "../../src/scene/building-clearance.ts",
        "../../src/scene/seoul-facades.ts",
        "../../src/scene/road-survey.ts",
        "../../public/data/seoul-buildings.bin",
        "../../public/data/seoul-campus.json",
        "../../public/data/seoul-streets.bin",
        "../../public/data/seoul.json",
        "../../src/course.ts",
        "../../src/lines.ts",
        "../../src/train/handle-layout.ts",
        "../../src/seoul",
        "../../src/scene/way.ts",
        "../../src/scene/verge.ts",
        "../../src/scene/gyeongui.ts",
        "../../src/scene/guro-yard.ts",
        "../../src/scene/guro-station.ts",
        "../../src/scene/sindorim.ts",
    ] {
        println!("cargo:rerun-if-changed={path}");
    }
    for script in [
        "js/game/build.mjs",
        "scripts/routes.mjs",
        "scripts/announcement.mjs",
        "scripts/hanyang.mjs",
        "scripts/commuters.mjs",
        "scripts/seated.mjs",
        "scripts/environment.mjs",
        "scripts/guro.mjs",
        "scripts/cameras.mjs",
        "scripts/web-shaders.mjs",
    ] {
        let result = Command::new("node")
            .arg(script)
            .arg(env::var_os("OUT_DIR").unwrap())
            .status()
            .expect("Node.js 22.18+ is required to export the track geometry");
        assert!(result.success(), "{script} failed");
    }
    station_art::bake(Path::new(&env::var_os("OUT_DIR").unwrap()));
}
