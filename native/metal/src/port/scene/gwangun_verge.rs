//! src/scene/gwangun-verge.ts
use super::geometry::*;
use super::ground_walls::ONE_WALL;
use super::sangbong_villas::sangbong_villas;
use super::seoul_facades::tree;
use super::verge::{FOLIAGE, VergeLand, acoustic_panel, verge_land};
use super::stations::neighbour::bush_beside;
use super::way::gap_at;
use crate::course::Course;
use crate::js;
use crate::lines::clamp;
use crate::material::{Mat, WEB_LOOK};

// East side of the Gwangun University–Sangbong link, from the window view
// DRWXtPhUCZU 00:30–03:30. Metres run from Gwangun University and are read
// from the running time, so ends and offsets are estimates.
const SHRUBS: [[f64; 2]; 4] = [[86., 515.], [665., 708.], [1296., 1400.], [1545., 2107.]];
const PINES: [[f64; 2]; 3] = [[390., 515.], [1545., 2107.], [2445., 2635.]];
/// Just short of the stream bridge, whose yellow rail follows it in the view.
const HUT: f64 = 985.;
/// Middle of the house. It stands between the two mains of the Gyeongwon Line, 4.4 and
/// 19 m from the east track (OSM 425371609 and 425371598).
const HOUSE: f64 = 9.9;
/// The web has the screens 2.42 m from the track, before the low wall of a cutting. Here they
/// stand this much farther out, and what belongs to their face goes with them.
const BACK: f64 = if WEB_LOOK || !ONE_WALL { 0. } else { 3.16 - 2.42 };
/// Louvres on the green sheds (04:09 in the video).
const VENTS: [f64; 4] = [2321., 2323.4, 2328.6, 2331.];
/// Teal roof over the Gyeongwon road beside the line, with a screen along its
/// back (02:18-02:51). It replaces the low wall of the cutting. The ends are
/// those of the covered part of OSM 1005092815.
const COVER: [f64; 2] = [1168., 1546.];
/// OSM 1005092815, the road below the roof, and the siding 1411448927 before it.
/// The background draws their rails.
const COVERED: [[f64; 2]; 8] = [
    [7802.7, -5281.9], [7844., -5164.8], [7871.1, -5089.9], [7881.7, -5058.7], [7890.6, -5026.5], [7899.8, -4982.], [7910.7, -4927.5],
    [7913.1, -4916.5],
];
const SIDING: [[f64; 2]; 3] = [[7815.9, -5276.1], [7819.4, -5257.3], [7850., -5166.4]];

/// Distance and offset of a spot `u` along the link, `offset` off the east track.
pub(super) type Place<'a> = &'a dyn Fn(f64, f64) -> (f64, f64);

fn origin(c: &Course) -> Option<f64> {
    if c.line.code != "KfG" {
        return None;
    }
    c.stations.iter().find(|s| s.stop.name == "광운대").map(|s| s.d)
}
pub fn gwangun_cover(c: &Course, d: f64, side: f64) -> bool {
    let Some(from) = origin(c).filter(|_| side == c.dir * c.layout_sign(d)) else { return false };
    let u = (d - from) * c.dir;
    // Nor does a wall stand before the switchgear house.
    u > COVER[0] && u < COVER[1] || js::abs(u - HUT) < 24.
}

/// Offset of a mapped road from the player's, measured across the line at `d`,
/// and whether the road has an end before that spot.
fn across(c: &Course, d: f64, road: &[[f64; 2]]) -> (f64, bool) {
    let p = c.frame(d);
    let at = |q: [f64; 2]| {
        let (x, z) = (q[0] - p.x, q[1] - p.z);
        (x * p.dx + z * p.dz, (z * p.dx - x * p.dz) * c.layout_sign(d))
    };
    let mut best = (f64::INFINITY, 0.);
    for w in road.windows(2) {
        let ((u, x), (v, y)) = (at(w[0]), at(w[1]));
        let t = (u / (u - v)).clamp(0., 1.);
        let miss = js::abs(u + (v - u) * t);
        if miss < best.0 {
            best = (miss, x + (y - x) * t);
        }
    }
    (best.1, best.0 > 0.5)
}

