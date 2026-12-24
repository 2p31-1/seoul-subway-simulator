//! Telecom boxes and coils of spare cable on the concrete distribution poles.
use super::super::street_kr::{Street, mesh};
use super::*;

/// The model is drawn for a pole of 0.17 m radius at the ground whose highest
/// telecom clamp is at 5.71 m.
const RADIUS: f64 = 0.17;
const CLAMP: f64 = 5.71;

/// `foot` is the ground at the pole, `radius` its radius there and `lines` the
/// height of the telecom lines above the ground.
pub(crate) fn dress(b: &Batch, foot: Vector3, yaw: f64, radius: f64, lines: f64) {
    if !covered(foot) {
        return;
    }
    let wide = radius / RADIUS;
    let size = v3(wide, lines / CLAMP, wide);
    add_detail(b, foot, "Pole cables", |b, lod| mesh(Street::PoleGear, lod).scaled(b, foot, yaw, size, 0xffffff));
}
