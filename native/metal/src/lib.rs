//! Seoul subway Metal engine. The macOS binary (`main.rs`) and the iOS
//! UIKit hosts (`host/ios_*.rs`, C ABI in `include/seoul_metal.h`) share the
//! running game, the renderer and the sound below. The trip, the scene and the
//! interface are the crates under `port`, `render/web` and `ui/native`.
mod app;
mod audio;
pub(crate) use seoul_canvas as canvas;
#[cfg(target_os = "macos")]
pub mod cli;
/// Only `--ride-sound`, to check the voices and the mixer of iOS without its
/// app: `xcrun simctl spawn <device> seoul-metal --ride-sound ...`.
#[cfg(all(target_os = "ios", target_abi = "sim"))]
pub mod cli {
    pub fn run() -> Result<(), String> {
        let args: Vec<_> = std::env::args().skip(1).collect();
        let usage = || Err("--ride-sound 노선 방향(1|-1) 역 초 파일.wav".into());
        crate::audio::record::command(&args).unwrap_or_else(usage)
    }
}
#[cfg(target_vendor = "apple")]
mod host;
// There the web page runs in a WKWebView and sends the same scene packets.
#[cfg(any(target_os = "ios", test))]
#[path = "host/ios_view.rs"]
mod ios_view;
mod pages;
mod render;
mod sim;
#[allow(dead_code)]
mod ui;

#[global_allocator]
static MEMORY: pages::Pages = pages::Pages;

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
            let data = base.join("native/assets/data");
            if data.is_dir() {
                return data.join(name);
            }
        }
    }
    if let Ok(dir) = std::env::current_dir() {
        for base in dir.ancestors() {
            let data = base.join("native/assets/data");
            if data.is_dir() {
                return data.join(name);
            }
        }
    }
    PathBuf::from("native/assets/data").join(name)
}

use std::path::PathBuf;

/// The time of day in milliseconds since 1970.
pub(crate) fn wall_clock() -> f64 {
    std::time::SystemTime::UNIX_EPOCH.elapsed().map_or(0., |t| t.as_secs_f64() * 1000.)
}

/// Where the window keeps its settings.
#[cfg(any(target_os = "macos", feature = "web-oracle"))]
pub(crate) fn settings() -> Option<PathBuf> {
    let home = std::env::var_os("HOME")?;
    Some(PathBuf::from(home).join("Library/Application Support/seoul-subway-simulator/settings.json"))
}

pub fn parse_time(text: &str) -> Option<u16> {
    let (hh, mm) = text.split_once(':')?;
    if hh.len() != 2 || mm.len() != 2 || !hh.bytes().chain(mm.bytes()).all(|x| x.is_ascii_digit()) {
        return None;
    }
    let h = hh.parse::<u16>().ok()?;
    let m = mm.parse::<u16>().ok()?;
    (h < 24 && m < 60).then_some(h * 60 + m)
}
