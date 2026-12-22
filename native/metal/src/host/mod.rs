//! Scenes off screen. `pose` draws the ported scene. With the feature
//! `web-oracle` the web code itself runs in JavaScriptCore, as the reference
//! for comparisons. Nothing of it is built otherwise.
#[cfg(any(target_os = "ios", test))]
pub mod gaps;
#[cfg(any(target_os = "ios", test))]
pub mod hid;
pub mod pose;
pub(crate) mod ride_store;

#[cfg(feature = "web-oracle")]
#[allow(dead_code)]
mod canvas;
#[cfg(feature = "web-oracle")]
#[allow(dead_code)]
pub mod jsc;
#[cfg(feature = "web-oracle")]
#[allow(dead_code)]
mod web;
#[cfg(feature = "web-oracle")]
#[allow(unused_imports)]
pub use web::*;
