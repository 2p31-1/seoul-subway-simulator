//! Seodongtan (P157-1): the building beside the tracks, from the square in the
//! north-east (photographs 2009 and 2019 on Commons, 960 and 500 pixels wide).
//!
//! The front bends with the turning lane. White louvres run along the upper
//! storey and go on over an open deck on columns at the right end; a glass
//! canopy on red brackets covers the doors. The plan is OSM 476321278 in map
//! coordinates, so it stays in place whichever train passes. Heights and the
//! division along the front are read off the photographs; the part left of the
//! doors is not on any of them and repeats the rest.
use super::street_face::{board, cut_letters, entrance_board, spaced, street_glass};
use crate::canvas::css;
use crate::geom::*;
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::*;
use crate::scene::platform_finish::ROOF_DECK;
use crate::scene::verge::verge_land;

/// Front of the footprint from the left hand of somebody on the square.
const PLAN: [[f64; 2]; 11] = [
    [6588.8, 41081.1],
    [6586.7, 41076.4],
    [6583.2, 41070.9],
    [6578.1, 41065.5],
    [6572.7, 41060.2],
    [6564.6, 41054.6],
    [6554.2, 41050.4],
    [6547.2, 41047.6],
    [6539.8, 41045.7],
    [6533.3, 41044.5],
    [6526.9, 41045.1],
];
const PANEL: Mat = mat("front-panel");
const SKIN: u32 = 0xe4e5e1;
const SLAT: u32 = 0xf0f0ec;
const STONE: u32 = 0xb5b2ac;
const PANE: u32 = 0x7fb0a8;
const RED: u32 = 0x8e1f22;
/// Middle of the doors, and where the open deck begins.
const DOORS: f64 = 27.;
const DECK: f64 = 54.;
const STOREY: f64 = 4.3;
const TOP: f64 = 9.8;

struct Plan {
    marks: Vec<f64>,
}
impl Plan {
    fn new() -> Self {
        let mut marks = vec![0.];
        for w in PLAN.windows(2) {
            marks.push(marks[marks.len() - 1] + js::hypot(&[w[1][0] - w[0][0], w[1][1] - w[0][1]]));
        }
        Self { marks }
    }
    fn length(&self) -> f64 {
        self.marks[self.marks.len() - 1]
    }
    /// Point of the front and the direction to the right.
    fn at(&self, t: f64) -> ([f64; 2], [f64; 2]) {
        let point = |t: f64| {
            let t = js::min(self.length(), js::max(0., t));
            let i = (1..self.marks.len() - 1).find(|&i| t < self.marks[i]).unwrap_or(self.marks.len() - 1);
            let k = (t - self.marks[i - 1]) / (self.marks[i] - self.marks[i - 1]);
            [0, 1].map(|j| PLAN[i - 1][j] + (PLAN[i][j] - PLAN[i - 1][j]) * k)
        };
        // Over 5 m, so the corners of the map outline do not show.
        let (p, q) = (point(t - 2.5), point(t + 2.5));
        let n = js::hypot(&[q[0] - p[0], q[1] - p[1]]);
        (point(t), [(q[0] - p[0]) / n, (q[1] - p[1]) / n])
    }
}

