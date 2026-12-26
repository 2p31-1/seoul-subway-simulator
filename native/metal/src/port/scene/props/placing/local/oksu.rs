//! Oksu: cartons and a bag heaped at the foot of a pole in the lane uphill.
//! Seen once on film, so how often is an estimate.
use super::*;
use crate::scene::props::street::{Litter, litter};

pub(super) const RULE: Rule = Rule { station: "옥수", host: Host::Pole, share: 0.2, beside: 1.25, half: [0.85, 0.35], draw };

fn draw(b: &Batch, p: Vector3, yaw: f64, seed: u32, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    litter(b, f.at(-0.42, 0., 0.02), yaw, seed, lod, Litter::Recycling);
    litter(b, f.at(0.14, 0., -0.05), yaw + 0.2, seed.wrapping_add(1), lod, Litter::Recycling);
    litter(b, f.at(0.58, 0., 0.04), yaw + sway(seed, 45, js::PI), seed, lod, Litter::TrashBag);
}
