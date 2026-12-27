//! Station house of Guil at exit 1, on the east bank of the Anyangcheon.
//!
//! The map has no outline of it. It lies between the river, the road and the end of
//! platform 4 (way 314992656), and its porch looks south to the landing of the
//! footbridge (way 314992645). Photographs: the river side on piles 25641, the road
//! side 19472, the porch 27346 and 27056. Lengths are read against the piles, taken to
//! stand 5.9 m apart; the depth of 18 m and the level of the floor are estimates.
//!
//! The house stands on a bank. 19472 shows a wall of stone beside the road, a hedge and a
//! walk above it. The map has that walk (ways 682680243 and 1278208808) and its way to the
//! steps (1590014158). The heights of both are estimates as well.
use super::roof_sign::RoofSign;
use crate::canvas::{Align, Baseline, Font, canvas_map, css, hex};
use crate::js;
use crate::material::{Mat, Material, mat};
use crate::scene::geometry::{Batch, HALF, PI, WHITE, random};
use crate::scene::korean_signs::station_font;
use crate::scene::land::Land;
use crate::scene::painted::painted;
use crate::scene::seoul_landmarks::pavement;
use crate::geom::{CylinderGeometry, Geometry, Vector3, v3};
use std::sync::{Arc, LazyLock};

const WEST: f64 = -9478.;
const EAST: f64 = -9460.;
/// Clear of the upper platform, which passes over this corner.
const NORTH: f64 = 7710.;
const SOUTH: f64 = 7769.;
/// Length of the open porch at the southern end and of the higher part at the other.
const PORCH: f64 = 11.;
const HEAD: f64 = 19.5;
/// The higher part keeps to the river: nothing of it shows above the road side.
const HEAD_DEEP: f64 = 8.;
const ROOF: f64 = 12.;
const HEAD_ROOF: f64 = 15.1;
const BAY: f64 = 5.9;
/// Red lines around the walls.
const LINES: [f64; 5] = [2.3, 4.7, 6.9, 9.5, 11.92];
/// The two rows of windows between them.
const ROWS: [[f64; 2]; 2] = [[2.38, 4.62], [6.98, 9.42]];
/// The floor above the paving beside the road, and the walk below the floor.
const RISE: f64 = 4.2;
const WALK: f64 = -2.;
/// Edge of the walk over the road, from north to south, and where it meets the paving.
const EDGE: [[f64; 2]; 3] = [[-9456., NORTH], [-9450.2, 7751.], [-9450.2, SOUTH]];
const LANDING: f64 = SOUTH + 11.;
const RAMP: f64 = 7811.;

const TILES: Mat = mat("guil-house-tiles");
const ROUGH: Mat = mat("guil-house-stone");
const WALL: Mat = mat("guil-house-wall");
const PAVING: Mat = mat("guil-house-paving");
const HEDGE: Mat = mat("guil-house-hedge");
const RED: u32 = 0x9c4a3c;
const FRAME: u32 = 0x5d6463;
const DARK: u32 = 0x2b3234;
const STONE: u32 = 0xb7b4aa;
const PILE: u32 = 0xb9b5a8;

static ROUND: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(CylinderGeometry(&[0.5, 0.5, 1., 20.])));
static SIGN: RoofSign =
    RoofSign { id: "guil-roof-sign", name: "구일역", college: "(동양미래대학)", latin: "Guil Station   九一驛", panel: 0x474c5c, case: 0x4b4f58 };

pub fn guil_tile(tile: (i32, i32)) -> bool {
    tile == super::line78_town::tile_of((WEST + EAST) / 2., (NORTH + SOUTH) / 2.)
}
/// Ground of the house and its steps, where nothing is planted.
pub fn guil_ground(x: f64, z: f64, width: f64) -> bool {
    let r = 1. + width / 2.;
    x > WEST - r && x < EDGE[2][0] + r && z > NORTH - r && z < LANDING + r || x > -9457. - r && x < EDGE[2][0] + r && z > SOUTH && z < RAMP + r
}

