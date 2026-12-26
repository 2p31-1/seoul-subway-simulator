//! Refuse at the foot of the poles in the back streets. Photographs of ten
//! stations have it there and at the side walls of restaurants, hardly ever
//! on the wide pavements of the main streets. How often is an estimate.
use super::super::Frame;
use super::super::street::{Litter, litter};
use super::super::street_kr::{Street, model};
use super::*;
use crate::scene::land::Land;

mod things;

/// One pole in this many has a heap at a station of the common kind.
const REFUSE: f64 = 0.3;
/// From the pole to the middle of a heap, along the street.
const BESIDE: f64 = 1.35;
/// Half the length of a heap with the late bag, and half its depth.
const HALF: [f64; 2] = [0.95, 0.5];
/// Nobody parks or puts down a thing quite in line with the street.
const LEAN: f64 = 0.06;
/// The most the ground may fall under one thing.
const STEEP: f64 = 0.3;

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
    // Three circles against what is quick to find. They take the corners too
    // for the strip.
    let open = |s: f64, [half, deep]: [f64; 2]| {
        [-1., 0., 1.].iter().all(|e| {
            let [x, z] = at(s + e * (half - deep), 0.);
            land.rail_pier_clear(x, z, deep, false)
                && !land.water(x, z)
                && !land.on_track(x, z, 2., 2., 0.)
                && !at_entrance(x, z, deep + 0.3)
                && !taken(x, z, deep + 0.3)
                && !land.tactile(x, z, deep + 0.2)
        })
    };
    // The things have level feet. Too steep a place is left to the other side.
    let steep = |s: f64, [half, deep]: [f64; 2]| {
        let corner = |[i, j]: [f64; 2]| {
            let [x, z] = at(s + i * half, j * deep);
            land.ground(x, z)
        };
        let ends = [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]].map(corner);
        js::max_of(ends) - js::min_of(ends) > STEEP
    };
    // Looking for a house goes through the outlines around, so it comes last:
    // nine points for a place that is free of the rest. A pole tries six
    // places at most, two for each of the heap, the local thing and the other.
    let free = |s: f64, room: [f64; 2]| {
        let [half, deep] = room;
        open(s, room)
            && !steep(s, room)
            && [-1., 0., 1.].iter().all(|i| {
                [-1., 0., 1.].iter().all(|j| {
                    let [x, z] = at(s + i * half, j * deep);
                    land.roof_at(x, z) == f64::NEG_INFINITY
                })
            })
    };
    // The ground there, and the turn that opens toward the street, where the
    // lorry stops.
    let put = |s: f64| {
        let [x, z] = at(s, 0.);
        // On the lowest ground below it, of the pavement or beside it, so that
        // nothing hangs over a slope.
        let walk = land.paving(x, z);
        let level = |[i, j]: [f64; 2]| {
            let [x, z] = at(s + i * 0.6, j * 0.3);
            let y = if walk.is_finite() { land.paving(x, z) } else { land.ground(x, z) };
            if y.is_finite() { y } else { walk }
        };
        let low = js::min_of([[0., 0.], [-1., -1.], [1., -1.], [1., 1.], [-1., 1.]].map(level));
        let road = |q: f64| {
            let [x, z] = at(s, q);
            !land.rail_pier_clear(x, z, 0., false)
        };
        let out = if road(-2.2) && !road(2.2) { -1. } else { 1. };
        (v3(x, low, z), js::atan2(-dz * out, dx * out))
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
    /// A folding sign frame of a shop.
    Board,
    /// Two plastic stools of a market.
    Stools,
    /// A handcart, or an upright hand truck.
    Cart,
    /// A pillar of cloth kept up by a fan, lit from inside after dark.
    Pillar,
}
/// The shares of the poles are estimates.
const LEFT: [(Left, f64); 5] = [(Left::Clothes, 0.01), (Left::Scooter, 0.12), (Left::Bicycle, 0.1), (Left::Pots, 0.12), (Left::Boxes, 0.1)];
/// Stations where the photographs show much more of a thing than elsewhere, or
/// a thing the others do not have. These are drawn first, in this order, and
/// replace the common share. Estimates: the part of the station's photographs
/// that show the thing, pulled toward the average of all as they are few.
static OWN: &[(&str, Left, f64)] = &[
    // Drums with plants by a barber's (#7770, #2304), 2 of 6 photographs.
    ("제기동", Left::Pots, 0.22),
    // Parked before the shops (#47288, #47289), pots beside them (#47291).
    ("상왕십리", Left::Scooter, 0.26),
    ("상왕십리", Left::Pots, 0.24),
    // Market lanes (#3408, #3409, #27744).
    ("신당", Left::Scooter, 0.24),
    ("신당", Left::Stools, 0.29),
    // A cart and a pair of hand trucks (#3408, #5527), 2 of 11.
    ("신당", Left::Cart, 0.13),
    // One white frame, one black (#3260, #3277), 2 of 9.
    ("신용산", Left::Board, 0.18),
    // Yellow frames in the lanes (#13724, #17253), 3 of 14 with a leaning one.
    ("합정", Left::Board, 0.19),
    // On the pavement, one right by a pole (#17562, #17515, #17567), 5 of 15.
    ("남구로", Left::Board, 0.28),
    // Beside the exit (#45913, #30638), 2 of 7.
    ("삼양사거리", Left::Scooter, 0.22),
    // Before the shops (#45912, #45916), 2 of 7.
    ("삼양사거리", Left::Pillar, 0.17),
];
/// Stations with streets of houses in the photographs.
const HOMES: [&str; 5] = ["상봉", "망우", "중랑", "회기", "불암산"];

