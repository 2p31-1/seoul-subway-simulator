//! Seoul subway Metal engine. The macOS binary (`main.rs`) and the iOS
//! UIKit host (`ios.rs`, C ABI in `include/seoul_metal.h`) share everything
//! below: routes, simulation, renderer, audio and input handling.
mod announcement;
mod ato;
mod audio;
// The scene renderer and the page thread take these over step by step.
#[allow(dead_code)]
mod canvas;
mod capture;
pub mod cli;
mod coach;
mod fonts;
// Scene code in JavaScriptCore. iOS apps have no JIT for it, so there it only
// serves the native screen until the Rust modules replace it.
#[cfg(target_vendor = "apple")]
mod host;
// There the web page runs in a WKWebView and sends the same scene packets.
#[cfg(any(target_os = "ios", test))]
#[path = "host/ios_view.rs"]
mod ios_view;
mod hud;
pub mod ios;
mod lens;
mod map_data;
mod mesh;
mod render;
mod route;
mod scenery;
mod sim;
#[allow(dead_code)]
mod ui;
pub use mesh::Mesh;
pub use route::{Frame, Route, Stop};
pub use sim::{Drive, View};

static RESOURCES: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

/// Bundle resource root chosen by an embedding host (the iOS app passes
/// `Bundle.main.resourcePath`). Data then comes from `<dir>/data`. Only the
/// first call wins so a running engine never switches data sets.
pub fn set_resource_dir(dir: PathBuf) -> bool {
    RESOURCES.set(dir).is_ok() || RESOURCES.get().is_some()
}

pub fn resource_dir() -> Option<&'static std::path::Path> {
    RESOURCES.get().map(PathBuf::as_path)
}

pub fn data_path(name: &str) -> std::path::PathBuf {
    if let Some(root) = std::env::var_os("SEOUL_DATA") {
        return PathBuf::from(root).join(name);
    }
    if let Some(root) = resource_dir() {
        return root.join("data").join(name);
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let bundle = dir.join("../Resources/data");
            // A broken app bundle must not silently load a nearby checkout.
            if dir.ends_with("Contents/MacOS") || bundle.is_dir() {
                return bundle.join(name);
            }
        }
        for base in exe.ancestors() {
            let data = base.join("public/data");
            if data.is_dir() {
                return data.join(name);
            }
        }
    }
    if let Ok(dir) = std::env::current_dir() {
        for base in dir.ancestors() {
            let data = base.join("public/data");
            if data.is_dir() {
                return data.join(name);
            }
        }
    }
    PathBuf::from("public/data").join(name)
}

mod app;
use std::path::PathBuf;

pub fn parse_time(text: &str) -> Option<u16> {
    let (hh, mm) = text.split_once(':')?;
    if hh.len() != 2 || mm.len() != 2 || !hh.bytes().chain(mm.bytes()).all(|x| x.is_ascii_digit()) {
        return None;
    }
    let h = hh.parse::<u16>().ok()?;
    let m = mm.parse::<u16>().ok()?;
    (h < 24 && m < 60).then_some(h * 60 + m)
}
