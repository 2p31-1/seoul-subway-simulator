//! The part of three.js r187 the scene code uses, with the same order of
//! operations so results agree to the last bit.
//!
//! Vectors, matrices, quaternions, Euler angles and colours are `Copy`
//! values. Their methods change the receiver and return it, as in
//! JavaScript: `*v.clone().add(b)`. Attributes, geometries, materials,
//! textures, canvases and objects are shared handles: `clone()` is another
//! reference to the same thing, and JavaScript's `.clone()` is `dup()`.
mod attribute;
mod camera;
mod canvas;
mod color;
mod curves;
mod earcut;
mod extrude;
mod geometry;
mod material;
mod math;
mod matrix;
mod object;
mod quaternion;
mod shapes;
mod solids;
mod texture;
mod vector;

pub use attribute::*;
pub use camera::*;
pub use canvas::*;
pub use color::*;
pub use curves::*;
pub use extrude::*;
pub use geometry::*;
pub use material::*;
pub use math::*;
pub use matrix::*;
pub use object::*;
pub use quaternion::*;
pub use shapes::*;
pub use solids::*;
pub use texture::*;
pub use vector::*;
