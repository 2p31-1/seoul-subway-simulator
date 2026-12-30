//! The interface without a browser: widgets are Rust functions which put
//! boxes with typed styles into a layout tree, and a painter draws the parts
//! of the bitmap which changed. docs/metal-parity/native-ui.md describes it.
pub mod about;
pub mod act;
mod ahead;
pub mod core;
pub mod desk;
pub mod edit;
#[rustfmt::skip]
pub mod icons;
pub mod interface;
pub mod names;
pub mod prefs;
pub mod report;
pub mod sheet;
pub mod start;
pub mod train_map;
pub mod trains;
#[path = "../touch/mod.rs"]
pub mod touch;
pub use seoul_canvas as canvas;
