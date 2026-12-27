//! Exit 1 of Sindorim, on the square in front of the station house: a wide dark
//! opening below a planted terrace. Staggered strips of bright steel hang over it,
//! with a row of boards above them, yellow and white columns behind them and beds
//! edged with rusty steel in front (27981, 27990, 28636, 32521, 34459). Rows of seats
//! climb to the terrace on its left (27981).
//!
//! The place is OSM node 3404817226, the direction that of the outline of the house
//! 4 m behind it. In reality the square lies lower than the streets. The ground of the
//! app is nearly level here, so the terrace rises above it instead. All sizes are read
//! against the people in the photos. The boards carry no advertisements.
use crate::canvas::{Align, Baseline, Font, Pen, canvas_map, css};
use crate::geom::{CylinderGeometry, Geometry, Vector3, v3};
use crate::js;
use crate::material::{Mat, WEB_LOOK, mat};
use crate::scene::geometry::{Batch, PI, WHITE, random};
use crate::scene::land::Land;
use crate::scene::props::form::{LEAFY, MATTE};
use crate::scene::props::trees_kr::{self, Species};
use crate::scene::seoul_facades::potted;
use crate::scene::seoul_landmarks::pavement;
use std::sync::{Arc, LazyLock};

/// Middle of the front. `u` runs to the right for who looks at it, `out` towards them.
const PLACE: [f64; 2] = [-7714.2, 6292.42];
const OUT: [f64; 2] = [-0.4738, -0.8806];
/// Ends of the opening, and the left end of the seats.
const LEFT: f64 = -16.;
const RIGHT: f64 = 15.;
const SEATS: f64 = -25.;
/// Depth of the opening, of the level terrace and of the bank behind it.
const DEEP: f64 = 6.;
const LEVEL: f64 = 7.;
const BANK: f64 = 12.6;
/// Ceiling, lower edge of the boards, and the top of the terrace.
const CEILING: f64 = 4.8;
const BOARDS: f64 = 4.9;
const TOP: f64 = 6.6;
/// The paving reaches this far out.
const SQUARE: f64 = 11.5;
/// The door and its name board.
const DOOR: f64 = -7.;

const STONE: u32 = 0x77726a;
const RUST: u32 = 0x5e3626;
const SOIL: u32 = 0x4c5a34;
static ROUND: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(CylinderGeometry(&[0.5, 0.5, 1., 20.])));

fn spot(u: f64, out: f64) -> [f64; 2] {
    [PLACE[0] + OUT[1] * u + OUT[0] * out, PLACE[1] - OUT[0] * u + OUT[1] * out]
}
/// Whether something of this radius stands in the opening, on the terrace or on the
/// paving before it.
pub fn at_garden_front(x: f64, z: f64, radius: f64) -> bool {
    let (dx, dz) = (x - PLACE[0], z - PLACE[1]);
    if WEB_LOOK || js::abs(dx) > 60. || js::abs(dz) > 60. {
        return false;
    }
    let (u, out) = (dx * OUT[1] - dz * OUT[0], dx * OUT[0] + dz * OUT[1]);
    u > SEATS - 1. - radius && u < RIGHT + 1. + radius && out > -BANK - 0.5 - radius && out < SQUARE + radius
}
/// The exit is the front below, not a canopy of its own.
pub fn garden_door(station: &str, exit: &str) -> bool {
    !WEB_LOOK && station == "신도림" && exit == "1"
}
/// The tile of the city that holds all of it.
pub fn garden_tile(tile: (i32, i32)) -> bool {
    !WEB_LOOK && tile == super::line78_town::tile_of(PLACE[0], PLACE[1])
}

