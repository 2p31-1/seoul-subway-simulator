//! Refuse put out beside the street lamps, between the kerb and the tactile
//! strip, and the posts at the ends of the crossings.
use super::super::street_kr::{Street, model};
use super::*;
use crate::scene::street_walkers::Side;

/// Top of the paving above the road (see `SIDEWALK` in seoul_roads.rs).
const PAVING: f64 = 0.135;
/// The tactile strip starts 1.475 m from the edge of the road. A heap is
/// 1.0 m deep, so that it takes 0.23–1.23 m.
const HEAP: f64 = 0.73;
/// Half its width, with the late bag on the end.
const HALF: f64 = 0.95;
/// From the lamp to the middle of a heap. Trees keep 2.34 m from the lamp.
const BESIDE: f64 = 1.3;
/// The share of the lamps with a heap at a station of the common kind, est.
const REFUSE: f64 = 0.25;
/// Main streets of this width are kept clear in all the photographs.
const MAIN: f64 = 12.;

/// Whether something that takes `half` to each side of `d` comes near the
/// blocks of any crossing of the row, which reach 1.78 m from its middle.
pub(crate) fn on_crossing(walks: &[f64], d: f64, half: f64) -> bool {
    walks.iter().any(|t| js::abs(d - t) < 1.9 + half)
}

/// Called once for each side of a street, after its lamps and trees.
pub(crate) fn along(b: &Batch, walk: &Side<'_>) {
    local::by_kerb(b, walk, PAVING);
    surface::walk_lid(b, walk, PAVING);
    // Narrow walks have no room beside the people.
    if walk.footpath || walk.side <= 2. || walk.width >= MAIN || !walk.lamp_at.is_finite() {
        return;
    }
    let lamp = (walk.at)(walk.lamp_at, walk.edge, 0.);
    let seed = seed(lamp);
    if !site(lamp).is_some_and(|s| chance(seed, 5, REFUSE * s.refuse)) {
        return;
    }
    let free = |t: f64| {
        t - HALF > walk.from
            && t + HALF < walk.to
            && js::abs(t - walk.crossing_at) > 4.1
            && !(walk.blocked)(t, HALF + 0.3)
            && [-HALF, 0., HALF].iter().all(|d| (walk.clear)((walk.at)(t + d, walk.edge + walk.sign * HEAP, 0.), 0.5))
    };
    let Some(t) = [BESIDE, -BESIDE].map(|d| walk.lamp_at + d).into_iter().find(|t| free(*t)) else { return };
    let p = (walk.at)(t, walk.edge + walk.sign * HEAP, PAVING);
    // Open toward the road, where the lorry stops.
    let road = (walk.at)(t, walk.edge, PAVING);
    let yaw = js::atan2(road.x - p.x, road.z - p.z);
    add_detail(b, p, "Kerbside refuse", |b, lod: Lod| {
        model(b, p, yaw, seed, lod, Street::Bags);
    });
}

/// Posts beside the warning blocks of a crossing, which reach 1.78 m to each
/// side of its middle. From there the photographs have two to five black
/// posts, 0.5 m from the kerb and a little over 1 m apart.
const POSTS: [f64; 2] = [1.9, 3.05];
const POST: f64 = 0.5;
/// `at` gives the paving at a distance along the kerb and one from it. False
/// leaves the crossing to the host.
pub(crate) fn crossing(b: &Batch, at: &dyn Fn(f64, f64) -> Vector3, free: &dyn Fn(f64, Vector3) -> bool) -> bool {
    #[cfg(test)]
    if super::super::BARE.get() {
        return false;
    }
    let middle = at(0., POST);
    let Some(site) = site(middle) else { return false };
    let seed = seed(middle);
    // The inner pair comes and goes as one.
    let pair = chance(seed, 6, 0.9 * site.posts);
    let row: Vec<Vector3> = [-1., 1.]
        .into_iter()
        .flat_map(|s| [(s * POSTS[0], pair), (s * POSTS[1], pair && chance(seed, if s > 0. { 7 } else { 8 }, 0.55 * site.posts))])
        .filter(|(_, stands)| *stands)
        .map(|(t, _)| (t, at(t, POST)))
        .filter(|(t, p)| free(*t, *p))
        .map(|(_, p)| p)
        .collect();
    if !row.is_empty() {
        add_detail(b, middle, "Crossing posts", |b, lod: Lod| {
            for p in &row {
                model(b, *p, 0., seed, lod, Street::BollardRubber);
            }
        });
    }
    true
}
