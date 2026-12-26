//! Southern building of Nokcheon (117), photographs 1106, 18465, 2523, 2524 and
//! 27046: a cream hall across the tracks with two towers, and on each side a
//! long stair to the south in a tube of green sheets on mint hoops, down to
//! granite posts (way in 4 in the west, 3 in the east).
//!
//! The plan is OSM 624700674, straightened. The stairs are as high as the hall
//! of the app. The towers are read from 2523, which shows the west; the walls
//! of the east repeat them. The northern building is in nokcheon_north.rs.
use super::stair_plots::Plot;
use super::street_face::{StreetFace, chord, entrance_board};
use crate::course::Frame;
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::*;

const PANEL: Mat = mat("front-panel");
const CREAM: u32 = 0xd3cab4;
const STAIN: u32 = 0xb9b2a0;
const MINT: u32 = 0x7fc4b8;
const SHEET: u32 = 0x3b8073;
const DARK: u32 = 0x2c4a45;
const PANE: u32 = 0x4b625f;
const HALF: f64 = 17.8;
const WIDE: f64 = 3.7;
/// Head and foot of the stair, towards the mouth.
const HEAD: f64 = 0.4;
const FOOT: f64 = 17.;
/// From one outer wall to the other.
const ACROSS: f64 = 21.;