struct Front<'a> {
    b: &'a Batch,
    land: &'a dyn Land,
    y: f64,
    yaw: f64,
}
impl Front<'_> {
    fn at(&self, u: f64, up: f64, out: f64) -> Vector3 {
        let [x, z] = spot(u, out);
        v3(x, self.y + up, z)
    }
    /// The paving above the level that heights are measured from.
    fn floor(&self, u: f64, out: f64) -> f64 {
        let [x, z] = spot(u, out);
        pavement(self.land, x, z) + 0.1 - self.y
    }
    fn block(&self, key: Mat, [u, up, out]: [f64; 3], [wide, tall, deep]: [f64; 3], tone: u32) {
        let p = self.at(u, up, out);
        self.b.block(key, p.x, p.y, p.z, wide, tall, deep, tone, self.yaw);
    }
    fn column(&self, u: f64, out: f64, low: f64, high: f64, r: f64, tone: u32) {
        let p = self.at(u, (low + high) / 2., out);
        self.b.solid(&ROUND, Mat::PAINT, p.x, p.y, p.z, 2. * r, high - low, 2. * r, tone, 0.);
    }
    /// A picture that looks out over the square.
    fn sign(&self, key: Mat, [u, up, out]: [f64; 3], [wide, tall]: [f64; 2]) {
        let corner = |s: f64, t: f64| (self.at(u + (s - 0.5) * wide, up + (t - 0.5) * tall, out), [s, t]);
        self.b.quad_uv(key, [corner(0., 0.), corner(1., 0.), corner(1., 1.), corner(0., 1.)], WHITE);
    }
    /// Corners from the back left over the front to the back right look up.
    fn quad(&self, key: Mat, p: [[f64; 3]; 4], tone: u32, tile: f64) {
        let [a, b, c, d] = p.map(|[u, up, out]| self.at(u, up, out));
        self.b.quad(key, a, b, c, d, tone, tile);
    }

    /// Paving in slabs of 1.5 m, with darker rows, up to the back of the opening.
    fn paving(&self) {
        const SLAB: f64 = 1.5;
        let (across, along) = (js::round((RIGHT - SEATS) / SLAB), js::round((SQUARE + DEEP) / SLAB));
        for i in js::range(0., across) {
            for j in js::range(0., along) {
                let (u0, u1) = (SEATS + (RIGHT - SEATS) * i / across, SEATS + (RIGHT - SEATS) * (i + 1.) / across);
                let (o0, o1) = ((SQUARE + DEEP) * j / along - DEEP, (SQUARE + DEEP) * (j + 1.) / along - DEEP);
                if u1 < LEFT + 0.1 && o1 < 0.1 {
                    continue;
                }
                let corner = |u: f64, o: f64| [u, self.floor(u, o), o];
                let tone = if j % 4. == 1. { 0x8c8d8c } else { 0xb4b3ae };
                self.quad(Mat::GRANITE, [corner(u0, o0), corner(u0, o1), corner(u1, o1), corner(u1, o0)], tone, 1.5);
            }
        }
    }
    /// The hall behind the opening: walls, doors, name board, lamps and columns.
    fn room(&self) {
        let (middle, wide) = ((LEFT + RIGHT) / 2., RIGHT - LEFT);
        let low = |u: f64| self.floor(u, -DEEP / 2.) - 0.3;
        self.block(Mat::BASE, [middle, CEILING / 2., -DEEP - 0.1], [wide, CEILING + 0.8, 0.2], 0xa5a19a);
        for u in [LEFT - 0.15, RIGHT + 0.15] {
            self.block(Mat::BASE, [u, (CEILING + low(u)) / 2., -DEEP / 2.], [0.3, CEILING - low(u), DEEP], 0x8e8b85);
        }
        self.block(Mat::PAINT, [middle, CEILING + 0.05, -DEEP / 2.], [wide, 0.1, DEEP], 0x2b2d2e);
        for u in js::through(LEFT + 3., RIGHT - 2., 4.) {
            self.block(Mat::STRIP, [u, CEILING - 0.03, -4.2], [2.4, 0.05, 0.16], 0xfff1d6);
        }
        // Doors under the grey board with the name.
        let sill = self.floor(DOOR, -DEEP);
        self.block(Mat::PAINT, [DOOR, sill + 1.2, -DEEP + 0.02], [6.4, 2.5, 0.06], 0x2e3738);
        self.block(Mat::GLASS, [DOOR, sill + 1.2, -DEEP + 0.08], [6.3, 2.36, 0.03], 0x9db3b2);
        for i in 0..=6 {
            self.block(Mat::STEEL, [DOOR - 3.15 + 1.05 * f64::from(i), sill + 1.2, -DEEP + 0.11], [0.07, 2.4, 0.07], 0xa9aeac);
        }
        self.block(Mat::STEEL, [DOOR, sill + 2.42, -DEEP + 0.11], [6.4, 0.1, 0.1], 0xa9aeac);
        self.block(Mat::PAINT, [DOOR, sill + 2.98, -DEEP + 0.32], [7.2, 0.86, 0.5], 0x4a4d50);
        self.sign(name_board(self.b), [DOOR, sill + 2.98, -DEEP + 0.58], [7., 0.8]);
        // Lit cases without pictures on the wall beside them.
        for u in [-0.4, 3.2, 6.8] {
            let foot = self.floor(u, -DEEP);
            self.block(Mat::PAINT, [u, foot + 1.55, -DEEP + 0.06], [2.5, 1.75, 0.12], 0x2f3233);
            self.block(Mat::PAINT, [u, foot + 1.55, -DEEP + 0.13], [2.34, 1.6, 0.02], 0xcfd8dc);
        }
        for (u, tone) in [(-10.5, 0xd9dad7), (-4., 0xe2ab12), (1.4, 0xd9dad7), (6.2, 0xe2ab12), (11., 0xd9dad7)] {
            self.column(u, -1.3, self.floor(u, -1.3) - 0.3, CEILING, 0.5, tone);
            self.column(u, -1.3, self.floor(u, -1.3) - 0.3, self.floor(u, -1.3) + 0.12, 0.52, 0x4c4e4e);
        }
    }
    /// Strips of steel under the boards, each row a little further in, and lower.
    fn strips(&self) {
        const PITCH: f64 = 0.4;
        const TONES: [u32; 5] = [0xaeb1b1, 0x8d9091, 0xc3c5c3, 0x9b9e9e, 0x7c8081];
        let rng = random(27990.);
        let n = js::floor((RIGHT - LEFT) / PITCH);
        for row in 0..4 {
            let r = f64::from(row);
            for i in js::range(0., n) {
                let u = LEFT + PITCH * (i + if row % 2 == 0 { 0.5 } else { 1. });
                if u > RIGHT - 0.1 {
                    continue;
                }
                let tall = 0.52 + 0.2 * rng.next();
                let up = BOARDS - 0.1 - 0.4 * r - tall / 2. + 0.12 * rng.next();
                let tone = TONES[(rng.next() * 5.) as usize % 5];
                self.block(Mat::STEEL, [u, up, 0.02 - 0.09 * r + 0.1 * rng.next()], [0.3, tall, 0.018], tone);
            }
        }
        // The frame they hang from closes the gap to the ceiling.
        self.block(Mat::PAINT, [(LEFT + RIGHT) / 2., BOARDS - 0.75, -0.42], [RIGHT - LEFT, 1.4, 0.05], 0x34383a);
    }
    /// Plain boards in a frame, and the kerb and railing of the terrace.
    fn boards(&self) {
        let (middle, wide) = ((LEFT + RIGHT) / 2., RIGHT - LEFT);
        let high = TOP - 0.25;
        self.block(Mat::PAINT, [middle, (BOARDS + high) / 2., -0.12], [wide, high - BOARDS, 0.3], 0x6c7072);
        for i in 0..4 {
            let w = wide / 4.;
            let tone = [0xe6e6e1, 0xdadfe2, 0xe9e4da, 0xdfe3df][i];
            self.block(Mat::PAINT, [LEFT + w * (i as f64 + 0.5), (BOARDS + high) / 2., 0.05], [w - 0.1, high - BOARDS - 0.1, 0.05], tone);
        }
        self.block(Mat::GRANITE, [middle, TOP - 0.1, -0.2], [wide + 0.5, 0.3, 0.6], 0x9b9890);
        self.railing([LEFT, -0.2], [RIGHT, -0.2]);
    }
    fn railing(&self, from: [f64; 2], to: [f64; 2]) {
        let long = js::hypot(&[to[0] - from[0], to[1] - from[1]]);
        let n = js::ceil(long / 1.8);
        let at = |t: f64, up: f64| self.at(from[0] + (to[0] - from[0]) * t, TOP + up, from[1] + (to[1] - from[1]) * t);
        for i in js::range_to(0., n) {
            self.b.rod(Mat::STEEL, at(i / n, 0.), at(i / n, 1.12), 0.025, 0x9da1a1, 0.);
        }
        for (up, r) in [(0.22, 0.012), (0.4, 0.012), (0.58, 0.012), (0.76, 0.012), (0.94, 0.012), (1.12, 0.03)] {
            self.b.rod(Mat::STEEL, at(0., up), at(1., up), r, 0xa6aaaa, 0.);
        }
    }
    /// The level part with its rusty frames, and the bank down to the lane behind.
    fn terrace(&self) {
        let ground = |u: f64| self.floor(u, -BANK) - 0.25;
        self.quad(Mat::BASE, [[SEATS, TOP, -LEVEL], [SEATS, TOP, -0.3], [RIGHT, TOP, -0.3], [RIGHT, TOP, -LEVEL]], 0xa29f97, 2.);
        self.quad(Mat::BASE, [[SEATS, ground(SEATS), -BANK], [SEATS, TOP, -LEVEL], [RIGHT, TOP, -LEVEL], [RIGHT, ground(RIGHT), -BANK]], SOIL, 2.);
        // Stone walls close both ends down to the ground.
        let foot = |u: f64, out: f64| self.floor(u, out) - 0.4;
        let (l, r) = (SEATS, RIGHT + 0.3);
        self.quad(Mat::GRANITE, [[r, foot(r, -0.1), -0.1], [r, foot(r, -LEVEL), -LEVEL], [r, TOP, -LEVEL], [r, TOP, -0.1]], STONE, 1.2);
        self.quad(Mat::GRANITE, [[r, foot(r, -LEVEL), -LEVEL], [r, foot(r, -BANK), -BANK], [r, ground(r), -BANK], [r, TOP, -LEVEL]], STONE, 1.2);
        self.quad(Mat::GRANITE, [[l, foot(l, -LEVEL), -LEVEL], [l, foot(l, -0.3), -0.3], [l, TOP, -0.3], [l, TOP, -LEVEL]], STONE, 1.2);
        self.quad(Mat::GRANITE, [[l, foot(l, -BANK), -BANK], [l, foot(l, -LEVEL), -LEVEL], [l, TOP, -LEVEL], [l, ground(l), -BANK]], STONE, 1.2);
        self.block(Mat::GRANITE, [RIGHT + 0.15, (TOP + foot(RIGHT, -0.1)) / 2., -0.1], [0.3, TOP - foot(RIGHT, -0.1), 0.3], STONE);
        for u in js::through(LEFT + 1.5, RIGHT - 1., 4.4) {
            // A leaning post with an arm over the railing.
            let p = |du: f64, up: f64, out: f64| self.at(u + du, TOP + up, out);
            self.b.rod(Mat::PAINT, p(0., 0., -2.6), p(0.25, 2.7, -2.1), 0.07, RUST, 0.16);
            self.b.rod(Mat::PAINT, p(0.25, 2.7, -2.2), p(0.25, 3., 0.3), 0.07, RUST, 0.16);
        }
        for out in [-1.9, -0.9, 0.1] {
            self.b.rod(Mat::PAINT, self.at(LEFT + 1.75, TOP + 2.95, out), self.at(RIGHT - 1.4, TOP + 2.95, out), 0.03, RUST, 0.);
        }
        let rng = random(28636.);
        for i in 0..26 {
            let u = LEFT + 0.6 + (RIGHT - LEFT - 1.2) * (f64::from(i) + rng.next()) / 26.;
            let h = 0.7 + 0.6 * rng.next();
            potted(self.b, self.at(u, TOP, -3.2 - 0.6 * rng.next()), h, &rng, h * 1.4);
        }
        for i in 0..70 {
            let u = SEATS + 0.8 + (RIGHT - SEATS - 1.6) * (f64::from(i) + rng.next()) / 70.;
            let t = 0.08 + 0.84 * rng.next();
            let up = TOP + (ground(u) - TOP) * t;
            let h = 0.8 + 0.7 * rng.next();
            potted(self.b, self.at(u, up, -LEVEL - (BANK - LEVEL) * t), h, &rng, h * 1.6);
        }
        for (u, out) in [(-13., -5.), (-6.5, -5.4), (0.5, -4.9), (7., -5.3), (12.5, -5.)] {
            self.tree(u, TOP, out, 4.2);
        }
    }
    fn tree(&self, u: f64, up: f64, out: f64, high: f64) {
        let tree = trees_kr::model(Species::Cherry, true, false);
        let (p, wide, turn) = (self.at(u, up, out), high * 0.85, u * 2.4 % PI);
        self.b.solid(&tree.wood, MATTE, p.x, p.y, p.z, wide, high, wide, WHITE, turn);
        if let Some(leaves) = &tree.leaves {
            let key = if self.b.kit.has(LEAFY) { LEAFY } else { MATTE };
            self.b.solid(leaves, key, p.x, p.y, p.z, wide, high, wide, WHITE, turn);
        }
    }
    /// Dark rows of seats up to the terrace, and the stone wall between them and the front.
    fn seats(&self) {
        const ROWS: f64 = 13.;
        const RUN: f64 = 0.9;
        let (middle, wide) = ((SEATS + LEFT - 0.6) / 2., LEFT - 0.6 - SEATS);
        let start = ROWS * RUN - 6.;
        let foot = js::min(self.floor(SEATS, start), self.floor(LEFT, start));
        for i in js::range(0., ROWS) {
            let up = foot + (TOP - foot) * (i + 1.) / ROWS;
            let out = start - RUN * (i + 0.5);
            let low = js::min(self.floor(SEATS, out), self.floor(LEFT, out)) - 0.4;
            self.block(Mat::BASE, [middle, (up - 0.08 + low) / 2., out], [wide, up - 0.08 - low, RUN], 0x8f8c85);
            self.block(Mat::PAINT, [middle, up - 0.04, out + 0.12], [wide, 0.08, RUN - 0.24], 0x4a382f);
        }
        // It keeps its height to the front and drops with the seats from there.
        let u = LEFT - 0.3;
        for i in js::range(0., 6.) {
            let out = -0.5 + 0.95 * (i + 0.5);
            let high = TOP + 0.3 - 0.62 * i;
            let low = self.floor(u, out) - 0.4;
            self.block(Mat::GRANITE, [u, (high + low) / 2., out], [0.6, high - low, 0.95], STONE);
        }
        self.block(Mat::GRANITE, [u, TOP / 2., -3.6], [0.6, TOP, 6.2], STONE);
        let rng = random(27981.);
        for i in 0..6 {
            let out = 0.5 + 0.85 * f64::from(i);
            let h = 1.1 + 0.7 * rng.next();
            potted(self.b, self.at(LEFT + 0.55, self.floor(LEFT, out), out), h, &rng, 1.);
        }
    }
    /// Two long beds with pointed ends. One side is held by rusty steel, the other lies
    /// on the paving. The steel sides face each other across a narrow way.
    fn beds(&self) {
        const PARTS: f64 = 12.;
        let rng = random(34459.);
        for ([u0, o0], [u1, o1], half, tall) in [([0.5, 7.4], [13.5, 2.4], -1.15, 0.95), ([3.5, 10.3], [14.4, 6.6], 0.95, 0.7)] {
            let long = js::hypot(&[u1 - u0, o1 - o0]);
            let (nu, no) = ((o1 - o0) / long, -(u1 - u0) / long);
            // `side` is 1 at the steel, which is behind the bed where `half` is positive.
            let at = |t: f64, side: f64, up: f64| {
                let bow = half * js::sin(PI * t) * side;
                let (u, o) = (u0 + (u1 - u0) * t + nu * bow, o0 + (o1 - o0) * t + no * bow);
                [u, self.floor(u, o) + up, o]
            };
            let rise = |t: f64| 0.12 + tall * js::sin(PI * js::min(1., 0.15 + 0.85 * t));
            for i in js::range(0., PARTS) {
                let (s, t) = (i / PARTS, (i + 1.) / PARTS);
                let (hs, ht) = (rise(s), rise(t));
                let mut top = [at(s, 1., hs - 0.08), at(s, -1., 0.06), at(t, -1., 0.06), at(t, 1., ht - 0.08)];
                if half < 0. {
                    top.reverse();
                }
                self.quad(Mat::BASE, top, SOIL, 1.);
                let [p, q] = [at(s, 1., 0.), at(t, 1., 0.)].map(|[u, up, o]| self.at(u, up, o));
                // Seen from the front of the station and from the square.
                let lift = |p: Vector3, h: f64| v3(p.x, p.y + h, p.z);
                self.b.quad(Mat::PAINT, q, p, lift(p, hs), lift(q, ht), RUST, 1.);
                self.b.quad(Mat::PAINT, p, q, lift(q, ht), lift(p, hs), RUST, 1.);
                self.b.rod(Mat::PAINT, lift(p, hs), lift(q, ht), 0.025, RUST, 0.);
                let [p, q] = [at(s, -1., 0.03), at(t, -1., 0.03)].map(|[u, up, o]| self.at(u, up, o));
                self.b.rod(Mat::GRANITE, p, q, 0.06, 0xa19e96, 0.);
                for k in [0.55, -0.1] {
                    let m = s + (t - s) * rng.next();
                    let h = 0.28 + 0.25 * rng.next();
                    let [u, up, o] = at(m, k, rise(m) * (k + 1.) / 2.);
                    potted(self.b, self.at(u, up, o), h, &rng, h * 2.);
                }
            }
        }
        // The low red tree beside the way in (27990, 28636).
        let (u, out) = (4.6, 5.2);
        self.tree(u, self.floor(u, out) + 0.3, out, 2.8);
    }
    /// Pillar with the marks of both lines on a round foot (24057, 28636).
    fn pillar(&self) {
        let (u, out) = (-1.6, 6.4);
        let foot = self.floor(u, out);
        self.column(u, out, foot - 0.1, foot + 1.75, 0.13, 0x2f6275);
        self.block(Mat::PAINT, [u, foot + 0.03, out], [0.6, 0.08, 0.6], 0x5c5f60);
        let p = self.at(u, foot + 1.75 + 1.7, out);
        self.b.block(pillar_print(self.b), p.x, p.y, p.z, 0.62, 3.4, 0.62, WHITE, self.yaw);
        self.block(Mat::PAINT, [u, foot + 5.17, out], [0.64, 0.04, 0.64], 0x3a3c3c);
    }
}

