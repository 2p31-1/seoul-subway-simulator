//! The windows of the application and their replays off screen.
#[cfg(target_os = "macos")]
mod cadence;
/// The game inside an iOS view.
#[cfg(any(target_os = "ios", test))]
#[path = "host/ios_app.rs"]
mod ios_app;
#[cfg(target_os = "macos")]
mod files;
#[cfg(target_os = "macos")]
mod keyboard;
#[cfg(target_os = "macos")]
mod measure;
#[cfg(target_os = "macos")]
mod menu;
#[cfg(target_os = "macos")]
mod mouse;
#[cfg(target_os = "macos")]
mod pointer;
#[cfg(target_os = "macos")]
pub(crate) mod native;
pub(crate) mod screen;
#[cfg(target_os = "macos")]
pub(crate) mod still;

#[cfg(target_os = "macos")]
fn initial_size(screen: winit::dpi::LogicalSize<f64>) -> winit::dpi::LogicalSize<f64> {
    // Leave space for the menu bar, Dock and title bar on smaller displays.
    let scale = (screen.width / 1280.).min(screen.height / 720.) * 0.9;
    let scale = scale.clamp(800. / 1280., 1.);
    winit::dpi::LogicalSize::new(1280. * scale, 720. * scale)
}