struct House<'a> {
    b: &'a Batch,
    land: &'a dyn Land,
    y: f64,
}
impl House<'_> {
    fn ground(&self, x: f64, z: f64) -> f64 {
        pavement(self.land, x, z) - self.y
    }
    fn block(&self, key: Mat, [x, h, z]: [f64; 3], [w, high, l]: [f64; 3], tone: u32) {
        self.b.block(key, x, self.y + h, z, w, high, l, tone, 0.);
    }
    /// Tiled wall along a path that has the outside on the right hand of somebody
    /// looking back along it, so from left to right as it is seen.
    fn wall(&self, path: &[[f64; 2]], low: f64, high: f64) {
        let mut run = 0.;
        for q in path.windows(2) {
            let [[x, z], [u, w]] = [q[0], q[1]];
            let next = run + js::hypot(&[u - x, w - z]);
            let at = |x: f64, z: f64, run: f64, h: f64| (v3(x, self.y + h, z), [run / 2.4, h / 2.4]);
            self.b.quad_uv(TILES, [at(x, z, run, low), at(u, w, next, low), at(u, w, next, high), at(x, z, run, high)], WHITE);
            run = next;
        }
    }
    fn line(&self, path: &[[f64; 2]], h: f64) {
        for q in path.windows(2) {
            let [[x, z], [u, w]] = [q[0], q[1]];
            let (dx, dz) = (u - x, w - z);
            let long = js::hypot(&[dx, dz]);
            self.b.block(Mat::PAINT, (x + u) / 2., self.y + h, (z + w) / 2., 0.12, 0.17, long + 0.04, RED, js::atan2(dx, dz));
        }
    }
    /// Windows in the wall at `x` that faces `s`, from `a` to `z`.
    fn windows(&self, x: f64, s: f64, a: f64, z: f64, [low, high]: [f64; 2], panes: f64) {
        let (mid, long, tall) = ((a + z) / 2., z - a, high - low);
        self.block(Mat::PAINT, [x - s * 0.03, (low + high) / 2., mid], [0.1, tall, long], DARK);
        self.block(Mat::GLASS, [x + s * 0.03, (low + high) / 2., mid], [0.03, tall, long], 0x7f9296);
        let n = js::max(1., js::round(long / panes));
        for i in js::range_to(0., n + 1.) {
            self.block(Mat::PAINT, [x + s * 0.05, (low + high) / 2., a + long * i / n], [0.07, tall, 0.07], FRAME);
        }
        for h in [low, low + tall * 0.62, high] {
            self.block(Mat::PAINT, [x + s * 0.05, h, mid], [0.07, 0.07, long], FRAME);
        }
    }
    fn pillar(&self, x: f64, z: f64, low: f64, high: f64) {
        let round = &*ROUND;
        self.b.solid(round, Mat::PAINT, x, self.y + (low + high) / 2., z, 0.9, high - low, 0.9, 0xd2d1cb, 0.);
        for h in LINES.into_iter().filter(|h| *h > low + 0.3 && *h < high - 0.3) {
            self.b.solid(round, Mat::PAINT, x, self.y + h, z, 0.93, 0.3, 0.93, 0x8a5a4e, 0.);
        }
    }

    fn walls(&self) {
        // The two southern corners are round.
        let r = 1.2;
        let arc = |x: f64, from: f64| -> Vec<[f64; 2]> {
            (0..=6).map(|i| { let (s, c) = js::sin_cos(from + HALF * f64::from(i) / 6.); [x + r * s, SOUTH - r + r * c] }).collect()
        };
        let west = arc(WEST + r, -HALF);
        let east = arc(EAST - r, 0.);
        let (back, wing) = (SOUTH - PORCH, WEST + 2.);
        let ring: Vec<[f64; 2]> =
            [&[[WEST, NORTH]][..], &west, &east, &[[EAST, NORTH], [WEST, NORTH]]].concat();
        // Above the porch the walls run all the way round. Below, the porch is open
        // between the wing at the river and the road.
        self.wall(&ring, 9.5, ROOF);
        let river: Vec<[f64; 2]> = [&[[WEST, NORTH]][..], &west, &[[wing, SOUTH], [wing, back]]].concat();
        let road = [[EAST, back], [EAST, NORTH], [WEST, NORTH]];
        self.wall(&river, -0.5, 9.5);
        self.wall(&road, -0.5, 9.5);
        for h in LINES {
            if h > 9. {
                self.line(&ring, h);
            } else {
                self.line(&river, h);
                self.line(&road, h);
            }
        }
        // The road side stands on a plinth, down to the paving.
        let low = js::min_of([NORTH, (NORTH + SOUTH) / 2., back].map(|z| self.ground(EAST, z))) - 0.4;
        self.block(ROUGH, [EAST - 4., (low - 0.5) / 2., (NORTH + SOUTH) / 2.], [7.9, -0.5 - low, SOUTH - NORTH - 0.1], STONE);
        // Roof and the higher part at the northern end, on the river side.
        self.block(ROUGH, [(WEST + EAST) / 2., ROOF - 0.65, (NORTH + SOUTH) / 2.], [EAST - WEST - 0.3, 0.1, SOUTH - NORTH - 2.6], 0x8f9088);
        let (x, z) = (WEST + HEAD_DEEP, NORTH + HEAD);
        let head = [[WEST, NORTH], [WEST, z], [x, z], [x, NORTH], [WEST, NORTH]];
        self.wall(&head, ROOF, HEAD_ROOF);
        self.line(&head, 12.2);
        self.line(&head, HEAD_ROOF - 0.08);
        self.block(ROUGH, [(WEST + x) / 2., HEAD_ROOF - 0.3, (NORTH + z) / 2.], [HEAD_DEEP - 0.3, 0.1, HEAD - 0.3], 0x8f9088);
        self.windows(WEST, -1., NORTH + 1.75 * BAY, NORTH + 2.75 * BAY, [12.32, 13.8], 0.9);
    }
    fn openings(&self) {
        for (n, row) in ROWS.into_iter().enumerate() {
            // River side, north to south (25641): full height next to the higher part
            // and in the last bay, a raised sill between them.
            let raised = [row[0] + 0.8, row[1]];
            for (from, to, tall) in [(1.72, 3.7, true), (3.86, 4.9, true), (4.96, 5.9, false), (6., 6.96, false), (7.04, 7.96, false), (8.04, 8.96, false), (9.04, 9.72, true)] {
                self.windows(WEST, -1., NORTH + from * BAY, NORTH + to * BAY, if tall { row } else { raised }, 1.15);
            }
            // Road side, south to north (19472): five bays of small panes, two of large.
            for (from, to, panes) in [(13.4, 19.2, 1.15), (19.6, 25.4, 1.15), (25.8, 31.5, 1.15), (31.8, 37.1, 1.15), (37.3, 41.4, 1.15), (42.9, 49.6, 1.7), (51.2, 57.4, 1.7)] {
                let low = if n == 1 && from < 14. { raised } else { row };
                self.windows(EAST, 1., SOUTH - to, SOUTH - from, low, panes);
            }
        }
    }
    /// Piles on the slope of the bank, with the dark wall of the road behind them.
    fn piles(&self) {
        let round = &*ROUND;
        self.block(ROUGH, [(WEST + EAST) / 2., -0.75, (NORTH + SOUTH) / 2.], [EAST - WEST, 0.5, SOUTH - NORTH], 0x8d8a80);
        for i in 0..=10 {
            for x in [WEST + 0.6, WEST + 6.] {
                let z = js::min(NORTH + 0.6 + f64::from(i) * BAY, SOUTH - 0.8);
                let low = self.ground(x, z) - 0.6;
                if low < -1.2 {
                    self.b.solid(round, ROUGH, x, self.y + (low - 0.9) / 2., z, 0.85, -0.9 - low, 0.85, PILE, 0.);
                }
            }
        }
    }
    fn porch(&self) {
        let (back, wing, post) = (SOUTH - PORCH, WEST + 2., WEST + 12.);
        let mid = SOUTH - PORCH / 2.;
        self.block(ROUGH, [(wing + EAST) / 2., -0.25, mid], [EAST - wing, 0.5, PORCH], 0xbdbab0);
        // Painted panels and square lamps under the roof.
        self.block(Mat::PAINT, [(wing + EAST) / 2., 9.42, mid], [EAST - wing - 0.2, 0.12, PORCH - 0.2], 0x7d8f74);
        for x in [wing + 3., wing + 7., wing + 11., wing + 14.5] {
            for z in [back + 3., back + 8.] {
                self.block(Mat::STRIP, [x, 9.33, z], [0.6, 0.06, 0.6], 0xfff3d8);
            }
        }
        for (x, z) in [(post, SOUTH - 0.8), (EAST - 0.8, SOUTH - 0.8), (EAST - 0.8, SOUTH - 6.6)] {
            self.pillar(x, z, 0., 9.4);
        }
        // Wall of glass behind it, with the doors.
        let wide = post - wing;
        self.block(Mat::PAINT, [(wing + EAST) / 2., 4.75, back - 0.08], [EAST - wing, 9.4, 0.14], 0xc6c4bc);
        self.block(Mat::PAINT, [wing + wide / 2., 4.6, back + 0.01], [wide - 0.6, 8.6, 0.06], 0x4b5753);
        self.block(Mat::GLASS, [wing + wide / 2., 4.6, back + 0.07], [wide - 0.6, 8.6, 0.04], 0x93a8a2);
        for i in 0..=8 {
            self.block(Mat::PAINT, [wing + 0.3 + (wide - 0.6) * f64::from(i) / 8., 4.6, back + 0.1], [0.08, 8.6, 0.08], 0x8b9390);
        }
        for h in [2.6, 4., 5.4, 6.8, 8.2] {
            self.block(Mat::PAINT, [wing + wide / 2., h, back + 0.1], [wide - 0.6, 0.08, 0.08], 0x8b9390);
        }
        self.block(Mat::STRIP, [wing + wide / 2., 1.3, back + 0.075], [3.8, 2.2, 0.03], 0xe9e4d2);
        for i in 0..=4 {
            self.block(Mat::STEEL, [wing + wide / 2. - 1.9 + 0.95 * f64::from(i), 1.3, back + 0.12], [0.07, 2.3, 0.07], 0xa9b0af);
        }
        // A gallery beside the road at the level of the upper floor, over a shuttered shop.
        self.block(Mat::PAINT, [(post + EAST) / 2., 4.75, mid], [EAST - post - 0.5, 0.14, PORCH - 0.6], 0xb9b7ae);
        self.wall(&[[post, SOUTH - 0.45], [EAST - 0.45, SOUTH - 0.45], [EAST - 0.45, back]], 4.7, 5.75);
        self.wall(&[[EAST - 0.6, back], [EAST - 0.6, SOUTH - 0.6], [post, SOUTH - 0.6]], 4.7, 5.75);
        self.block(Mat::PAINT, [(post + EAST) / 2., 1.6, back + 0.08], [EAST - post - 1.6, 3., 0.1], 0xdedcd3);
        // The board of the exit hangs on the gallery (27056, 30909).
        let board = mat("guil-exit-board");
        if !self.b.kit.has(board) {
            painted(&self.b.kit, "guil-exit-board", canvas_map(1280., 170., |p, w, h| {
                p.set_fill_style(hex(0x1d6fd0));
                p.fill_rect(0., 0., w, h);
                let text = |t: &str, x: f64, y: f64, size: f64, wide: f64| {
                    p.set_font(Font::new(station_font(true, t), 700, size));
                    p.set_fill_style(css("#ffffff"));
                    p.set_text_align(Align::Center);
                    p.set_text_baseline(Baseline::Middle);
                    p.fill_text(t, x, y, Some(wide));
                };
                p.set_stroke_style(css("#ffffff"));
                p.set_line_width(5.);
                p.begin_path();
                p.arc(130., 85., 56., 0., PI * 2.);
                p.stroke();
                text("142", 130., 62., 26., 90.);
                text("1호선", 130., 95., 34., 94.);
                text("구일역", 390., 88., 108., 340.);
                text("Guil Station", 720., 56., 48., 300.);
                text("九一站  クイル駅", 720., 116., 34., 300.);
                p.stroke_rect(935., 50., 68., 72.);
                text("1", 969., 88., 58., 50.);
                text("출입구", 1110., 64., 48., 180.);
                text("Entrance / Exit", 1110., 114., 26., 180.);
            }), 0.92);
        }
        self.b.own_sign(board);
        let (z, h) = (SOUTH - 0.36, 6.2);
        let half = (EAST - post) / 2. - 0.55;
        let x = (post + EAST) / 2.;
        self.block(Mat::PAINT, [x, h, z - 0.06], [half * 2. + 0.1, half * 0.29, 0.12], 0x2a3038);
        let face = |u: f64, v: f64| (v3(x + half * (2. * u - 1.), self.y + h + half * 0.133 * (2. * v - 1.), z + 0.012), [u, v]);
        self.b.quad_uv(board, [face(0., 0.), face(1., 0.), face(1., 1.), face(0., 1.)], WHITE);
        // Steps across the whole porch.
        let low = WALK;
        let n = js::ceil(-low / 0.165);
        // The last one is the walk itself.
        for i in js::range_to(0., n - 1.) {
            let top = low * (i + 1.) / n;
            self.block(ROUGH, [(wing + EAST) / 2., (top + low - 0.3) / 2., SOUTH + 0.32 * (i + 0.5)], [EAST - wing, top - low + 0.3, 0.32], 0xaeaba1);
        }
        for x in [wing + 0.2, post, EAST - 0.2] {
            let end = SOUTH + 0.32 * n;
            let rail = |z: f64, h: f64| v3(x, self.y + h, z);
            self.b.rod(Mat::STEEL, rail(SOUTH, 0.9), rail(end, low + 0.9), 0.03, 0xb4b9ba, 0.);
            for (z, h) in [(SOUTH, 0.), (end, low)] {
                self.b.rod(Mat::STEEL, rail(z, h), rail(z, h + 0.9), 0.03, 0xb4b9ba, 0.);
            }
        }
    }
    /// Raised ground between the `west` and `east` edges, given as [x, z, height].
    fn bank(&self, west: &[[f64; 3]], east: &[[f64; 3]]) {
        let at = |[x, z, h]: [f64; 3]| (v3(x, self.y + h, z), [x / 1.2, z / 1.2]);
        for (w, e) in west.windows(2).zip(east.windows(2)) {
            self.b.quad_uv(PAVING, [at(w[1]), at(e[1]), at(e[0]), at(w[0])], WHITE);
        }
        // Round the outside: down the west, along the south, up the east and back.
        let ring: Vec<[f64; 3]> = west.iter().chain(east.iter().rev()).chain(&west[..1]).copied().collect();
        let mut run = 0.;
        for q in ring.windows(2) {
            let [[x, z, h], [u, w, k]] = [q[0], q[1]];
            let next = run + js::hypot(&[u - x, w - z]);
            if next - run < 0.01 {
                continue;
            }
            let foot = |x: f64, z: f64, h: f64| js::min(self.ground(x, z), h) - 0.8;
            let at = |x: f64, z: f64, run: f64, h: f64| (v3(x, self.y + h, z), [run / 2.4, h / 1.2]);
            self.b.quad_uv(WALL, [at(x, z, run, foot(x, z, h)), at(u, w, next, foot(u, w, k)), at(u, w, next, k), at(x, z, run, h)], WHITE);
            run = next;
        }
    }
    fn walk(&self) {
        let level = |[x, z]: [f64; 2]| [x, z, WALK];
        self.bank(&EDGE.map(|[_, z]| level([EAST - 0.1, z])), &EDGE.map(level));
        self.bank(&[SOUTH, LANDING].map(|z| level([WEST + 2., z])), &[SOUTH, LANDING].map(|z| level([EDGE[2][0], z])));
        // South along the road, down to the paving.
        let (a, b) = (-9456., EDGE[2][0]);
        let end = |x: f64| [x, RAMP, js::min(self.ground(x, RAMP) + 0.03, WALK)];
        self.bank(&[level([a, LANDING]), end(a)], &[level([b, LANDING]), end(b)]);
        // The hedge on the edge, over the wall.
        let line = [EDGE.map(level).as_slice(), &[level([b, LANDING]), end(b)]].concat();
        for q in line.windows(2) {
            let [[x, z, h], [u, w, k]] = [q[0], q[1]];
            let long = js::hypot(&[u - x, w - z]);
            let at = |t: f64, side: f64, up: f64| v3(x + (u - x) * t - side, self.y + h + (k - h) * t + up, z + (w - z) * t);
            let (n, m) = (long / 1.5, 0.9);
            let face = |[p, q]: [[f64; 2]; 2], lo: f64, hi: f64| {
                // From the southern end to the northern one, as it is seen from the road.
                let corners = [(1., p, [0., lo]), (0., p, [n, lo]), (0., q, [n, hi]), (1., q, [0., hi])];
                self.b.quad_uv(HEDGE, corners.map(|(t, [side, up], uv)| (at(t, side, up), uv)), WHITE);
            };
            face([[0.06, -0.05], [0.12, m]], 0., 0.6);
            face([[0.12, m], [0.88, m]], 0.6, 1.1);
            face([[0.88, m], [0.94, -0.05]], 1.1, 1.7);
        }
    }
    fn roof(&self) {
        // One sign over each side: both photographs show it whole above the parapet.
        let z = SOUTH - 30.7;
        SIGN.stand(self.b, [EAST - 0.7, self.y + ROOF + 0.1, z], HALF);
        SIGN.stand(self.b, [WEST + 0.7, self.y + ROOF + 0.1, z], -HALF);
        // Tank house and stair head (25641).
        self.block(ROUGH, [WEST + 5.5, ROOF + 0.7, NORTH + 5.8 * BAY], [4., 2.6, 6.], 0x9d9a92);
        self.block(ROUGH, [WEST + 6., ROOF + 0.5, NORTH + 7.4 * BAY], [3.4, 2.2, 4.2], 0xc9c6bb);
        // Two flag poles above the porch (27056).
        for x in [WEST + 6., WEST + 8.4] {
            let foot: Vector3 = v3(x, self.y + ROOF - 0.6, SOUTH - 1.2);
            self.b.rod(Mat::STEEL, foot, v3(x, self.y + ROOF + 7., SOUTH - 1.2), 0.045, 0xc9cccc, 0.);
        }
    }
}
/// Stone, paving and leaves of the bank.
fn grounds(b: &Batch) {
    if b.kit.has(ROUGH) {
        return;
    }
    b.kit.set("guil-house-stone", Material { roughness: 0.86, ..Material::standard() });
    // Courses of cut stone, 0.6 by 0.3 m.
    let wall = canvas_map(512., 256., |p, w, h| {
        p.set_fill_style(css("#5f5d55"));
        p.fill_rect(0., 0., w, h);
        let (bw, bh) = (w / 4., h / 4.);
        for j in 0..4 {
            for i in 0..5 {
                p.set_fill_style(css(["#918d80", "#87847a", "#9a968a", "#7f7c72", "#8e897b"][(i % 4 * 3 + j * 7) % 5]));
                p.fill_rect((i as f64 - if j % 2 == 0 { 0. } else { 0.5 }) * bw + 2., j as f64 * bh + 2., bw - 4., bh - 4.);
            }
        }
    });
    b.kit.set("guil-house-wall", Material { map: Some(Arc::new(wall.repeating())), roughness: 0.94, ..Material::standard() });
    let paving = canvas_map(256., 256., |p, w, h| {
        p.set_fill_style(css("#7f807c"));
        p.fill_rect(0., 0., w, h);
        for i in 0..16 {
            p.set_fill_style(css(["#a09f98", "#979791", "#a7a59d", "#9b9a93"][(i * 5 + i / 4) % 4]));
            p.fill_rect((i % 4) as f64 * w / 4. + 1., (i / 4) as f64 * h / 4. + 1., w / 4. - 2., h / 4. - 2.);
        }
    });
    b.kit.set("guil-house-paving", Material { map: Some(Arc::new(paving.repeating())), roughness: 0.92, ..Material::standard() });
    let hedge = canvas_map(256., 256., |p, w, h| {
        p.set_fill_style(css("#2b3a20"));
        p.fill_rect(0., 0., w, h);
        let rng = random(4417.);
        for i in 0..1500 {
            p.set_fill_style(css(["#3c5229", "#4a6330", "#33481f", "#587239", "#2f4220"][i % 5]));
            let (x, y, r) = (rng.next() * w, rng.next() * h, 2. + rng.next() * 4.);
            p.fill_rect(x - r, y - r * 0.6, r * 2., r * 1.2);
        }
    });
    b.kit.set("guil-house-hedge", Material { map: Some(Arc::new(hedge.repeating())), roughness: 1., ..Material::standard() });
}
/// White tiles in panels of 1.2 by 0.6 m with dark joints.
fn tiles(b: &Batch) {
    if b.kit.has(TILES) {
        return;
    }
    let map = canvas_map(512., 512., |p, w, h| {
        p.set_fill_style(css("#cfcdc5"));
        p.fill_rect(0., 0., w, h);
        for i in 0..24 {
            for j in 0..24 {
                p.set_fill_style(css(["#ffffff20", "#00000008", "#ffffff0c", "#00000012", "#ffffff14"][(i * 7 + j * 11) % 5]));
                p.fill_rect(i as f64 * w / 24. + 1., j as f64 * h / 24. + 1., w / 24. - 2., h / 24. - 2.);
            }
        }
        p.set_fill_style(css("#5a5c5a"));
        for i in 0..2 {
            p.fill_rect(f64::from(i) * w / 2., 0., 5., h);
        }
        for j in 0..4 {
            p.fill_rect(0., f64::from(j) * h / 4., w, 4.);
        }
    });
    b.kit.set("guil-house-tiles", Material { map: Some(Arc::new(map.repeating())), roughness: 0.42, ..Material::standard() });
}
pub fn guil_house(b: &Batch, land: &dyn Land) {
    tiles(b);
    grounds(b);
    let level = js::max_of([NORTH + 6., (NORTH + SOUTH) / 2., SOUTH].map(|z| pavement(land, EAST + 2., z)));
    let house = House { b, land, y: level + RISE };
    house.walls();
    house.openings();
    house.piles();
    house.porch();
    house.walk();
    house.roof();
}
