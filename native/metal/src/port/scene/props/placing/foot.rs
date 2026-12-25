//! Refuse at the foot of the poles in the back streets. Photographs of ten
//! stations have it there and at the side walls of restaurants, hardly ever
//! on the wide pavements of the main streets. How often is an estimate.
use super::super::Frame;
use super::super::street::{Litter, litter};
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
    if !local::by_pole(b, pole, heap, &free, &put) {
        left(b, seed, site, heap, &free, &put);
    }
}

/// What people leave at a pole of a back street.
#[derive(Clone, Copy, PartialEq)]
enum Left {
    /// A bank for used clothes. The photographs of the ten stations show
    /// none, so this is an estimate: one or two among the houses.
    Clothes,
    Scooter,
    Bicycle,
    Pots,
    Boxes,
}
/// The shares of the poles are estimates.
const LEFT: [(Left, f64); 5] = [(Left::Clothes, 0.02), (Left::Scooter, 0.12), (Left::Bicycle, 0.1), (Left::Pots, 0.12), (Left::Boxes, 0.1)];
/// Stations with streets of houses in the photographs.
const HOMES: [&str; 5] = ["상봉", "망우", "중랑", "회기", "불암산"];

type Free<'a> = &'a dyn Fn(f64, [f64; 2]) -> bool;
fn left(b: &Batch, seed: u32, site: &Site, heap: Option<f64>, free: Free<'_>, put: &dyn Fn(f64) -> (Vector3, f64)) {
    let found = LEFT.iter().enumerate().find(|(i, (kind, share))| {
        (*kind != Left::Clothes || HOMES.contains(&site.station)) && chance(seed, 14 + *i as u32, *share)
    });
    let Some((_, (kind, _))) = found else { return };
    // Half the length along the street and half the depth, and the way from
    // the pole to the middle.
    let (half, beside) = match kind {
        Left::Clothes => ([0.5, 0.45], 0.95),
        Left::Scooter => ([1.12, 0.45], 1.6),
        Left::Bicycle => ([0.9, 0.34], 1.35),
        Left::Pots => ([0.72, 0.35], 1.15),
        Left::Boxes => ([0.6, 0.5], 1.05),
    };
    let first = if seed & 8 == 0 { beside } else { -beside };
    let sides = [first, -first].into_iter().filter(|s| heap.is_none_or(|t| t * s < 0.));
    let Some(s) = sides.into_iter().find(|s| free(*s, half)) else { return };
    let (p, yaw) = put(s);
    let f = Frame::new(b, p, yaw);
    let [near, far] = [-0.36, 0.36].map(|x| f.at(x, 0., 0.));
    let along = yaw + if seed & 16 == 0 { js::PI / 2. } else { -js::PI / 2. };
    add_detail(b, p, "Back street things", |b, lod: Lod| {
        match kind {
            Left::Clothes => model(b, p, yaw, seed, lod, Street::ClothesBin),
            Left::Bicycle => model(b, p, along, seed, lod, Street::Cycle),
            Left::Scooter => alley::model(b, p, along, seed, lod, Alley::Delivery),
            Left::Pots => {
                alley::model(b, near, yaw, seed, lod, Alley::Planter);
                alley::model(b, far, yaw + 1., seed + 1, lod, Alley::Planter)
            }
            Left::Boxes => litter(b, p, yaw, seed, lod, Litter::Recycling),
        };
    });
}
