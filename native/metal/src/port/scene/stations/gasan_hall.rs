//! src/scene/stations/gasan-hall.ts
use super::gyeongin_halls::{Hall, Lift};
use super::hall_front::{barrel_stair, lift_tower};
use crate::geom::Vector3;
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::Batch;

// Gasan Digital Complex: the east front along the road (#19867, #26987,
// #19262, #19868) and the west side on posts (#19263, #27808). u runs from the
// stopping centre towards Sinchang. Both lie within the OSM footprint; heights
// are estimates from the doors and people in the photographs.
const FRONT_PANEL: Mat = mat("front-panel");
const CREAM: u32 = 0xd6cdb6;
const PANEL: u32 = 0xcdbfae;
const SASH: u32 = 0xc6c791;
const GLASS: u32 = 0x4f9184;
const GROUND: f64 = -1.7;
/// Cover over the stairs: low towards Sinchang, up to the lift, down again.
const COVER: [[f64; 2]; 7] = [[38.4, 4.9], [33.5, 4.9], [24.5, 7.7], [21.5, 7.7], [13.2, 10.7], [11., 10.7], [3.2, 8.2]];
/// Street line, and the wall behind the round cover of exit 1.
const STREET: f64 = 21.2;
const BACK: f64 = 17.2;
const MOUTH: f64 = 3.2;
const NORTH: f64 = -17.4;