const FACE: [&str; 5] = ["Seoul", "Noto Sans JP Variable", "Noto Sans KR", "Malgun Gothic", "sans-serif"];
fn text(p: &Pen, t: &str, [x, y]: [f64; 2], size: f64, wide: f64, color: &str) {
    p.set_font(Font::new(&FACE, 700, size));
    p.set_fill_style(css(color));
    p.fill_text(t, x, y, Some(wide));
}
/// Ring of a line with its name, blue for 1 and green for 2.
fn line_mark(p: &Pen, [x, y]: [f64; 2], r: f64, line: &str, color: &str) {
    for (r, tone) in [(r, "#f1f2ef"), (r * 0.9, color)] {
        p.set_fill_style(css(tone));
        p.begin_path();
        p.arc(x, y, r, 0., 7.);
        p.fill();
    }
    text(p, line, [x, y + 1.], r * 0.66, r * 1.6, "#f4f5f2");
}
/// Board over the doors (32521).
fn name_board(b: &Batch) -> Mat {
    const NAME: &str = "Sindorim exit 1 board";
    let key = mat(NAME);
    if !b.kit.has(key) {
        let map = canvas_map(1120., 128., |p, w, h| {
            p.set_fill_style(css("#4a4d50"));
            p.fill_rect(0., 0., w, h);
            p.set_text_align(Align::Center);
            p.set_text_baseline(Baseline::Middle);
            line_mark(p, [160., h / 2.], 36., "1호선", "#1f5fa8");
            line_mark(p, [244., h / 2.], 36., "2호선", "#22a35a");
            text(p, "신도림", [430., h / 2. + 2.], 74., 230., "#f2f3f0");
            text(p, "Sindorim", [650., 44.], 38., 190., "#f2f3f0");
            text(p, "新道林  シンドリム", [664., 90.], 27., 220., "#f2f3f0");
            text(p, "1", [1020., 48.], 82., 80., "#f3c52e");
            text(p, "출입구", [1020., 108.], 24., 90., "#f3c52e");
        });
        b.kit.sign(NAME, &Arc::new(map), 0.9);
    }
    b.own_sign(key);
    key
}
/// All four sides of the pillar: yellow head and foot, and the name between them.
fn pillar_print(b: &Batch) -> Mat {
    const NAME: &str = "Sindorim exit 1 pillar";
    let key = mat(NAME);
    if !b.kit.has(key) {
        let map = canvas_map(186., 1020., |p, w, h| {
            let c = w / 2.;
            p.set_fill_style(css("#1f5a6c"));
            p.fill_rect(0., 0., w, h);
            p.set_fill_style(css("#eeb21c"));
            p.fill_rect(0., 0., w, 160.);
            p.fill_rect(0., h - 190., w, 190.);
            p.set_text_align(Align::Center);
            p.set_text_baseline(Baseline::Middle);
            // A train from the front.
            p.set_fill_style(css("#2b2a28"));
            p.fill_rect(c - 40., 34., 80., 84.);
            p.set_fill_style(css("#eeb21c"));
            p.fill_rect(c - 29., 50., 58., 28.);
            for x in [c - 24., c + 14.] {
                p.fill_rect(x, 92., 10., 10.);
            }
            line_mark(p, [c, 226.], 50., "1호선", "#1f5fa8");
            line_mark(p, [c, 336.], 50., "2호선", "#22a35a");
            for (i, t) in ["신", "도", "림"].into_iter().enumerate() {
                text(p, t, [c, 460. + 112. * i as f64], 104., 130., "#f2f3f0");
            }
            text(p, "Sindorim", [c, 770.], 34., 160., "#f2f3f0");
            text(p, "新道林", [c, 806.], 30., 130., "#f2f3f0");
            text(p, "1", [c, h - 122.], 120., 100., "#25282a");
            text(p, "출입구", [c, h - 34.], 34., 140., "#25282a");
        });
        b.kit.sign(NAME, &Arc::new(map), 0.9);
    }
    b.own_sign(key);
    key
}

