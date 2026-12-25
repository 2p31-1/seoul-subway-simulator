//! Refuse at the foot of the poles in the back streets. Photographs of ten
//! stations have it there and at the side walls of restaurants, hardly ever
//! on the wide pavements of the main streets. How often is an estimate.
use super::super::street_kr::{Street, model};
use super::*;
use crate::scene::land::Land;

/// One pole in this many has a heap at a station of the common kind.
const REFUSE: f64 = 0.3;
/// From the pole to the middle of a heap, along the street.
const BESIDE: f64 = 1.35;
/// Half the length of a heap with the late bag, and half its depth.
const HALF: [f64; 2] = [0.95, 0.5];

/// `pole` is the ground at the pole and `along` the direction of its street.
pub(crate) fn foot(b: &Batch, pole: Vector3, along: [f64; 2], land: &dyn Land) {
    let Some(site) = site(pole) else { return };
    #[cfg(test)]
    if super::super::BARE.get() {
        return;
    }
    let seed = seed(pole);
    let [dx, dz] = along;
    let at = |s: f64, q: f64| [pole.x + dx * s - dz * q, pole.z + dz * s + dx * q];
    let free = |s: f64, [half, deep]: [f64; 2]| {
        [-1., 0., 1.].iter().all(|e| {
            let [x, z] = at(s + e * (half - deep), 0.);
            land.rail_pier_clear(x, z, deep, false)
                && !land.water(x, z)
                && !land.on_track(x, z, 2., 2., 0.)
                && !at_entrance(x, z, deep + 0.3)
        })
    };
    // The ground there, and the turn that opens toward the street, where the
    // lorry stops.
    let put = |s: f64| {
        let [x, z] = at(s, 0.);
        let paved = land.paving(x, z);
        let road = |q: f64| {
            let [x, z] = at(s, q);
            !land.rail_pier_clear(x, z, 0., false)
        };
        let out = if road(-2.2) && !road(2.2) { -1. } else { 1. };
        (v3(x, if paved.is_finite() { paved } else { land.ground(x, z) }, z), js::atan2(-dz * out, dx * out))
    };
    let first = if seed & 2 == 0 { BESIDE } else { -BESIDE };
    let refuse = chance(seed, 1, REFUSE * site.refuse);
    let heap = [first, -first].into_iter().filter(|_| refuse).find(|s| free(*s, HALF));
    if let Some(s) = heap {
        let (p, yaw) = put(s);
        let kind = if chance(seed, 2, site.bins) { Street::FoodBins } else { Street::Bags };
        add_detail(b, p, "Back street refuse", |b, lod: Lod| {
            model(b, p, yaw, seed, lod, kind);
        });
    }
    local::by_pole(b, pole, heap, &free, &put);
}
