//! The web interface without a browser: its HTML and CSS, laid out and
//! drawn natively. docs/metal-parity/native-ui.md describes the parts.
pub mod access;
pub mod css;
pub mod dom;
pub mod event;
pub mod gesture;
pub mod inline;
pub mod layout;
pub mod page;
pub mod paint;
pub mod pass;
#[cfg(all(test, target_os = "macos"))]
mod reference;
#[cfg(target_vendor = "apple")]
pub mod script;
pub mod style;
pub mod svg;
pub use seoul_ui::touch;
#[cfg(target_vendor = "apple")]
pub mod touch_link;
pub mod view;
