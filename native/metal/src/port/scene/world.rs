//! src/scene/world.ts, in three parts: where the train and the eye are,
//! how the scene is lit, and which stretches of track and stations exist.
pub mod build;
pub mod lighting;
pub mod pieces;
pub mod stream;
#[cfg(test)]
mod tests;
pub mod view;