fn shed(b: &Batch, from: f64, near: f64, far: f64, side: f64) {
    let c = &*b.course;
    let (lo, hi) = (js::max(near, COVER[0]), js::min(far, COVER[1]));
    if hi <= lo {
        return;
    }
    let (a, z) = if c.dir > 0. { (from + lo, from + hi) } else { (from - hi, from - lo) };
    let edge = |d: f64| if side > 0. { gap_at(c, d) } else { 0. };
    let floor = |d: f64| js::max(-0.5, c.surface_level(d) - c.frame(d).y);
    let height = |d: f64, _: f64, y: f64| if y == -9. { -0.6 } else { floor(d) + y };
    // The front posts stand halfway to the siding, the back wall behind the road.
    let siding = |d: f64| {
        let (x, ended) = across(c, d, &SIDING);
        (!ended).then(|| (x - edge(d)) * side)
    };
    // Towards Sangbong the covered road itself comes within 4.1 m.
    let beside = |d: f64| js::min(siding(d).unwrap_or(f64::INFINITY), (across(c, d, &COVERED).0 - edge(d)) * side);
    let front = |d: f64| edge(d) + side * clamp(beside(d) / 2., 2., 3.);
    let back = |d: f64| across(c, d, &COVERED).0 + side * 2.5;
    // Profiles read from the front posts at 0 to the back wall at `DEEP`.
    const DEEP: f64 = 10.;
    let wide = |d: f64| (back(d) - front(d)) / DEEP;
    let across = |x: f64, d: f64| front(d) + x * wide(d);
    let strip = |key: Mat, points: &[[f64; 2]], color: u32, tile: f64| {
        let mut p: Vec<ProfilePoint> = points.iter().map(|&[x, y]| P(x, y)).collect();
        for _ in 0..2 {
            let line = Sweep { shift: Some(&front), stretch: Some(&wide), uv_origin: from, back: b.back(), height: Some(&height), ..Sweep::default() };
            b.sweep_with(key, a, z, &p, color, tile, 4., line);
            p.reverse();
        }
    };
    let teal = 0x3f9c86;
    strip(Mat::BASE, &[[-0.05, -9.], [0., 0.04], [DEEP, 0.04]], 0x6f6d56, 2.6);
    strip(acoustic_panel(b), &[[DEEP - 0.1, 0.1], [DEEP - 0.1, 3.2]], 0xb7b39f, 2.3);
    strip(Mat::STEEL, &[[DEEP, 3.2], [DEEP, 6.3]], 0x8f9a8c, 2.6);
    strip(Mat::STEEL, &[[-0.05, 6.25], [4.5, 7.15], [DEEP, 6.3]], 0x9aa79b, 2.6);
    strip(Mat::STEEL, &[[0., 6.05], [0., 6.3]], teal, 2.6);
    for y in [3.25, 4.8] {
        strip(Mat::STEEL, &[[DEEP - 0.03, y], [DEEP - 0.03, y + 0.12]], teal, 2.6);
    }
    for i in js::upto(js::ceil(lo / 2.5), f64::INFINITY, 1.).take_while(|i| i * 2.5 < hi) {
        let d = from + c.dir * i * 2.5;
        let (x, y) = (|o: f64| across(o, d), floor(d));
        b.box_(Mat::STEEL, d, x(DEEP - 0.15), y + 1.65, 0.12, 3.2, 0.14, 0x8d9486);
        if i % 3. != 0. {
            continue;
        }
        b.box_(Mat::PAINT, d, x(DEEP - 0.05), y + 4.7, 0.18, 3.2, 0.2, teal);
        b.rod(Mat::PAINT, b.coord(d, x(0.), y + 6.15), b.coord(d, x(4.5), y + 7.), 0.09, teal, 0.);
        b.rod(Mat::PAINT, b.coord(d, x(4.5), y + 7.), b.coord(d, x(DEEP), y + 6.15), 0.09, teal, 0.);
        // No post stands where the siding has not yet left the line, and only
        // every second frame reaches the ground (one post in view at a time).
        if i % 6. == 0. && siding(d).is_none_or(|o| o > 4.) {
            b.box_(Mat::PAINT, d, x(0.), y + 3.1, 0.24, 6.3, 0.24, teal);
            b.rod(Mat::PAINT, b.coord(d, x(0.), y + 5.1), b.coord(d, x(0.) + side * 1.2, y + 6.4), 0.06, teal, 0.);
        }
    }
}