fn pick(station: &str, seed: u32) -> Option<Left> {
    let own = || OWN.iter().filter(move |o| o.0 == station).map(|o| (o.1, o.2));
    let common = LEFT
        .into_iter()
        .filter(|(kind, _)| *kind != Left::Clothes || HOMES.contains(&station))
        .filter(|(kind, _)| own().all(|o| o.0 != *kind));
    own().chain(common).find(|(kind, share)| chance(seed, 14 + *kind as u32, *share)).map(|(kind, _)| kind)
}
/// Half the length along the street and half the depth, and the way from the
/// pole to the middle.
fn room(kind: Left) -> ([f64; 2], f64) {
    match kind {
        Left::Clothes => ([0.5, 0.45], 0.95),
        Left::Scooter => ([1.12, 0.45], 1.6),
        Left::Bicycle => ([0.92, 0.38], 1.35),
        Left::Pots => ([0.72, 0.35], 1.15),
        Left::Boxes => ([0.6, 0.5], 1.05),
        Left::Board => ([0.3, 0.29], 0.7),
        Left::Stools => ([0.5, 0.25], 0.95),
        Left::Cart => ([0.86, 0.45], 1.35),
        Left::Pillar => ([0.33, 0.33], 0.9),
    }
}

type Free<'a> = &'a dyn Fn(f64, [f64; 2]) -> bool;
fn left(b: &Batch, seed: u32, site: &Site, heap: Option<f64>, free: Free<'_>, put: &dyn Fn(f64) -> (Vector3, f64)) {
    let Some(kind) = pick(site.station, seed) else { return };
    let (half, beside) = room(kind);
    let first = if seed & 8 == 0 { beside } else { -beside };
    let sides = [first, -first].into_iter().filter(|s| heap.is_none_or(|t| t * s < 0.));
    let Some(s) = sides.into_iter().find(|s| free(*s, half)) else { return };
    let (p, yaw) = put(s);
    let f = Frame::new(b, p, yaw);
    let [near, far] = [-0.36, 0.36].map(|x| f.at(x, 0., 0.));
    let along = yaw + if seed & 16 == 0 { js::PI / 2. } else { -js::PI / 2. };
    add_open(b, p, "Back street things", |b, lod: Lod| {
        match kind {
            Left::Clothes => model(b, p, yaw, seed, lod, Street::ClothesBin),
            Left::Bicycle => model(b, p, along + sway(seed, 45, LEAN), seed, lod, Street::Cycle),
            Left::Scooter => alley::model(b, p, along + sway(seed, 45, LEAN), seed, lod, Alley::Delivery),
            Left::Pots => {
                alley::model(b, near, yaw, seed, lod, Alley::Planter);
                // Its colour does not follow from that of the first.
                alley::model(b, far, yaw + 1., seed >> 7, lod, Alley::Planter)
            }
            Left::Boxes => litter(b, p, yaw + sway(seed, 45, 0.2), seed, lod, Litter::Recycling),
            // Its faces look up and down the street.
            Left::Board => things::board(b, p, along, seed, lod),
            Left::Stools => things::stools(b, p, yaw, seed, lod),
            Left::Cart => things::cart(b, p, yaw, seed, lod),
            Left::Pillar => things::pillar(b, p, along, seed, lod),
        };
    });
}
