//! src/scene/world.ts, in three parts: where the train and the eye are,
//! how the scene is lit, and which stretches of track and stations exist.
#![cfg(feature = "world")]
pub mod lighting;
pub mod stream;
#[cfg(test)]
mod tests;
pub mod view;