/// `rail` is the level of the rails at the platforms.
pub fn seodongtan_front(b: &Batch, rail: f64) {
    let Some(land) = verge_land(&b.course) else { return };
    let Some(ground) = land.ground.as_ref() else { return };
    let plan = Plan::new();
    let length = plan.length();
    // `v` metres out from the front, towards the square.
    let flat = |t: f64, v: f64| {
        let ([x, z], [dx, dz]) = plan.at(t);
        [x - dz * v, z + dx * v]
    };
    let level = {
        let [x, z] = flat(DOORS, 3.);
        js::max(ground(x, z), rail - 3.) + 0.15
    };
    let at = |t: f64, v: f64, y: f64| {
        let [x, z] = flat(t, v);
        v3(x, level + y, z)
    };
    let foot = |t: f64, v: f64| {
        let [x, z] = flat(t, v);
        js::min(-0.4, ground(x, z) - level - 0.4)
    };
    // Upright wall between two heights, in pieces short enough for the curve.
    let wall = |key: Mat, [p, q]: [f64; 2], v: f64, [low, high]: [f64; 2], color: u32, tile: f64| {
        let n = js::max(1., js::ceil((q - p) / 2.4));
        for i in js::range(0., n) {
            let (e, f) = (p + (q - p) * i / n, p + (q - p) * (i + 1.) / n);
            b.quad(key, at(e, v, low), at(f, v, low), at(f, v, high), at(e, v, high), color, tile);
        }
    };
    let floor = |key: Mat, [p, q]: [f64; 2], [u, v]: [f64; 2], y: f64, color: u32| {
        let n = js::max(1., js::ceil((q - p) / 2.4));
        for i in js::range(0., n) {
            let (e, f) = (p + (q - p) * i / n, p + (q - p) * (i + 1.) / n);
            b.quad(key, at(e, u, y), at(f, u, y), at(f, v, y), at(e, v, y), color, 2.4);
        }
    };
    // Box standing square to the front.
    let block = |key: Mat, t: f64, v: f64, [low, high]: [f64; 2], wide: f64, thick: f64, color: u32| {
        let (_, [dx, dz]) = plan.at(t);
        let p = at(t, v, (low + high) / 2.);
        b.block(key, p.x, p.y, p.z, thick, high - low, wide, color, js::atan2(dx, dz));
    };
    let bar = |[p, q]: [f64; 2], v: f64, y: f64, r: f64, color: u32| {
        let n = js::max(1., js::ceil((q - p) / 3.1));
        for i in js::range(0., n) {
            let (e, f) = (p + (q - p) * i / n, p + (q - p) * (i + 1.) / n);
            b.rod(Mat::PAINT, at(e, v, y), at(f, v, y), r, color, r * 2.6);
        }
    };
    let sign = |key: Mat, t: f64, v: f64, y: f64, w: f64, h: f64| {
        let (_, [dx, dz]) = plan.at(t);
        let p = at(t, v, y);
        b.solid(&UNITS.plane, key, p.x, p.y, p.z, w, h, 1., WHITE, js::atan2(-dz, dx));
    };
    let glass = street_glass(b);
    let glazing = |[p, q]: [f64; 2], v: f64, [low, high]: [f64; 2], [every, rise]: [f64; 2], pane: u32| {
        wall(glass, [p, q], v, [low, high], pane, 4.);
        let n = js::max(1., js::round((q - p) / every));
        for i in js::range_to(0., n) {
            block(Mat::PAINT, p + (q - p) * i / n, v + 0.04, [low, high], 0.07, 0.1, 0xdfe2df);
        }
        let m = js::max(1., js::round((high - low) / rise));
        for j in js::range_to(0., m) {
            bar([p, q], v + 0.04, low + (high - low) * j / m, 0.035, 0xdfe2df);
        }
    };

    // Body: wall behind the louvres, back, ends and roof. The rear of the
    // footprint steps in behind the deck.
    let depth = |t: f64| if t < 45. { -17. } else { -9. };
    let body = [0., DECK];
    wall(PANEL, body, -0.55, [STOREY, 8.7], SKIN, 2.4);
    for [p, q] in [[0., 45.], [45., DECK]] {
        let u = depth(p);
        wall(PANEL, [p, q], u, [foot(p, u), 8.7], SKIN, 2.4);
        floor(ROOF_DECK, [p, q], [u, -0.55], 8.7, 0x9a9d9c);
    }
    for (t, u, v) in [(0., depth(0.), 0.), (45., depth(0.), depth(46.)), (DECK, depth(46.), -0.1)] {
        b.quad(PANEL, at(t, u, foot(t, u)), at(t, v, foot(t, v)), at(t, v, 8.7), at(t, u, 8.7), SKIN, 2.4);
    }
    // Upper floor: its edge and soffit carry on as the open deck.
    wall(PANEL, [0., length], 0., [STOREY - 0.55, STOREY], SKIN, 2.4);
    floor(Mat::CEMENT, [0., length], [-9., 0.], STOREY - 0.55, 0xb9b8b3);
    floor(Mat::CEMENT, [DECK, length], [-9., 0.], STOREY, 0xa6a5a0);
    wall(PANEL, [DECK, length], -9., [STOREY - 0.55, STOREY + 1.1], SKIN, 2.4);
    for t in js::upto(DECK + 5., length, 5.6) {
        for v in [-0.9, -7.8] {
            let p = at(t, v, 0.);
            let low = foot(t, v);
            let high = STOREY - 0.5;
            b.solid(&UNITS.pillar, Mat::BASE, p.x, level + (low + high) / 2., p.z, 0.8, high - low, 0.8, STONE, 0.);
        }
    }

    // Ground floor: plinth, stone piers and green glass, open at the doors.
    let half = 5.2;
    let open = [DOORS - half, DOORS + half];
    for [p, q] in [[0., open[0]], [open[1], DECK]] {
        wall(PANEL, [p, q], -0.3, [foot(p, 0.), 0.45], STONE, 2.4);
        wall(PANEL, [p, q], -0.3, [3.1, STOREY - 0.5], SKIN, 2.4);
        let n = js::round((q - p) / 7.);
        for i in js::range(0., n) {
            let (e, f) = (p + (q - p) * i / n, p + (q - p) * (i + 1.) / n);
            glazing([e + 0.45, f - 0.45], -0.4, [0.45, 3.1], [1.25, 0.88], PANE);
        }
        for i in js::range_to(0., n) {
            let t = p + (q - p) * i / n;
            block(PANEL, t, -0.35, [foot(t, 0.), STOREY - 0.5], 0.9, 0.7, STONE);
        }
    }
    for t in open {
        block(PANEL, t, 0.35, [foot(t, 0.4), 3.95], 0.95, 1.3, STONE);
    }
    // Doors: two pairs stand open on the dark hall, glass between them.
    wall(Mat::STEEL, open, -1.2, [0., 3.1], 0x2a3033, 2.);
    wall(Mat::DIM, [open[0] + 1., open[1] - 1.], -1.18, [2.8, 2.88], 0xf2efe2, 1.);
    floor(Mat::TILE, open, [-1.2, 0.9], 0.03, 0xa9a8a3);
    let inner = [open[0] + 0.5, open[1] - 0.5];
    let part = |i: f64| inner[0] + (inner[1] - inner[0]) * i / 5.;
    for i in [1., 2., 4.] {
        glazing([part(i), part(i + 1.)], 0.1, [0.05, 2.55], [1., 2.5], 0x8fb0b0);
        wall(Mat::PAINT, [part(i), part(i + 1.)], 0.16, [1.62, 1.86], 0xc6c51f, 1.);
    }
    for i in js::range_to(0., 5.) {
        block(Mat::STEEL, part(i), 0.1, [0., 2.6], 0.12, 0.16, 0xc3c8c9);
    }
    wall(PANEL, inner, 0.1, [2.55, 3.95], 0xc3c8c9, 2.4);
    let board_key = entrance_board(b, "seodongtan-way-in", &[("P157-1", "#2a62b8")], ["서동탄", "Seodongtan", "西東灘"], "1");
    block(Mat::PAINT, DOORS, 0.62, [2.95, 3.85], 9.4, 0.2, 0x1d4f9e);
    sign(board_key, DOORS, 0.74, 3.4, 7.6, 0.87);

    // Glass canopy on red brackets.
    let cover = [DOORS - 9., DECK - 0.6];
    floor(glass, cover, [0., 2.5], STOREY + 0.02, 0xa9c4c0);
    bar(cover, 2.5, STOREY + 0.04, 0.09, 0xd9dcda);
    for t in js::upto(cover[0], cover[1] + 0.1, 1.85) {
        let (p, q, r) = (at(t, 0., STOREY - 0.62), at(t, 2.4, STOREY - 0.1), at(t, 0., STOREY - 0.06));
        for o in [-0.07, 0.07] {
            let near = |v: f64, y: f64| at(t + o, v, y);
            b.quad(Mat::PAINT, near(0., STOREY - 0.62), near(2.4, STOREY - 0.2), near(2.4, STOREY - 0.03), near(0., STOREY - 0.03), RED, 1.);
        }
        b.rod(Mat::PAINT, p, q, 0.05, RED, 0.16);
        b.rod(Mat::PAINT, r, at(t, 2.4, STOREY - 0.05), 0.04, RED, 0.16);
    }

    // Window over the doors in a plain white surround.
    let around = [DOORS - 5.4, DOORS + 5.2];
    wall(PANEL, around, 0.12, [STOREY, 8.1], 0xeeeeea, 2.4);
    for t in around {
        b.quad(PANEL, at(t, -0.55, STOREY), at(t, 0.12, STOREY), at(t, 0.12, 8.1), at(t, -0.55, 8.1), 0xeeeeea, 2.4);
    }
    glazing([DOORS - 3.6, DOORS + 3.6], 0.16, [4.95, 7.55], [1.2, 1.3], 0x7fa9b4);

    // Louvres. The name hangs in one gap; another opens on the deck.
    let name = [35.2, 44.4];
    let gap = [61.5, 66.5];
    for y in js::upto(STOREY + 0.2, TOP, 0.29) {
        let mut runs = vec![[0., length]];
        for ([p, q], [low, high]) in [(around, [STOREY, 8.1]), (name, [5.7, 9.7]), (gap, [5.9, 8.7])] {
            if y > low && y < high {
                runs = runs.iter().flat_map(|&[a, z]| if q <= a || p >= z { vec![[a, z]] } else { vec![[a, p], [q, z]] }).collect();
            }
        }
        for run in runs {
            bar(run, 0.22, y, 0.05, SLAT);
        }
    }
    for t in js::through(0., length, 5.8) {
        let inside = t > around[0] && t < around[1];
        block(Mat::PAINT, t, 0.1, [if inside { 8.1 } else { STOREY }, TOP + 0.25], 0.16, 0.34, SLAT);
    }
    for t in [name[0], name[1], gap[0], gap[1]] {
        block(Mat::PAINT, t, 0.1, [STOREY, TOP + 0.1], 0.14, 0.3, SLAT);
    }
    let blue = 0x2d4c9b;
    let letters = cut_letters(b, "seodongtan-letters", [1024., 416.], &[("서동탄역", 0.32, 0.5, 0.06, blue), ("Seodongtan Station 西東灘驛", 0.82, 0.21, 0., blue)]);
    for i in 0..4 {
        sign(letters, (name[0] + name[1]) / 2., 0.3 - 0.04 * i as f64, 7.7, 8.6, 3.49);
    }
    for y in [6.75, 8.9] {
        bar(name, 0.1, y, 0.03, 0x9aa0a2);
    }

    // Paving up to the lane, and the dark blade with the name.
    let clear = |x: f64, z: f64, gap: f64| land.rail_pier_clear.as_ref().is_none_or(|clear| clear(x, z, gap));
    let (n, m) = (js::ceil(length / 2.4), 4.);
    for i in js::range(0., n) {
        for j in js::range(0., m) {
            let (p, q) = (length * i / n, length * (i + 1.) / n);
            let (u, v) = (0.2 + 8.8 * j / m, 0.2 + 8.8 * (j + 1.) / m);
            let [x, z] = flat((p + q) / 2., (u + v) / 2.);
            if clear(x, z, 1.8) {
                let on = |t: f64, v: f64| {
                    let [x, z] = flat(t, v);
                    v3(x, ground(x, z) + 0.1, z)
                };
                b.quad(Mat::TILE, on(p, u), on(q, u), on(q, v), on(p, v), 0xb5b1a8, 1.2);
            }
        }
    }
    let (t, v) = (DECK - 2., 6.8);
    let [x, z] = flat(t, v);
    if clear(x, z, 1.2) {
        let low = ground(x, z) - level;
        block(Mat::PAINT, t, v, [low - 0.2, low + 7.6], 1.5, 0.42, 0x2a2b2e);
        let blade = board(b, "seodongtan-blade", [256., 1024.], 0.5, |p, w, h| {
            p.set_fill_style(css("#2f3033"));
            p.fill_rect(0., 0., w, h);
            p.set_fill_style(css("#e9e6df"));
            for (i, text) in ["서", "동", "탄", "역"].iter().enumerate() {
                spaced(p, text, [w / 2., h * (0.17 + 0.15 * i as f64)], h * 0.125, 0., w * 0.8);
            }
            p.set_fill_style(css("#c98a4a"));
            spaced(p, "Seodongtan", [w / 2., h * 0.78], h * 0.04, 0., w * 0.84);
            spaced(p, "Station", [w / 2., h * 0.83], h * 0.04, 0., w * 0.84);
            spaced(p, "西東灘驛", [w / 2., h * 0.89], h * 0.05, 0., w * 0.84);
        });
        sign(blade, t, v + 0.22, low + 4.6, 1.34, 5.36);
    }
}