#[allow(clippy::too_many_arguments)]
pub fn gasan_street(b: &Batch, centre: f64, way: f64, s: f64, hall: &Hall, axis: &dyn Fn(f64) -> f64, band: Option<Mat>) {
    let inner = js::abs(if (s < 0.) == (way > 0.) { hall.left } else { hall.right }) + 0.15;
    let at = |u: f64, x: f64, y: f64| b.coord(centre + way * u, axis(centre + way * u) + s * x, y);
    let both = |key: Mat, p: [Vector3; 4], color: u32, tile: f64| {
        b.quad(key, p[0], p[1], p[2], p[3], color, tile);
        b.quad(key, p[3], p[2], p[1], p[0], color, tile);
    };
    let post = |u: f64, x: f64, low: f64, high: f64, w: f64| {
        let d = centre + way * u;
        b.box_(FRONT_PANEL, d, axis(d) + s * x, (low + high) / 2., w, high - low, w, CREAM);
    };
    let deep = GROUND - 0.6;
    for pair in COVER.windows(2) {
        let ([u, y], [v, h]) = (pair[0], pair[1]);
        for [x, o] in [[STREET, 1.], [inner, -1.]] {
            // Heights are over the ground, or from the edge of the cover.
            let strip = |low: f64, high: f64, out: f64, key: Mat, color: u32, foot: bool| {
                let [p, q] = [y, h].map(|y| if foot { low } else { y + low });
                let x = x + o * out;
                both(key, [at(u, x, p), at(v, x, q), at(v, x, h + high), at(u, x, y + high)], color, 2.4);
            };
            strip(deep, -2.95, 0., FRONT_PANEL, PANEL, true);
            strip(-3.05, -1.75, 0.1, Mat::BASE, SASH, false);
            strip(-1.75, -0.3, -0.25, Mat::BASE, 0x2c3131, false);
            strip(-0.42, 0.06, 0.5, Mat::BASE, CREAM, false);
        }
        let (l, r) = (STREET + 0.5, inner - 0.5);
        both(Mat::BASE, [at(u, l, y + 0.06), at(v, l, h + 0.06), at(v, r, h + 0.06), at(u, r, y + 0.06)], CREAM, 1.);
        both(Mat::BASE, [at(u, l, y - 0.42), at(v, l, h - 0.42), at(v, r, h - 0.42), at(u, r, y - 0.42)], 0xa9a492, 1.);
    }
    for [u, y] in COVER {
        for x in [STREET + 0.06, inner - 0.06] {
            post(u, x, deep, y - 0.4, 0.55);
        }
    }
    for [u, y] in [COVER[0], COVER[COVER.len() - 1]] {
        both(FRONT_PANEL, [at(u, inner, deep), at(u, STREET, deep), at(u, STREET, y - 0.4), at(u, inner, y - 0.4)], PANEL, 2.4);
    }
    // Small windows, and the shuttered rooms between the two lifts.
    for u in [30.5, 27., 18.5] {
        let d = centre + way * u;
        b.box_(Mat::STEEL, d, axis(d) + s * (STREET + 0.02), 0.9, 0.08, 1.1, 1.3, 0x4a565c);
    }
    let d = centre + way * 10.2;
    b.box_(Mat::STEEL, d, axis(d) + s * (STREET + 0.03), -0.35, 0.1, 2.5, 4.4, 0x8d9793);
    // Exit 1: a tall plain wall, the glazed passage on it and the round cover.
    let (sill, head) = (6.7, 10.);
    both(FRONT_PANEL, [at(MOUTH, BACK, deep), at(NORTH, BACK, deep), at(NORTH, BACK, sill), at(MOUTH, BACK, sill)], PANEL, 2.4);
    both(Mat::STEEL, [at(MOUTH, BACK, sill), at(NORTH, BACK, sill), at(NORTH, BACK, head), at(MOUTH, BACK, head)], GLASS, 1.);
    for u in [NORTH, MOUTH] {
        both(FRONT_PANEL, [at(u, inner, deep), at(u, BACK, deep), at(u, BACK, sill), at(u, inner, sill)], PANEL, 2.4);
        both(Mat::STEEL, [at(u, inner, sill), at(u, BACK, sill), at(u, BACK, head), at(u, inner, head)], GLASS, 1.);
    }
    // The passage beyond the end wall of the hall is closed towards the tracks.
    both(FRONT_PANEL, [at(-12., inner, deep), at(NORTH, inner, deep), at(NORTH, inner, head), at(-12., inner, head)], PANEL, 2.4);
    for i in js::range_to(0., 11.) {
        post(MOUTH + (NORTH - MOUTH) * i / 11., BACK + 0.04, sill, head, 0.1);
    }
    let rail = BACK + 0.06;
    for y in [6.75, 8.4, 9.95] {
        let p = [at(MOUTH, rail, y - 0.06), at(NORTH, rail, y - 0.06), at(NORTH, rail, y + 0.06), at(MOUTH, rail, y + 0.06)];
        both(Mat::BASE, p, 0xe0e3de, 1.);
    }
    let (from, to) = (MOUTH + 0.3, NORTH - 0.3);
    let (near, far) = (inner - 0.2, BACK + 0.4);
    for y in [10.02, 10.3] {
        both(Mat::BASE, [at(from, near, y), at(to, near, y), at(to, far, y), at(from, far, y)], CREAM, 1.);
    }
    both(Mat::BASE, [at(from, far, 10.02), at(to, far, 10.02), at(to, far, 10.3), at(from, far, 10.3)], CREAM, 1.);
    // Plain wall below the round cover, towards the road.
    let face = STREET - 0.05;
    both(FRONT_PANEL, [at(MOUTH - 1.2, face, deep), at(NORTH, face, deep), at(NORTH, face, 6.6), at(NORTH + 2., face, 6.6)], PANEL, 2.4);
    both(FRONT_PANEL, [at(NORTH, BACK, deep), at(NORTH, face, deep), at(NORTH, face, 6.6), at(NORTH, BACK, 6.6)], PANEL, 2.4);
    let over = Hall { wall: PANEL, ..*hall };
    barrel_stair(b, centre + way * (NORTH + 0.9), way, s * BACK, s, 7.62, &over, axis, band);
    for [u, rise] in [[14.8, -0.3], [6.6, 1.2]] {
        lift_tower(b, centre + way * u, s * (STREET - 1.5), s, hall, &Lift { glass: GLASS, crown: 0x6d9d92, rise }, axis);
    }
}
/// Round posts under the glazed hall over the square in the west.
#[allow(clippy::too_many_arguments)]
pub fn gasan_posts(b: &Batch, a: f64, z: f64, from: f64, to: f64, s: f64, top: f64, axis: &dyn Fn(f64) -> f64) {
    let n = js::max(1., js::round((z - a - 2.) / 6.5));
    let m = js::max(1., js::round((to - from - 1.6) / 6.));
    for i in js::range_to(0., n) {
        for j in js::range_to(0., m) {
            let d = a + 1. + (z - a - 2.) * i / n;
            b.pole(Mat::CEMENT, d, axis(d) + s * (from + 0.8 + (to - from - 1.6) * j / m), (top - 2.3) / 2., 0.36, top + 2.3, 0xbdb8ab);
        }
    }
}
