//! Singil (138): the green stone building over the tracks beside the bridge of
//! Yeongdeungpo-ro, photographs 19251, 19252, 26981, 29037, 41157 and 42754.
//!
//! Pale green plates with dark green bands, two rows of windows, a glass roof
//! on posts over way in 1 in the south and a recess two storeys high for way
//! in 2 in the west. The plan is OSM 315262460 in map coordinates without the
//! three arms to the platforms, which are not built. Heights are scaled by the
//! doors. The square of the photographs lies about 1 m below the floor. The
//! terrain here is two storeys lower, so the wall goes on down to it before the
//! outer road, with a second pair of doors. That part is made up.
use super::street_face::{StreetFace, chord, cut_letters, entrance_board, panels};
use crate::course::Frame;
use crate::geom::*;
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::*;
use crate::scene::platform_finish::ROOF_DECK;
use crate::scene::verge::verge_land;

const PANEL: Mat = mat("front-panel");
const STONE: u32 = 0xb4c8b8;
const JOINT: u32 = 0x87998c;
const BAND: u32 = 0x3b6a66;
const PANE: u32 = 0x3c4f55;
const FRAME: u32 = 0x59686a;
/// Floor over the rails, underside of it, edge of the roof over the floor.
const FLOOR: f64 = 7.15;
const THICK: f64 = 0.6;
const TOP: f64 = 8.4;
/// Front of the storeys below, from the south wall.
const OUT: f64 = 10.;
/// Middle of way in 1 along the south wall.
const DOOR: f64 = -7.;

/// Corners, each side from the left hand of somebody outside.
const PLAN: [[f64; 2]; 5] = [[-5351.4, 5412.2], [-5389.5, 5407.8], [-5395.2, 5436.2], [-5390.5, 5448.9], [-5362., 5455.]];
fn side<const I: usize>(t: f64) -> Frame {
    chord(PLAN[I], PLAN[(I + 1) % PLAN.len()], t)
}
const SIDES: [fn(f64) -> Frame; 5] = [side::<0>, side::<1>, side::<2>, side::<3>, side::<4>];

