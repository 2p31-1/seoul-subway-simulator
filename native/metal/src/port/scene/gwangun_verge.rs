//! src/scene/gwangun-verge.ts
use super::ballast::ballast;
use super::geometry::*;
use super::sangbong_villas::sangbong_villas;
use super::seoul_facades::tree;
use super::verge::{FOLIAGE, VergeLand, verge_land};
use super::way::gap_at;
use crate::course::Course;
use crate::js;
use crate::material::Mat;
use crate::seoul::noise::ABSORBER;

// East side of the Gwangun University–Sangbong link, from the window view
// DRWXtPhUCZU 00:30–03:30. Metres run from Gwangun University and are read
// from the running time, so ends and offsets are estimates.
const SHRUBS: [[f64; 2]; 4] = [[86., 515.], [665., 708.], [1150., 1290.], [1545., 2107.]];
const PINES: [[f64; 2]; 3] = [[390., 515.], [1545., 2107.], [2445., 2635.]];
/// Just short of the stream bridge, whose yellow rail follows it in the view.
const HUT: f64 = 985.;
/// Louvres on the green sheds (04:09 in the video).
const VENTS: [f64; 4] = [2321., 2323.4, 2328.6, 2331.];
/// Teal frame over the road beside the line, with a screen along its back
/// (02:24-02:45). It replaces the low wall of the cutting.
const COVER: [f64; 2] = [1150., 1470.];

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
    // Profiles read outwards from the line, above the ground there.
    let strip = |key: Mat, points: &[[f64; 2]], color: u32, tile: f64| {
        let mut p: Vec<ProfilePoint> = points.iter().map(|&[x, y]| P(side * x, y)).collect();
        for _ in 0..2 {
            let line = Sweep { shift: Some(&edge), uv_origin: from, height: Some(&height), ..Sweep::default() };
            b.sweep_with(key, a, z, &p, color, tile, 4., line);
            p.reverse();
        }
    };
    let teal = 0x3f9c86;
    // A siding on ballast runs below the roof (02:39), weeds grow along the
    // foot of the posts.
    strip(Mat::BASE, &[[2.6, -9.], [3.3, 0.06], [4.6, 0.06]], 0x6f6d56, 2.6);
    strip(ballast(&b.kit), &[[4.5, 0.06], [5., 0.3], [8.2, 0.3], [8.7, 0.06], [10., 0.06]], 0xffffff, 2.6);
    for x in [5.86, 7.295] {
        strip(Mat::STEEL, &[[x - 0.035, 0.34], [x - 0.035, 0.5], [x + 0.035, 0.5], [x + 0.035, 0.34]], 0x7a6a5c, 2.6);
    }
    strip(ABSORBER, &[[9.5, 0.1], [9.5, 3.2]], 0xb7b39f, 2.3);
    strip(Mat::STEEL, &[[9.7, 3.2], [9.7, 6.3]], 0x8f9a8c, 2.6);
    strip(Mat::STEEL, &[[3.2, 6.15], [6.4, 6.95], [9.9, 6.3]], 0x9aa79b, 2.6);
    strip(Mat::STEEL, &[[3.45, 5.95], [3.45, 6.2]], teal, 2.6);
    for y in [3.25, 4.8] {
        strip(Mat::STEEL, &[[9.6, y], [9.6, y + 0.12]], teal, 2.6);
    }
    for i in js::upto(js::ceil(lo / 0.65), f64::INFINITY, 1.).take_while(|i| i * 0.65 < hi) {
        let d = from + c.dir * i * 0.65;
        b.box_(Mat::BASE, d, edge(d) + side * 6.58, floor(d) + 0.29, 2.4, 0.12, 0.24, 0x8b867b);
    }
    for i in js::upto(js::ceil(lo / 2.5), f64::INFINITY, 1.).take_while(|i| i * 2.5 < hi) {
        let d = from + c.dir * i * 2.5;
        let (x, y) = (|o: f64| edge(d) + side * o, floor(d));
        b.box_(Mat::STEEL, d, x(9.4), y + 1.65, 0.12, 3.2, 0.14, 0x8d9486);
        if i % 3. != 0. {
            continue;
        }
        b.box_(Mat::PAINT, d, x(3.45), y + 3., 0.24, 6.2, 0.24, teal);
        b.box_(Mat::PAINT, d, x(9.55), y + 4.7, 0.18, 3.2, 0.2, teal);
        b.rod(Mat::PAINT, b.coord(d, x(3.45), y + 6.05), b.coord(d, x(6.4), y + 6.8), 0.09, teal, 0.);
        b.rod(Mat::PAINT, b.coord(d, x(6.4), y + 6.8), b.coord(d, x(9.6), y + 6.15), 0.09, teal, 0.);
        b.rod(Mat::PAINT, b.coord(d, x(3.45), y + 5.1), b.coord(d, x(4.6), y + 6.3), 0.06, teal, 0.);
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
                        let offset = if wild { 2.24 + rng.next() * 0.06 } else { 2.62 + rng.next() * 0.12 };
                        let height = least + rng.next() * spread;
                        plant(u + k, offset, height, if wild { 0.78 + rng.next() * 0.2 } else { 1.25 + rng.next() * 0.4 }, &rng, true);
                    }
                }
                if rng.next() < tall {
                    let offset = if wild { 2.32 } else { 2.95 + rng.next() * 0.15 };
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
            let (d, x) = place(u, 2.33);
            b.box_(Mat::STEEL, d, x, 1.72, 0.16, 0.62, 0.95, 0x2a7c6e);
            for i in js::range(0., 5.) {
                b.box_(Mat::STEEL, d, place(u, 2.24).1, 1.5 + i * 0.11, 0.05, 0.05, 0.85, 0x1d5c51);
            }
        }
    }
    if near <= HUT && far > HUT {
        equipment(b, &place);
        if green {
            for (u, offset, h) in [(-9., 12.5, 8.4), (-12.5, 13.5, 7.6), (-16., 12.2, 8.9)] {
                plant(HUT + u, offset, h, h * 0.62, &random(HUT + u * 7.), false);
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
    let (d, x) = place(HUT, 6.9);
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
        let (d, x) = place(HUT + u, 4.5);
        b.box_(Mat::CEMENT, d, x, base + 0.02, 0.8, 0.24, w + 0.16, 0xa3a199);
        b.box_(Mat::STEEL, d, x, base + h / 2. + 0.12, 0.62, h, w, color);
        b.box_(Mat::STEEL, d, x, base + h + 0.15, 0.7, 0.07, w + 0.08, color);
    }
    let wire = 0x5fbf5a;
    for i in js::range_to(0., 5.) {
        let (d, x) = place(HUT - 1.8 + i * 1.5, 5.05);
        b.box_(Mat::PAINT, d, x, base + 0.95, 0.05, 1.95, 0.05, wire);
    }
    let (d, x) = place(HUT + 1.95, 5.05);
    for y in js::upto(0.2, 1.9, 0.24) {
        b.box_(Mat::PAINT, d, x, base + y, 0.02, 0.02, 7.5, wire);
    }
}