pub fn gwangun_verge(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    let Some(from) = origin(c) else { return };
    let near = js::min((a - from) * c.dir, (z - from) * c.dir);
    let far = near + z - a;
    if far < SHRUBS[0][0] || near > 3870. {
        return;
    }
    let land = verge_land(c);
    let land = land.as_deref();
    shed(b, from, near, far, c.dir * c.layout_sign((a + z) / 2.));
    let place = |u: f64, offset: f64| {
        let d = from + c.dir * u;
        let s = c.dir * c.layout_sign(d);
        (d, if s > 0. { gap_at(c, d) } else { 0. } + s * offset)
    };
    if far > 3080. {
        sangbong_villas(b, near, far, &place, c.dir);
    }
    let plant = |u: f64, offset: f64, height: f64, width: f64, rng: &Random, low: bool| {
        let (d, x) = place(u, offset);
        let p = b.coord(d, x, if low { -0.5 } else { -0.9 });
        let Some(width) = (if low { bush_beside(c, d, x, width) } else { Some(width) }) else { return };
        // Tracks beside the line keep their clearance (window at 454 m).
        if land.and_then(|l| l.yard.as_ref()).is_some_and(|at| at(p.x, p.z)) {
            return;
        }
        let clear = |l: &VergeLand| (l.planting_clear)(p.x, p.z, width) && l.roof_at.as_ref().is_none_or(|at| at(p.x, p.z) == f64::NEG_INFINITY);
        if !low && !land.is_none_or(clear) {
            return;
        }
        let y = if low { p.y } else { ground(land, p.x, p.z).unwrap_or(p.y) };
        tree(b, p.x, y, p.z, height, rng, width, low);
    };
    let inside = |rows: &[[f64; 2]], u: f64| rows.iter().any(|&[lo, hi]| u >= lo && u <= hi);
    // Clipped box and low brush in front of the screens. Slots are fixed so
    // that a reloaded section keeps the same plants.
    let green = b.kit.has(FOLIAGE);
    if green {
        for i in js::upto(js::ceil(near / 1.7), f64::INFINITY, 1.).take_while(|i| i * 1.7 < far) {
            let u = i * 1.7;
            let rng = random(js::imul(i as i32, 1640531527) as f64);
            if inside(&SHRUBS, u) {
                // A nearly closed row at knee height, with a bush as tall as the wall
                // every so often (01:06). Past Seokgye it grows out (02:12).
                let wild = u > SHRUBS[3][0];
                let (least, spread, tall) = if wild { (1.5, 1.1, 0.34) } else { (1.15, 0.4, 0.13) };
                // The panels past Seokgye stand closer, so the crowns are slender there.
                for &k in if wild { &[0., 0.55, 1.1][..] } else { &[0., 0.85] } {
                    if rng.next() < 0.93 {
                        let offset = if wild { 2.24 + BACK + rng.next() * 0.06 } else { 2.62 + rng.next() * 0.12 };
                        let height = least + rng.next() * spread;
                        plant(u + k, offset, height, if wild { 0.78 + rng.next() * 0.2 } else { 1.25 + rng.next() * 0.4 }, &rng, true);
                    }
                }
                if rng.next() < tall {
                    let offset = if wild { 2.32 + BACK } else { 2.95 + rng.next() * 0.15 };
                    let height = 2.9 + rng.next() * 1.3;
                    plant(u, offset, height, if wild { 1.05 } else { 2. + rng.next() * 0.8 }, &rng, true);
                }
            }
            if inside(&PINES, u) && i % 2. == 0. {
                // Between the screen and the street behind it, wherever there is room.
                // The pines close up above the wall, twice as high as it (56183-56191).
                let width = 3.9 + rng.next() * 1.5;
                let slim = |o: f64| width * if o < 5. { 0.6 } else { 1. };
                let spot = [5.6, 4.8, 4.1, 6.6, 7.8, 9.4, 11., 12.8, 14.6].into_iter().find(|&o| {
                    let (d, x) = place(u, o);
                    let p = b.coord(d, x, 0.);
                    !b.on_street(p.x, p.z, 0.8) && land.is_none_or(|l| (l.planting_clear)(p.x, p.z, slim(o)))
                });
                if let Some(spot) = spot {
                    plant(u, spot + rng.next() * 0.2, 8.6 + rng.next() * 3.2, slim(spot), &rng, false);
                }
            }
        }
    }
    for u in VENTS {
        if near <= u && far > u {
            let (d, x) = place(u, 2.33 + BACK);
            b.box_(Mat::STEEL, d, x, 1.72, 0.16, 0.62, 0.95, 0x2a7c6e);
            for i in js::range(0., 5.) {
                b.box_(Mat::STEEL, d, place(u, 2.24 + BACK).1, 1.5 + i * 0.11, 0.05, 0.05, 0.85, 0x1d5c51);
            }
        }
    }
    if near <= HUT && far > HUT {
        equipment(b, &place);
        if green {
            for (u, offset, h) in [(-9., 11.9, 8.4), (-12.5, 12.4, 7.6), (-16., 11.7, 8.9)] {
                plant(HUT + u, offset, h, h * 0.5, &random(HUT + u * 7.), false);
            }
        }
    }
}
fn ground(land: Option<&VergeLand>, x: f64, z: f64) -> Option<f64> {
    land?.ground.as_ref().map(|at| at(x, z))
}

