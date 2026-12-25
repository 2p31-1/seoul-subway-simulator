//! Bugae (151) from the streets, photographs 18973, 25331, 30883, 45584 to
//! 45587, 45589 and 45590: a block under a great grey barrel that crosses the
//! tracks, glazed at both ends, and on either side of the tracks a long arm to
//! the west whose roof comes down with the stairs and runs out level over a
//! porch on stone piers. White barrels ride on both arms and a blue band goes
//! around the porch. Way in 1 is in the south, 2 in the north.
//!
//! The plan is OSM 310361888 with the roofs 1217296404 and 1217296405. Heights
//! follow the hall of the app. The rise of the barrels, the depth of the
//! porches and the division of the walls are read from the photographs.
use super::street_face::{StreetFace, chord, entrance_board, street_glass};
use crate::course::Frame;
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::*;

const PANEL: Mat = mat("front-panel");
const TILE: u32 = 0xd3d2cb;
const JOINT: u32 = 0x9c9b94;
const STONE: u32 = 0xa88e7e;
const SLAB_EDGE: u32 = 0xbdb6aa;
const SHEET: u32 = 0xb3b8bc;
const WHITE_SHEET: u32 = 0xdfe2e2;
const PANE: u32 = 0x3c5058;
const GREEN: u32 = 0x64857b;
const BLUE: u32 = 0x1f66bd;
/// Length of a porch and its clear height, thickness of the roof.
const PORCH: f64 = 8.6;
const CLEAR: f64 = 3.3;
const THICK: f64 = 0.95;
/// From the southern street wall to the northern one.
const ACROSS: f64 = 49.4;
/// Rise of the great barrel.
const RISE: f64 = 7.2;

