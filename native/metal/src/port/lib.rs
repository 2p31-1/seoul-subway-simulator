//! Scene code of the web edition in Rust. Every file mirrors one web
//! module, with the same functions, argument order, order of arithmetic and
//! order of random numbers. See docs/metal-parity/rust-port.md.
#![allow(clippy::too_many_arguments, clippy::type_complexity)]
pub mod course;
pub mod i18n;
pub mod identity;
pub mod js;
pub mod lines;
pub mod memo;
#[cfg(any(test, feature = "oracle"))]
pub mod oracle;
pub mod record;
pub mod scene;
pub mod seoul;
pub mod simulation;
pub mod three;
pub mod train;
