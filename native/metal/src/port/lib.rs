//! The scene of the web edition in native Rust. Each file takes over one
//! web module: the same algorithm and the same numbers, producing buffers
//! the renderer uploads as they are. See docs/metal-parity/rust-port.md.
#![allow(clippy::too_many_arguments, clippy::type_complexity)]
pub mod around;
pub mod audio;
pub mod canvas;
pub mod course;
pub mod drive;
pub mod game;
pub mod geom;
pub mod i18n;
pub mod identity;
pub mod js;
pub mod lines;
pub mod material;
pub mod memo;
pub mod model;
pub mod operators;
#[cfg(any(test, feature = "oracle"))]
pub mod oracle;
#[cfg(any(test, feature = "oracle"))]
pub mod pmd;
pub mod polish;
#[cfg(test)]
mod review;
pub mod scene;
#[cfg(any(test, feature = "oracle"))]
pub mod scn;
pub mod seoul;
pub mod session;
pub mod simulation;
pub mod texture;
pub mod train;