/// Outer lines of both arms, from the left to the right of somebody in front.
fn south(t: f64) -> Frame {
    chord([-21028.3, 8624.3], [-20981.7, 8628.3], t)
}
fn north(t: f64) -> Frame {
    chord([-20978.1, 8578.8], [-21032.5, 8574.8], t)
}
/// `floor` is the level of the hall over the tracks and `roof` its top.
pub fn bugae_front(b: &Batch, floor: f64, roof: f64) {
    b.on_axis(south, || {
        let Some(f) = StreetFace::on_map(b) else { return };
        let (high, top) = (floor - f.level, roof - f.level);
        block(&f, [2.6, 23.38], 8.2, [high, top]);
        barrel(&f, [2.6, 23.38], top);
        Arm { f: &f, s: -1., from: 2.6, long: 26., wide: 8.2, high, exit: "1" }.draw();
    });
    b.on_axis(north, || {
        let Some(f) = StreetFace::on_map(b) else { return };
        let (high, top) = (floor - f.level, roof - f.level);
        block(&f, [-27.27, -6.8], 7.8, [high, top]);
        Arm { f: &f, s: 1., from: -6.8, long: 34., wide: 7.8, high, exit: "2" }.draw();
    });
}
fn span(p: f64, q: f64) -> [f64; 2] {
    [js::min(p, q), js::max(p, q)]
}
/// Rooms beside the tracks: tiles below, green panels in a grid above.
fn block(f: &StreetFace, [a, z]: [f64; 2], deep: f64, [high, top]: [f64; 2]) {
    let foot = js::min_of([[a, 0.], [z, 0.], [a, -deep], [z, -deep]].map(|[a, v]| f.ground(a, v))) - 0.6;
    let sill = high + 1.2;
    f.slab(PANEL, [a, z], [-deep, 0.], [foot, sill], TILE);
    f.slab(PANEL, [a, z], [-deep, -0.02], [sill, top], GREEN);
    for y in js::upto(1.3, sill, 1.3) {
        f.slab(PANEL, [a - 0.01, z + 0.01], [-deep, 0.01], [y - 0.012, y + 0.012], JOINT);
    }
    let n = js::round((z - a) / 1.6);
    for i in js::range_to(0., n) {
        let x = a + (z - a) * i / n;
        f.slab(PANEL, [x - 0.04, x + 0.04], [0., 0.03], [sill, top], 0x9fb1a9);
        f.slab(Mat::BASE, [x - 0.01, x + 0.01], [0., 0.01], [foot, sill], JOINT);
    }
    for y in js::through(sill, top, 1.35) {
        f.slab(PANEL, [a, z], [0., 0.03], [y - 0.04, y + 0.04], 0x9fb1a9);
    }
    // One row of small windows below the barrel.
    for i in js::range(0., n) {
        let x = a + (z - a) * (i + 0.5) / n;
        f.slab(f.glass(), [x - 0.45, x + 0.45], [0.01, 0.04], [top - 1.1, top - 0.4], 0x26343a);
    }
    f.slab(PANEL, [a - 0.1, z + 0.1], [-deep, 0.12], [top, top + 0.3], SHEET);
}
/// Great barrel over the block, from one street to the other.
fn barrel(f: &StreetFace, [a, z]: [f64; 2], top: f64) {
    let (m, r, n) = ((a + z) / 2., (z - a) / 2. + 0.1, 24.);
    let at = |i: f64, k: f64, v: f64| [m - r * k * js::cos(PI * i / n), v, top + 0.3 + RISE * k * js::sin(PI * i / n)];
    let (front, back) = (0.35, -ACROSS - 0.35);
    for i in js::range(0., n) {
        let j = i + 1.;
        f.quad(PANEL, [at(i, 1., back), at(j, 1., back), at(j, 1., front), at(i, 1., front)], SHEET, 2.4);
        for v in js::through(back, front + 0.01, (front - back) / 12.) {
            f.rod(at(i, 1.002, v), at(j, 1.002, v), 0.035, 0x969da2);
        }
        // Glazed ends: a rim, panes, and bars that fan out.
        for (v, o) in [(front, -0.3), (back, 0.3)] {
            f.quad(PANEL, [at(i, 1., v), at(j, 1., v), at(j, 0.93, v), at(i, 0.93, v)], SHEET, 2.4);
            let hub = [m, v + o, top + 0.3];
            f.quad(street_glass(f.b), [at(i, 0.94, v + o), at(j, 0.94, v + o), hub, hub], GREEN, 2.4);
            let e = v + o * 0.8;
            for k in [0.35, 0.65] {
                f.rod(at(i, k, e), at(j, k, e), 0.05, 0xb9c4bf);
            }
            if i > 0. && i % 3. == 0. {
                f.rod([m, e, top + 0.3], at(i, 0.94, e), 0.05, 0xb9c4bf);
            }
        }
    }
}
/// Arm with the stairs. Lengths `t` run from the block to the porch.
struct Arm<'a> {
    f: &'a StreetFace<'a>,
    /// Direction of the porch along the front.
    s: f64,
    from: f64,
    long: f64,
    wide: f64,
    high: f64,
    exit: &'a str,
}
impl Arm<'_> {
    fn a(&self, t: f64) -> f64 {
        self.from + self.s * t
    }
    fn foot(&self) -> f64 {
        self.long - PORCH
    }
    /// Level of the steps.
    fn y(&self, t: f64) -> f64 {
        let base = self.f.ground(self.a(self.foot()), -self.wide / 2.);
        base + (self.high - base) * js::max(0., js::min(1., 1. - t / self.foot()))
    }
    fn draw(&self) {
        let (f, foot) = (self.f, self.foot());
        let n = js::round(foot / 2.1);
        for i in js::range(0., n) {
            self.bay(foot * i / n, foot * (i + 1.) / n);
        }
        self.roof();
        self.lanes();
        self.porch();
        let worn = f.worn();
        f.pave(worn, span(self.a(foot), self.a(self.long + 5.)), [-self.wide, 1.5], 0x9f9c95, 1.6, 0.01);
    }
    /// Tiled wall under dark panes on both sides of the stairs.
    fn bay(&self, p: f64, q: f64) {
        let f = self.f;
        let (a, z, g, h) = (self.a(p), self.a(q), self.y(p), self.y(q));
        for (v, o) in [(0., 1.), (-self.wide, -1.)] {
            let base = js::min(f.ground(a, v), f.ground(z, v)) - 0.6;
            f.quad(PANEL, [[a, v, base], [z, v, base], [z, v, h + 0.9], [a, v, g + 0.9]], TILE, 2.4);
            f.quad(f.glass(), [[a, v, g + 0.9], [z, v, h + 0.9], [z, v, h + CLEAR], [a, v, g + CLEAR]], PANE, 2.4);
            for (k, r, color) in [(0.9, 0.09, SLAB_EDGE), (1.75, 0.04, 0x5f7076), (CLEAR - 0.05, 0.05, 0x5f7076)] {
                f.rod([a, v + o * 0.03, g + k], [z, v + o * 0.03, h + k], r, color);
            }
            for u in [0., 0.5] {
                let (x, y) = (a + (z - a) * u, g + (h - g) * u);
                f.rod([x, v + o * 0.03, y + 0.9], [x, v + o * 0.03, y + CLEAR], 0.045, 0x5f7076);
            }
            for y in js::upto(0.6, js::min(g, h) + 0.8, 0.6) {
                f.slab(Mat::BASE, span(a, z), [v - 0.008, v + 0.008], [y - 0.008, y + 0.008], JOINT);
            }
        }
    }
    /// Concrete slab down the slope and level over the porch, a white barrel
    /// with dark seams on it.
    fn roof(&self) {
        let f = self.f;
        let (foot, wide) = (self.foot(), self.wide);
        let up = |t: f64| self.y(t) + CLEAR;
        let (out, inn) = (0.35, -wide - 0.35);
        for [p, q] in [[0., foot], [foot, self.long + 0.35]] {
            let (a, z, g, h) = (self.a(p), self.a(q), up(p), up(q));
            for (o, color) in [(0., 0x8d8a84), (THICK, SLAB_EDGE)] {
                f.quad(PANEL, [[a, inn, g + o], [z, inn, h + o], [z, out, h + o], [a, out, g + o]], color, 2.4);
            }
            for v in [out, inn] {
                f.quad(PANEL, [[a, v, g], [z, v, h], [z, v, h + THICK], [a, v, g + THICK]], SLAB_EDGE, 2.4);
                let e = v + if v > 0. { 0.02 } else { -0.02 };
                f.rod([a, e, g + THICK * 0.5], [z, e, h + THICK * 0.5], 0.02, JOINT);
            }
        }
        let end = self.a(self.long + 0.35);
        let y = up(self.long);
        f.quad(PANEL, [[end, inn, y], [end, out, y], [end, out, y + THICK], [end, inn, y + THICK]], SLAB_EDGE, 2.4);
        let (m, r, n) = (-wide / 2., 2.65, 14.);
        let at = |t: f64, i: f64, k: f64| [self.a(t), m - r * k * js::cos(PI * i / n), up(t) + THICK + r * k * js::sin(PI * i / n)];
        let last = self.long - 0.5;
        for i in js::range(0., n) {
            let j = i + 1.;
            for [p, q] in [[0., foot], [foot, last]] {
                f.quad(PANEL, [at(p, i, 1.), at(q, i, 1.), at(q, j, 1.), at(p, j, 1.)], WHITE_SHEET, 2.4);
            }
            for t in js::through(2.6, last - 0.5, 2.7) {
                f.rod(at(t, i, 1.004), at(t, j, 1.004), 0.05, 0x9a9c9d);
            }
            // Closed end with bars like a wheel.
            let hub = [self.a(last), m, up(last) + THICK];
            f.quad(PANEL, [at(last, i, 1.), at(last, j, 1.), hub, hub], 0xc7cccd, 2.4);
            for k in [0.45, 0.99] {
                f.rod(at(last + 0.04, i, k), at(last + 0.04, j, k), 0.05, 0xe6e8e6);
            }
            if i > 0. && i % 2. == 0. {
                f.rod(at(last + 0.04, i, 0.45), at(last + 0.04, i, 0.99), 0.04, 0xe6e8e6);
            }
        }
    }
    /// Steps on the side of the street, two escalators beside them.
    fn lanes(&self) {
        let f = self.f;
        let foot = self.foot();
        let base = self.y(foot);
        let count = js::max(1., js::round((self.high - base) / 0.165));
        let go = foot / count;
        for i in js::range(0., count) {
            let y = base + (i + 1.) * (self.high - base) / count;
            f.box_(Mat::BASE, self.a(foot - (i + 0.5) * go), -2., y - 0.2, go + 0.02, 0.4, 3.4, if i % 2. == 0. { 0x918f8a } else { 0x9c9a95 });
        }
        let (a, z) = (self.a(0.), self.a(foot));
        let line = |v: f64, o: f64, r: f64, color: u32| f.rod([a, v, self.high + o], [z, v, base + o], r, color);
        let far = -self.wide + 0.3;
        f.quad(Mat::BASE, [[a, far, self.high + 0.02], [z, far, base + 0.02], [z, -3.8, base + 0.02], [a, -3.8, self.high + 0.02]], 0x3a3d3f, 2.4);
        let mid = (far - 3.8) / 2.;
        for v in [far + 0.1, mid - 0.1, mid + 0.1, -3.9] {
            f.quad(PANEL, [[a, v, self.high], [z, v, base], [z, v, base + 0.85], [a, v, self.high + 0.85]], 0x59636a, 2.4);
            line(v, 0.9, 0.045, 0x1c1e1f);
        }
        for v in [-0.35, -3.6] {
            line(v, 0.85, 0.03, 0xbfc4c4);
        }
    }
    fn porch(&self) {
        let f = self.f;
        let (foot, long, wide) = (self.foot(), self.long, self.wide);
        let base = self.y(foot);
        let up = base + CLEAR;
        let pier = |t: f64, v: f64| {
            let a = self.a(t);
            f.box_(PANEL, a, v, (base + up) / 2. - 0.3, 0.95, up - base + 0.6, 0.95, STONE);
            for y in js::upto(base + 0.55, up, 0.55) {
                f.box_(PANEL, a, v, y, 0.965, 0.025, 0.965, 0x86705f);
            }
            f.box_(PANEL, a, v, base + 0.12, 1., 0.26, 1., 0x4a4643);
        };
        for (t, v) in [(foot + 0.3, -0.45), (long - 0.45, -0.45), (long - 0.45, -wide + 0.45), (foot + 0.3, -wide + 0.45)] {
            pier(t, v);
        }
        // Stone wall towards the tracks.
        let wall = span(self.a(foot + 0.3), self.a(long - 0.4));
        f.slab(PANEL, wall, [-wide + 0.05, -wide + 0.35], [base - 0.6, up], STONE);
        for (k, y) in js::upto(base + 0.55, up, 0.55).enumerate() {
            f.slab(Mat::BASE, wall, [-wide + 0.35, -wide + 0.36], [y - 0.015, y + 0.015], 0x86705f);
            for x in js::upto(wall[0] + if k % 2 == 0 { 0.6 } else { 1.2 }, wall[1], 1.2) {
                f.slab(Mat::BASE, [x - 0.015, x + 0.015], [-wide + 0.35, -wide + 0.36], [y - 0.55, y], 0x86705f);
            }
        }
        for v in [-2.6, -5.4] {
            f.box_(Mat::LAMP, self.a(foot + PORCH / 2.), v, up - 0.06, 1.4, 0.06, 0.18, 0xfff4dd);
        }
        // Blue band on the three open sides with the name on two of them.
        let y = up + THICK * 0.52;
        let (tall, end) = (0.62, self.a(long + 0.38));
        for (v, o) in [(0.38, 1.), (-wide - 0.38, -1.)] {
            f.slab(Mat::PAINT, span(self.a(foot + 0.1), self.a(long + 0.4)), span(v - o * 0.04, v + o * 0.02), [y - tall / 2., y + tall / 2.], BLUE);
        }
        f.slab(Mat::PAINT, span(end - 0.02, end + 0.02), [-wide - 0.4, 0.4], [y - tall / 2., y + tall / 2.], BLUE);
        let sign = entrance_board(f.b, &format!("bugae-way-in-{}", self.exit), &[("151", "#2a62b8")], ["부개", "Bugae", "富開"], self.exit);
        let w = 0.56 * 1536. / 176.;
        f.sign(sign, self.a(foot + PORCH / 2. + 0.2), 0.42, y, w, 0.56);
        f.side_sign(sign, end + self.s * 0.04, -wide / 2., y, w, 0.56, self.s);
    }
}
