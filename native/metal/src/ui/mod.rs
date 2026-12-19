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
#[cfg(all(test, feature = "web-oracle"))]
mod reference;
#[cfg(feature = "web-oracle")]
pub mod script;
pub mod style;
pub mod svg;
#[allow(unused_imports)] // only the iOS view
pub use seoul_ui::touch;
#[cfg(feature = "web-oracle")]
pub mod touch_link;
pub mod view;
