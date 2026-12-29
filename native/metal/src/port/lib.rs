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
pub mod glare;
pub mod i18n;
pub mod identity;
pub mod js;
pub mod lines;
pub mod material;
pub mod memo;
pub mod model;
pub mod operators;
pub mod polish;
pub(crate) mod recent;
pub(crate) mod samples;
pub mod scene;
pub mod seoul;
pub mod session;
pub mod simulation;
pub mod spread;
pub mod stages;
pub mod stain;
pub mod steady;
pub mod texture;
pub mod warp;
pub mod train;