/// `rail` is the level of the rails at the platforms.
pub fn singil_front(b: &Batch, rail: f64) {
    let Some(land) = verge_land(&b.course) else { return };
    let Some(ground) = land.ground.as_ref() else { return };
    let floor = rail + FLOOR;
    for (i, axis) in SIDES.into_iter().enumerate() {
        let ([px, pz], [qx, qz]) = (PLAN[i], PLAN[(i + 1) % PLAN.len()]);
        let half = js::hypot(&[qx - px, qz - pz]) / 2.;
        b.on_axis(axis, || {
            if let Some(mut f) = StreetFace::on_map(b) {
                f.level = floor;
                match i {
                    1 => west(&f, half),
                    3 => south(&f, half),
                    _ => {
                        wall(&f, [-half, half], 0., TOP);
                        windows(&f, [-half + 1.5, half - 1.5], 0.);
                    }
                }
            }
        });
    }
    let mut plan: Vec<_> = PLAN.iter().map(|&[x, z]| v2(x, z)).collect();
    for corners in triangulate_shape(&mut plan, &mut []) {
        let [p, q, r] = corners.map(|i| plan[i]);
        let at = |p: Vector2, y: f64| v3(p.x, floor + y, p.y);
        b.quad(ROOF_DECK, at(p, TOP - 0.5), at(q, TOP - 0.5), at(r, TOP - 0.5), at(r, TOP - 0.5), 0x7f9187, 2.4);
        for [p, q] in [[p, q], [q, p]] {
            b.quad(Mat::BASE, at(p, -THICK), at(q, -THICK), at(r, -THICK), at(r, -THICK), 0x9a9d99, 2.4);
        }
    }
    // Columns where the map leaves room between the roads.
    for [x, z] in [[-5389., 5424.9], [-5389.5, 5438.], [-5374., 5427.4], [-5374.5, 5441.2], [-5359., 5430.2], [-5360., 5444.8]] {
        if land.rail_pier_clear.as_ref().is_some_and(|clear| clear(x, z, 2.6)) {
            let foot = ground(x, z) - 0.5;
            let head = floor - THICK;
            b.solid(&UNITS.pillar, Mat::BASE, x, (foot + head) / 2., z, 0.9, head - foot, 0.9, 0xb7b9b4, 0.);
        }
    }
}
/// Plates with the two dark bands and the coping, from under the floor.
fn wall(f: &StreetFace, [a, z]: [f64; 2], v: f64, top: f64) {
    panels(f, [a, z], v, [-THICK, top], [2.4, 1.05], STONE, JOINT);
    for y in [3.55, top - 0.62] {
        f.slab(PANEL, [a, z], [v - 0.1, v + 0.03], [y, y + 0.34], BAND);
    }
    f.slab(PANEL, [a - 0.05, z + 0.05], [v - 0.45, v + 0.08], [top - 0.12, top + 0.1], BAND);
}
/// Tall windows below and nearly square ones above, in every other bay.
fn windows(f: &StreetFace, [a, z]: [f64; 2], v: f64) {
    let n = js::max(1., js::round((z - a) / 4.4));
    for i in js::range(0., n) {
        let mid = a + (z - a) * (i + 0.5) / n;
        for [low, high] in [[0.7, 3.4], [5.0, 6.7]] {
            f.slab(f.glass(), [mid - 0.95, mid + 0.95], [v, v + 0.03], [low, high], PANE);
            f.slab(Mat::PAINT, [mid - 0.03, mid + 0.03], [v + 0.03, v + 0.06], [low, high], FRAME);
            for y in [low, high] {
                f.slab(Mat::PAINT, [mid - 1., mid + 1.], [v, v + 0.07], [y - 0.05, y + 0.05], FRAME);
            }
            for a in [mid - 0.97, mid + 0.97] {
                f.slab(Mat::PAINT, [a - 0.03, a + 0.03], [v, v + 0.07], [low, high], FRAME);
            }
        }
    }
}
/// Dark box with the name on the roof.
fn name_box(f: &StreetFace, mid: f64, [w, h]: [f64; 2]) {
    f.slab(PANEL, [mid - w / 2., mid + w / 2.], [-3.6, -0.5], [TOP - 0.5, TOP + h], 0x55716e);
    let wide = w * 0.76;
    f.slab(Mat::BASE, [mid - wide / 2., mid + wide / 2.], [-0.5, -0.42], [TOP + 0.3, TOP + h - 0.15], 0x4a5558);
    for y in js::upto(TOP + 0.45, TOP + h - 0.2, 0.22) {
        f.slab(Mat::BASE, [mid - wide / 2., mid + wide / 2.], [-0.42, -0.36], [y, y + 0.09], 0x77858a);
    }
    let name = cut_letters(f.b, "singil-letters", [1024., 416.], &[("신길역", 0.36, 0.6, 0.2, 0x2f55a4), ("Singil Station 新吉驛", 0.87, 0.2, 0., 0x2f55a4)]);
    f.letters(name, mid, -0.18, TOP + h / 2. + 0.08, h * 2.1, h * 2.1 * 416. / 1024., 0.12);
}
fn board(f: &StreetFace, mid: f64, v: f64, y: f64, w: f64, exit: &str) {
    let id = if exit == "1" { "singil-way-in-1" } else { "singil-way-in-2" };
    let sign = entrance_board(f.b, id, &[("138", "#2a62b8")], ["신길", "Singil", "新吉"], exit);
    let h = w * 176. / 1536.;
    f.box_(Mat::PAINT, mid, v + 0.06, y, w + 0.2, h + 0.08, 0.12, 0x1d4f9e);
    f.sign(sign, mid, v + 0.13, y, w, h);
}
fn rail(f: &StreetFace, p: [f64; 2], q: [f64; 2]) {
    let n = js::max(1., js::round(js::hypot(&[q[0] - p[0], q[1] - p[1]]) / 1.5));
    for y in [0.25, 1.1] {
        f.rod([p[0], p[1], y], [q[0], q[1], y], 0.03, 0xaeb4b4);
    }
    for i in js::range_to(0., n) {
        let [a, v] = [0, 1].map(|j| p[j] + (q[j] - p[j]) * i / n);
        f.pole(Mat::STEEL, a, v, [0., 1.12], 0.03, 0xaeb4b4);
    }
}
/// The side to the square: windows, a strip of coloured tiles, way in 1.
fn south(f: &StreetFace, half: f64) {
    let (p, q) = (DOOR - 3.2, DOOR + 3.2);
    for span in [[-half, p], [q, half]] {
        panels(f, span, 0., [-THICK, TOP], [2.4, 1.05], STONE, JOINT);
    }
    f.slab(PANEL, [p, q], [-0.4, 0.], [3.3, TOP], STONE);
    f.slab(PANEL, [p, q], [-0.4, 0.], [-THICK, 0.], STONE);
    for span in [[-half, p - 0.4], [q + 0.4, half]] {
        f.slab(PANEL, span, [-0.1, 0.03], [3.55, 3.89], BAND);
    }
    f.slab(PANEL, [-half, half], [-0.1, 0.03], [TOP - 0.62, TOP - 0.28], BAND);
    f.slab(PANEL, [-half - 0.05, half + 0.05], [-0.45, 0.08], [TOP - 0.12, TOP + 0.1], BAND);
    windows(f, [-half + 0.6, p - 0.1], 0.);
    windows(f, [q + 2., half - 1.], 0.);
    f.doorway([DOOR - 1.7, DOOR + 1.7], -0.1, 2.45, 0xc3c8c8);
    for span in [[p, DOOR - 1.7], [DOOR + 1.7, q]] {
        f.glazing(span, -0.1, [0., 2.5], [1.5, 1.25], PANE, 0xc3c8c8);
    }
    f.glazing([p, q], -0.1, [2.5, 3.3], [1.6, 0.8], PANE, 0xc3c8c8);
    board(f, DOOR, 0.04, 5.0, 8.6, "1");
    name_box(f, DOOR, [9.4, 3.4]);
    // Small tiles in stripes right of the door.
    let tiles = [q + 1.6, half - 0.3];
    for (j, color) in [0xd9dcd6, 0x3f9aa0, 0xd9dcd6, 0xb5473f, 0x2f6f8a].into_iter().enumerate() {
        let y = 0.02 + j as f64 * 0.11;
        f.slab(Mat::BASE, tiles, [0., 0.02], [y, y + 0.1], color);
    }
    canopy(f, 0.);
    podium(f, half);
}
/// Barrel of glass on four posts before the doors in the wall at `at`.
fn canopy(f: &StreetFace, at: f64) {
    let (wide, out, rise) = (4.3, 4., 1.1);
    let arc = |t: f64| (DOOR + wide * t, 3.35 + rise * (1. - t * t));
    let n = 10.;
    for i in js::range(0., n) {
        let [s, t] = [i, i + 1.].map(|k| arc(-1. + 2. * k / n));
        f.quad(f.glass(), [[s.0, at + 0.1, s.1], [t.0, at + 0.1, t.1], [t.0, at + out, t.1], [s.0, at + out, s.1]], 0x8fc4ac, 1.);
        for v in [at + 0.15, at + out / 2., at + out] {
            f.rod([s.0, v, s.1], [t.0, v, t.1], 0.06, 0x8b9a96);
        }
        f.rod([s.0, at + 0.1, s.1], [s.0, at + out, s.1], 0.035, 0x8b9a96);
    }
    for a in [DOOR - wide, DOOR + wide] {
        f.rod([a, at + 0.1, 3.35], [a, at + out, 3.35], 0.07, 0x8b9a96);
        f.pole(Mat::STEEL, a, at + out - 0.2, [0., 3.35], 0.09, 0xb9c0bf);
    }
}
/// Storeys below the south wall, clear of the outer road, with a terrace before
/// way in 1 on top and doors at the level of the street.
fn podium(f: &StreetFace, half: f64) {
    let foot = f.ground(DOOR, OUT + 1.);
    let low = foot - 1.2;
    f.slab(PANEL, [-half, half], [0., 1.4], [-THICK, 0.], 0xb9b4ab);
    f.slab(PANEL, [-half, half], [1.2, 1.6], [low, 0.], STONE);
    f.slab(PANEL, [-half, half], [1.4, OUT - 0.4], [-0.3, 0.], 0xb9b4ab);
    for a in [-half, half - 0.4] {
        f.slab(PANEL, [a, a + 0.4], [1.6, OUT - 0.4], [low, 0.], STONE);
    }
    if foot > -3.4 {
        rail(f, [-half, OUT - 0.2], [half, OUT - 0.2]);
        return;
    }
    let (p, q) = (DOOR - 3.2, DOOR + 3.2);
    let head = foot + 3.3;
    for span in [[-half, p], [q, half]] {
        panels(f, span, OUT, [low, head], [2.4, 1.05], STONE, JOINT);
    }
    panels(f, [-half, half], OUT, [head, 0.], [2.4, 1.05], STONE, JOINT);
    for y in [head + 0.3, -0.5] {
        f.slab(PANEL, [-half, half], [OUT - 0.1, OUT + 0.03], [y, y + 0.34], BAND);
    }
    if foot < -6. {
        // One row of the upper windows between the bands.
        let n = 6.;
        for i in js::range(0., n) {
            let mid = -half + 2.4 + (2. * half - 4.8) * i / (n - 1.);
            let y = (head - 0.5 + 0.64) / 2.;
            f.slab(f.glass(), [mid - 0.95, mid + 0.95], [OUT, OUT + 0.03], [y - 0.8, y + 0.8], PANE);
            f.slab(Mat::PAINT, [mid - 0.03, mid + 0.03], [OUT + 0.03, OUT + 0.06], [y - 0.8, y + 0.8], FRAME);
            f.slab(Mat::PAINT, [mid - 1.05, mid + 1.05], [OUT, OUT + 0.08], [y - 0.9, y - 0.8], FRAME);
        }
    }
    // The helpers for doors stand on the paving.
    let Some(mut street) = StreetFace::on_map(f.b) else { return };
    street.level = f.level + foot;
    street.doorway([DOOR - 1.7, DOOR + 1.7], OUT - 0.2, 2.45, 0xc3c8c8);
    for span in [[p, DOOR - 1.7], [DOOR + 1.7, q]] {
        street.glazing(span, OUT - 0.2, [0., 2.5], [1.5, 1.25], PANE, 0xc3c8c8);
    }
    street.glazing([p, q], OUT - 0.2, [2.5, 3.3], [1.6, 0.8], PANE, 0xc3c8c8);
    board(&street, DOOR, OUT + 0.04, 4.1, 5.6, "1");
    canopy(&street, OUT);
    rail(f, [-half, OUT - 0.2], [half, OUT - 0.2]);
    for a in [-half + 0.1, half - 0.1] {
        rail(f, [a, 0.2], [a, OUT - 0.2]);
    }
}
/// The side to the bridge: a taller middle with the recess of way in 2, open
/// on both sides of a pier, on a deck at the level of the floor.
fn west(f: &StreetFace, half: f64) {
    let (l, r, high, out) = (-6.6, 6.6, TOP + 2.2, 1.6);
    wall(f, [-half, l], 0., TOP);
    wall(f, [r, half], 0., TOP);
    windows(f, [-half + 1., l - 0.6], 0.);
    windows(f, [r + 0.6, half - 0.6], 0.);
    let (p, q, head) = (l + 1.6, r - 1.6, 4.6);
    for span in [[l, p], [q, r]] {
        panels(f, span, out, [-THICK, head], [1.6, 1.05], STONE, JOINT);
    }
    panels(f, [l, r], out, [head, high], [2.2, 1.05], STONE, JOINT);
    for y in [head + 1.45, high - 0.6] {
        f.slab(PANEL, [l, r], [out - 0.1, out + 0.03], [y, y + 0.34], BAND);
    }
    f.slab(PANEL, [l - 0.05, r + 0.05], [out - 0.45, out + 0.08], [high - 0.12, high + 0.1], BAND);
    for a in [l, r - 0.4] {
        f.slab(PANEL, [a, a + 0.4], [-6., out - 0.4], [-THICK, high], STONE);
    }
    f.slab(PANEL, [l, r], [-6., -5.6], [TOP - 0.6, high], STONE);
    f.quad(ROOF_DECK, [[l, -6., high - 0.3], [r, -6., high - 0.3], [r, out, high - 0.3], [l, out, high - 0.3]], 0x7f9187, 2.4);
    // Row of small windows over the board.
    for i in js::range(0., 7.) {
        let a = l + 1.9 + i * (r - l - 3.8) / 6.;
        f.slab(f.glass(), [a - 0.55, a + 0.55], [out, out + 0.03], [head + 2.5, head + 3.7], PANE);
    }
    board(f, 0., out, head + 0.75, 10.4, "2");
    // Blue box with the name on the roof.
    f.box_(Mat::PAINT, 0., 0.4, high + 1.55, 6.2, 2.7, 0.5, 0x3a83b5);
    let name = cut_letters(f.b, "singil-west", [1024., 416.], &[("신길역", 0.38, 0.6, 0.12, 0xf4f6f6), ("Singil Station 新吉驛", 0.86, 0.17, 0., 0xf4f6f6)]);
    f.sign(name, 0., 0.67, high + 1.55, 5.6, 2.275);
    // Recess: ceiling, pier, glass and doors at its back.
    f.slab(PANEL, [p, q], [-1.6, out - 0.4], [head, head + 0.1], 0xd5d8d3);
    f.slab(Mat::DIM, [p + 0.6, q - 0.6], [-0.4, -0.2], [head - 0.02, head], 0xf3ead2);
    f.slab(PANEL, [-0.55, 0.55], [out - 1.1, out], [-0.1, head], STONE);
    for a in [p, q - 0.1] {
        f.slab(PANEL, [a, a + 0.1], [-1.6, out - 0.4], [0., head], STONE);
    }
    for [a, z] in [[p, -0.2], [0.2, q]] {
        let mid = (a + z) / 2.;
        f.doorway([mid - 1.5, mid + 1.5], -1.5, 2.45, 0xc3c8c8);
        for span in [[a, mid - 1.5], [mid + 1.5, z]] {
            f.glazing(span, -1.5, [0., 2.5], [1., 1.25], PANE, 0xc3c8c8);
        }
        f.glazing([a, z], -1.5, [2.5, head], [1.4, 1.05], PANE, 0xc3c8c8);
    }
    f.slab(PANEL, [p, q], [-1.6, 0.], [-THICK, 0.], 0xaaa79f);
    // Deck towards the bridge.
    let deck = 7.;
    f.slab(PANEL, [-half, half], [0., deck], [-THICK, 0.], 0xaaa79f);
    f.slab(Mat::BASE, [-half, half], [deck - 1.5, deck - 1.2], [0., 0.012], 0xd9b23a);
    for a in [-half, half] {
        rail(f, [a, 0.1], [a, deck]);
    }
    rail(f, [-half, deck], [half, deck]);
}
