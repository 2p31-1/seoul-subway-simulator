//! src/scene/world.ts, in three parts: where the train and the eye are,
//! how the scene is lit, and which stretches of track and stations exist.
pub mod build;
#[cfg(feature = "world")]
pub mod lighting;
pub mod stream;
#[cfg(all(test, feature = "world"))]
mod tests;
#[cfg(feature = "world")]
pub mod view;
