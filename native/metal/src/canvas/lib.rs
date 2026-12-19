//! Two-dimensional drawing with the semantics of CanvasRenderingContext2D,
//! on CoreGraphics and CoreText.
//!
//! `pen` is what native code draws with. `context` and `replay` run the
//! command streams of the web edition.
pub mod color;
pub mod context;
pub mod ffi;
pub mod font;
pub mod pen;
pub mod replay;
#[cfg(any(test, target_os = "ios"))]
mod signs;
pub mod surface;
pub mod svg;
#[cfg(feature = "trace")]
pub mod trace;
