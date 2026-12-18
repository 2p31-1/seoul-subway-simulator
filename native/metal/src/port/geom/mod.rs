//! Vectors, curves and solids. The arithmetic follows three.js r187 step by
//! step, because the order of operations decides the last bit.
//!
//! Everything here is plain data: the mathematical types are `Copy`, and a
//! `Geometry` owns vertices in the layout the GPU reads.
mod color;
mod curves;
mod earcut;
mod extrude;
mod geometry;
mod math;
mod matrix;
mod quaternion;
mod shapes;
mod solids;
#[cfg(test)]
mod tests;
mod vector;

pub use color::*;
pub use curves::*;
pub use extrude::*;
pub use geometry::*;
pub use math::*;
pub use matrix::*;
pub use quaternion::*;
pub use shapes::*;
pub use solids::*;
pub use vector::*;