pub fn garden_front(b: &Batch, land: &dyn Land) {
    let f = Front { b, land, y: pavement(land, PLACE[0], PLACE[1]), yaw: js::atan2(OUT[0], OUT[1]) };
    f.paving();
    f.room();
    f.strips();
    f.boards();
    f.terrace();
    f.seats();
    f.beds();
    f.pillar();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::seoul_land::{LandData, rail_pier_clear};
    use crate::scene::subway_entrances::entrances;

    /// The exit leads into the opening, and the other exits and every street stay clear.
    #[test]
    fn the_garden_front_has_room() {
        assert!(js::abs(js::hypot(&OUT) - 1.) < 0.001);
        let at = |exit: &str| entrances().find(|e| e.station == "신도림" && e.exit == exit).unwrap();
        let one = at("1");
        let [x, z] = spot(DOOR, 0.);
        assert!(js::hypot(&[one.x - x, one.z - z]) < 1.5, "{} {}", x, z);
        // Its front looks the same way.
        assert!(-js::sin(one.yaw) * OUT[0] - js::cos(one.yaw) * OUT[1] > 0.99);
        for exit in ["4", "5", "6", "7"] {
            let e = at(exit);
            assert!(!at_garden_front(e.x, e.z, 2.5), "{exit}");
        }
        let maps = LandData::load().unwrap();
        for u in js::range_to(SEATS, RIGHT) {
            for out in js::range_to(-BANK, SQUARE) {
                let [x, z] = spot(u, out);
                assert!(at_garden_front(x, z, 0.) && garden_tile(super::super::line78_town::tile_of(x, z)), "{u} {out}");
                // Line 2 runs in its tunnel below, so only streets and yards count.
                assert!(rail_pier_clear(&maps.streets, &maps.yards, x, z, 0.2, false), "a street at {u} {out}");
            }
        }
    }
}