/// Pale green switchgear house beside the line, with cabinets and a wire
/// fence before it (01:06 of the running time above).
fn equipment(b: &Batch, place: Place) {
    let (d, x) = place(HUT, HOUSE);
    // Level with the ballast in the window view, on a deep footing.
    let base = -0.5;
    let dir = b.course.dir;
    let s = dir * b.course.layout_sign(d);
    let front = x - s * 1.45;
    b.box_(Mat::CEMENT, d, x, base - 1.4, 3.9, 3., 13., 0x9d9b93);
    b.box_(Mat::PAINT, d, x, base + 1.55, 2.9, 2.9, 10.8, 0xb4c3a3);
    b.box_(Mat::PAINT, d, x, base + 3.06, 3.2, 0.16, 11.1, 0xc9d0bd);
    for i in js::range_to(0., 9.) {
        b.box_(
            Mat::PAINT,
            d + (i / 9. - 0.5) * 10.6,
            front - s * 0.03,
            base + 1.55,
            0.05,
            2.86,
            0.07,
            0x98a688,
        );
    }
    for u in [-4.6, -0.7, 0.5, 4.4] {
        b.box_(Mat::BASE, d + dir * u, front - s * 0.03, base + 2., 0.05, 0.72, 0.4, 0x545d55);
        b.box_(Mat::STEEL, d + dir * u, front - s * 0.045, base + 1.12, 0.05, 0.14, 0.1, 0x3e4541);
    }
    for (u, h, w, color) in [
        (-4.5, 1.25, 0.95, 0x8c8f86),
        (-0.6, 1.75, 0.85, 0x59646a),
        (7.4, 2.1, 1.4, 0x57564c),
        (8.9, 1.5, 0.9, 0x9da09a),
    ] {
        let (d, x) = place(HUT + u, HOUSE - 2.4);
        b.box_(Mat::CEMENT, d, x, base + 0.02, 0.8, 0.24, w + 0.16, 0xa3a199);
        b.box_(Mat::STEEL, d, x, base + h / 2. + 0.12, 0.62, h, w, color);
        b.box_(Mat::STEEL, d, x, base + h + 0.15, 0.7, 0.07, w + 0.08, color);
    }
    let wire = 0x5fbf5a;
    for i in js::range_to(0., 5.) {
        let (d, x) = place(HUT - 1.8 + i * 1.5, HOUSE - 1.85);
        b.box_(Mat::PAINT, d, x, base + 0.95, 0.05, 1.95, 0.05, wire);
    }
    let (d, x) = place(HUT + 1.95, HOUSE - 1.85);
    for y in js::upto(0.2, 1.9, 0.24) {
        b.box_(Mat::PAINT, d, x, base + y, 0.02, 0.02, 7.5, wire);
    }
}
