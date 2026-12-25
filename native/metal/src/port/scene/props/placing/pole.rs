//! Telecom boxes and coils of spare cable on the concrete distribution poles.
use super::super::facade::{PoleCover, pole_cover};
use super::super::street_kr::{Street, mesh};
use super::*;

/// The model is drawn for a pole of 0.17 m radius at the ground whose highest
/// telecom clamp is at 5.71 m.
const RADIUS: f64 = 0.17;
const CLAMP: f64 = 5.71;

/// `foot` is the ground at the pole, `radius` its radius there and `lines` the
/// height of the telecom lines above the ground.
pub(crate) fn dress(b: &Batch, foot: Vector3, yaw: f64, radius: f64, lines: f64) {
    let Some(site) = site(foot) else { return };
    // Half of the poles in the photographs, est. The caller leaves out a
    // quarter of them, which carry an enclosure there.
    if !chance(seed(foot), 3, 0.68 * site.cables) {
        return;
    }
    let wide = radius / RADIUS;
    let size = v3(wide, lines / CLAMP, wide);
    add_detail(b, foot, "Pole cables", |b, lod| mesh(Street::PoleGear, lod).scaled(b, foot, yaw, size, 0xffffff));
}

/// A studded sheet against bills in place of the striped sleeve. The share is
/// an estimate, no photograph of these stations is clear enough to count them.
pub(crate) fn board(b: &Batch, foot: Vector3, yaw: f64, radius: f64) -> bool {
    #[cfg(test)]
    if super::super::BARE.get() {
        return false;
    }
    let seed = seed(foot);
    if !covered(foot) || !chance(seed, 13, 0.25) {
        return false;
    }
    add_detail(b, foot, "Pole board", |b, lod| {
        pole_cover(b, foot, yaw, seed, lod, radius * 2., PoleCover::Studded);
    });
    true
}

/// Colours of the sleeve at the foot of a pole and of its stripes. Around
/// Yongsan some are green with white, elsewhere black with yellow.
pub(crate) fn jacket(foot: Vector3) -> Option<[u32; 2]> {
    #[cfg(test)]
    if super::super::BARE.get() {
        return None;
    }
    let green = site(foot)?.station == "용산" && chance(seed(foot), 4, 0.5);
    green.then_some([0x2f6a4a, 0xe6e8e2])
}