/// Outer walls, both read by somebody in front of them.
fn west(t: f64) -> Frame {
    chord(WEST.left, WEST.right, t)
}
fn east(t: f64) -> Frame {
    chord(EAST.left, EAST.right, t)
}
pub(super) const WEST: Plot = Plot { left: [6514.6, -8618.5], right: [6525.9, -8584.7], deep: WIDE };
pub(super) const EAST: Plot = Plot { left: [6545.9, -8591.2], right: [6534.5, -8625.2], deep: WIDE };
/// `floor` is the level of the hall over the tracks.
pub fn nokcheon_south(b: &Batch, floor: f64) {
    b.on_axis(west, || {
        if let Some(f) = StreetFace::on_map(b) {
            tube(&f, 1., floor - f.level, "4");
            side(&f, 1., floor - f.level);
            hall(&f, floor - f.level);
        }
    });
    b.on_axis(east, || {
        if let Some(f) = StreetFace::on_map(b) {
            tube(&f, -1., floor - f.level, "3");
            side(&f, -1., floor - f.level);
        }
    });
}
pub(super) fn span(p: f64, q: f64) -> [f64; 2] {
    [js::min(p, q), js::max(p, q)]
}
/// Stair below a barrel of sheets on hoops. Lengths `t` run from the hall to
/// the mouth, on the side `s` of the front; `low` is the paving at the foot.
pub(super) struct Barrel {
    pub s: f64,
    pub wide: f64,
    /// Height of the crown over the springing.
    pub crown: f64,
    pub head: f64,
    pub foot: f64,
    /// Where the sheets end.
    pub end: f64,
    pub low: f64,
    pub high: f64,
    pub sheet: u32,
    pub hoop: u32,
    pub wall: u32,
}
impl Barrel {
    fn y(&self, t: f64) -> f64 {
        self.low + (self.high - self.low) * js::max(0., js::min(1., (self.foot - t) / (self.foot - self.head)))
    }
    /// Point `j` of 12 of a hoop: distance from the wall and height.
    fn arc(&self, j: f64) -> [f64; 2] {
        let k = PI * j / 12.;
        [-self.wide / 2. + (self.wide / 2. + 0.05) * js::cos(k), 2.1 + self.crown * js::sin(k)]
    }
    pub fn draw(&self, f: &StreetFace) {
        let &Self { s, wide, head, foot, end, low, high, sheet, hoop, wall, .. } = self;
        let y = |t: f64| self.y(t);
        let arc = |j: f64| self.arc(j);
        let mid = -wide / 2.;
        let n = js::round((end - head + 0.6) / 1.286);
        let at = |i: f64| head - 0.6 + (end - head + 0.6) * i / n;
        for i in js::range(0., n) {
            let (p, q) = (at(i), at(i + 1.));
            let (a, z) = (s * p, s * q);
            for j in js::range(0., 12.) {
                let ([u, g], [v, h]) = (arc(j), arc(j + 1.));
                f.quad(f.glass(), [[a, u, y(p) + g], [z, u, y(q) + g], [z, v, y(q) + h], [a, v, y(p) + h]], sheet, 2.4);
                f.rod([a, u, y(p) + g], [a, v, y(p) + h], 0.055, hoop);
                if j > 0. && (j as i32) % 3 == 0 {
                    f.rod([a, u, y(p) + g], [z, u, y(q) + g], 0.03, 0x4f9a8d);
                }
            }
            for v in [0., -wide] {
                let strip = |low: f64, up: f64, key: Mat, color: u32| {
                    f.quad(key, [[a, v, y(p) + low], [z, v, y(q) + low], [z, v, y(q) + up], [a, v, y(p) + up]], color, 2.4);
                };
                strip(1., 2.1, f.glass(), 0x8fb0a6);
                strip(-0.7, 1., PANEL, wall);
                // Panes in two rows of dark frames behind the hoops.
                for o in [1., 1.55, 2.1] {
                    f.rod([a, v, y(p) + o], [z, v, y(q) + o], 0.04, DARK);
                }
                f.rod([a, v, y(p) + 1.], [a, v, y(p) + 2.1], 0.055, hoop);
                f.rod([(a + z) / 2., v, (y(p) + y(q)) / 2. + 1.], [(a + z) / 2., v, (y(p) + y(q)) / 2. + 2.1], 0.035, DARK);
                // Concrete down to the ground, set back a little.
                let w = if v == 0. { -0.12 } else { v + 0.12 };
                let base = js::min(f.ground(a, w), f.ground(z, w)) - 0.6;
                f.quad(PANEL, [[a, w, base], [z, w, base], [z, w, y(q) - 0.6], [a, w, y(p) - 0.6]], wall, 2.4);
                f.rod([a, v, y(p) - 0.7], [z, v, y(q) - 0.7], 0.08, CREAM);
            }
        }
        let count = js::max(1., js::round((high - low) / 0.165));
        let go = (foot - head) / count;
        for i in js::range(0., count) {
            let t = foot - (i + 0.5) * go;
            let top = low + (i + 1.) * (high - low) / count;
            f.box_(Mat::BASE, s * t, mid, top - 0.15, go + 0.02, 0.3, wide - 0.3, 0xb3aa98);
            f.box_(Mat::PAINT, s * (t + go / 2. - 0.03), mid, top + 0.004, 0.04, 0.012, wide - 0.4, 0xd8d8d2);
        }
        f.slab(PANEL, span(s * (head - 0.7), s * head), [-wide, 0.], [high - 0.4, high], 0xaaa69d);
    }
}
/// Covered stair with its mouth on the side `s`.
fn tube(f: &StreetFace, s: f64, high: f64, exit: &str) {
    let mid = -WIDE / 2.;
    let stair = Barrel { s, wide: WIDE, crown: 1.75, head: HEAD, foot: FOOT, end: HALF, low: 0., high, sheet: SHEET, hoop: MINT, wall: STAIN };
    stair.draw(f);
    let arc = |j: f64| stair.arc(j);
    // Brick along one side of the steps under two rails.
    let v = if s > 0. { -0.32 } else { -WIDE + 0.32 };
    for o in [-0.1, 0.1] {
        f.quad(PANEL, [[s * HEAD, v + o, high], [s * FOOT, v + o, 0.], [s * FOOT, v + o, 0.85], [s * HEAD, v + o, high + 0.85]], 0x9c7a5a, 1.2);
    }
    f.rod([s * HEAD, v, high + 0.88], [s * FOOT, v, 0.88], 0.09, 0xb09478);
    f.rod([s * HEAD, v, high + 1.12], [s * (FOOT + 0.5), v, 1.12], 0.03, 0x6d5c50);
    // Two stout hoops on granite posts, the board hangs between them.
    for (t, r) in [(HALF, 0.1), (HALF - 0.45, 0.08)] {
        for j in js::range(0., 12.) {
            let ([u, g], [v, h]) = (arc(j), arc(j + 1.));
            f.rod([s * t, u, g + 0.02], [s * t, v, h + 0.02], r, 0x9ad8cd);
        }
        for v in [0.05, -WIDE - 0.05] {
            f.rod([s * t, v, 1.], [s * t, v, 2.12], r, 0x9ad8cd);
        }
    }
    for v in [0., -WIDE] {
        f.box_(PANEL, s * (HALF - 0.2), v, 0.3, 0.75, 1.5, 0.5, 0xc4b9a4);
        f.box_(PANEL, s * (HALF - 0.2), v, 1.08, 0.82, 0.08, 0.58, 0xd0c6b2);
    }
    let sign = entrance_board(f.b, &format!("nokcheon-way-in-{exit}"), &[("117", "#2a62b8")], ["녹천", "Nokcheon", "鹿川"], exit);
    let x = s * (HALF + 0.14);
    f.box_(Mat::PAINT, x, mid, 2.75, 0.12, 0.42, 3.3, 0x2b5cae);
    f.side_sign(sign, x + s * 0.08, mid, 2.75, 3.25, 3.25 * 176. / 1536., s);
    for v in [mid - 1.2, mid + 1.2] {
        f.rod([x, v, 2.95], [x, v, 3.6], 0.015, 0x4b4f50);
    }
    let worn = f.worn();
    f.pave(worn, span(s * (FOOT - 0.4), s * (HALF + 4.)), [-WIDE - 0.6, 1.2], 0xaaa59a, 1.6, 0.01);
}
/// Outer wall of the hall with two towers. `s` points south.
fn side(f: &StreetFace, s: f64, high: f64) {
    let top = high + 3.9;
    let foot = js::min(f.ground(-s * HALF, 0.), f.ground(0., 0.)) - 0.6;
    let x = |p: f64, q: f64| span(s * p, s * q);
    f.slab(PANEL, x(-HALF, HEAD - 0.6), [-0.3, 0.], [foot, high + 0.9], CREAM);
    f.slab(PANEL, x(-HALF, HEAD - 0.6), [-0.3, 0.], [high + 2.7, top], CREAM);
    f.glazing(x(-HALF, HEAD - 0.6), -0.08, [high + 0.9, high + 2.7], [1.5, 0.9], PANE, 0x8d9793);
    // Joints of the plates, and dark panes below as in 27046.
    for y in js::upto(1.5, high, 1.5) {
        f.slab(PANEL, x(-HALF, HEAD - 0.6), [0., 0.008], [y - 0.012, y + 0.012], 0xa89f8c);
    }
    f.glazing(x(-3.9, -0.8), 0.03, [0.9, high - 1.2], [0.8, 1.2], 0x3b4a48, 0xb9b09c);
    // Rooms below, clear of the tracks, and their end walls.
    f.slab(PANEL, x(-HALF, HEAD - 0.6), [-WIDE, -WIDE + 0.2], [foot, high - 1.], STAIN);
    for t in [-HALF, HEAD - 0.9] {
        f.slab(PANEL, x(t, t + 0.3), [-WIDE, 0.], [foot, high - 0.4], CREAM);
    }
    for t in [-14.6, -6.6] {
        let (a, z) = (t - 1.45, t + 1.45);
        let up = top + if t < -10. { 2.6 } else { 3.6 };
        f.slab(PANEL, x(a, z), [-1.8, 0.9], [foot, up], CREAM);
        f.slab(PANEL, x(a - 0.12, z + 0.12), [-1.92, 1.02], [up, up + 0.22], 0xe0d8c4);
        // Tall slits in the front and at the side, small vents below the top.
        f.slab(f.glass(), x(t - 0.4, t + 0.4), [0.88, 0.92], [2.2, up - 2.2], 0x33474a);
        f.slab(f.glass(), x(z - 0.02, z + 0.02), [0.1, 0.6], [high + 0.6, up - 2.2], 0x33474a);
        for o in [-0.85, 0., 0.85] {
            f.slab(f.glass(), x(t + o - 0.25, t + o + 0.25), [0.88, 0.92], [up - 1.3, up - 0.7], 0x2c3432);
        }
    }
}
/// Deck and roof across the tracks, and the walls to the north and south.
fn hall(f: &StreetFace, high: f64) {
    let (a, z, far) = (-HALF, HEAD - 0.6, -ACROSS);
    let top = high + 3.9;
    f.slab(PANEL, [a, z], [far, 0.], [high - 1., high], 0xa9a497);
    f.slab(PANEL, [a, z], [far, 0.], [top - 0.15, top], 0xb9b5a8);
    for x in [a + 0.1, z - 0.1] {
        let plane = [x - 0.1, x + 0.1];
        // The heads of the stairs stay open in the south.
        let [u, v] = if x < -5. { [far, 0.] } else { [far + WIDE, -WIDE] };
        f.slab(PANEL, plane, [u, v], [high - 1., high + 0.9], CREAM);
        f.slab(PANEL, plane, [far, 0.], [high + 2.7, top + 0.35], CREAM);
        f.slab(f.glass(), [x - 0.03, x + 0.03], [u, v], [high + 0.9, high + 2.7], PANE);
        for w in js::through(u, v, 1.5) {
            f.box_(PANEL, x, w, high + 1.8, 0.14, 1.8, 0.1, 0x8d9793);
        }
    }
    // Aerials on the roof.
    for (x, v) in [(-9., -5.), (-8., -6.4), (-9.4, -8.), (-7.6, -9.4)] {
        f.pole(PANEL, x, v, [top, top + 2.6], 0.05, 0xb8bcbc);
        f.pole(PANEL, x, v, [top + 0.9, top + 2.7], 0.17, 0xe4e6e4);
    }
}
