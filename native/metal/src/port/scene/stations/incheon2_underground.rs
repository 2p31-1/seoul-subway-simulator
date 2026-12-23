//! src/scene/stations/incheon2-underground.ts
//!
//! The underground stations of Incheon Line 2 were fitted out as one set:
//! large pale enamel panels with dark joints, a black skirting, a white
//! hood above the orange screen doors and stairs in the middle of the
//! platform with narrow aisles towards both ends. No posts stand on the
//! platforms except at Gajeong and Incheon City Hall. The plan below keeps
//! what the platform photographs linked from docs/seoul-station-survey.md
//! show to differ. Dimensions are estimated from doors, people and trains.
use super::fit_out::glint;
use super::incheon2::{band, incheon2, seat, stone};
use crate::course::{Course, Platform};
use crate::geom::Color;
use crate::js;
use crate::material::Mat;
use crate::scene::concourse::{Flight, station_hall};
use crate::scene::geometry::*;
use crate::scene::nine_signs::SignKey;
use crate::scene::open_station::Apron;
use crate::scene::platform_details::platform_details;
use crate::scene::platform_finish::GLOSS_PAVING;
use crate::scene::signs::Signs;
use crate::scene::spare_cars::car_centres;
use crate::scene::station_survey::station_survey;

#[derive(Clone, Copy, PartialEq)]
enum Lamp {
    Cross,
    Long,
    Disc,
}
use Lamp::{Cross, Disc, Long};
#[derive(Clone, Copy, PartialEq)]
enum Floor {
    Bars,
    Dashes,
    Check,
    Edge,
    Wave,
}
#[derive(Clone, Copy)]
pub struct Plan {
    /// Width of the continuous light slot between the hood and the ceiling.
    cove: f64,
    /// The same along the outer wall.
    wash: bool,
    /// Fixture, distance from the platform edge and pitch.
    lamps: &'static [(Lamp, f64, f64)],
    posts: Option<u32>,
    floor: Option<Floor>,
    stone: bool,
    blue: bool,
    /// Unyeon lies in a cutting under an open steel deck.
    deck: bool,
}
const PLAN: Plan = Plan { cove: 0., wash: false, lamps: &[], posts: None, floor: None, stone: false, blue: false, deck: false };
const RED: u32 = 0xb51f2c;
const SHELL: u32 = 0xdedbd4;
fn plan(code: &str) -> Option<Plan> {
    let lit = |lamps| Plan { lamps, ..PLAN };
    let bars = |lamps| Plan { lamps, floor: Some(Floor::Bars), ..PLAN };
    Some(match code {
        "I203" => Plan { cove: 0.14, blue: true, ..bars(&[(Long, 3.9, 4.2), (Disc, 2.1, 4.2)]) },
        "I204" => Plan { cove: 0.14, ..bars(&[(Cross, 3.3, 4.2), (Disc, 1.9, 4.2)]) },
        "I205" => Plan { cove: 0.5, ..lit(&[(Cross, 2.9, 4.2)]) },
        "I206" => Plan { cove: 0.5, wash: true, ..lit(&[(Cross, 2.7, 4.2)]) },
        "I209" => Plan { cove: 0.42, floor: Some(Floor::Dashes), ..lit(&[(Cross, 2.9, 4.2), (Disc, 1.9, 4.2)]) },
        "I210" => Plan { floor: Some(Floor::Dashes), ..lit(&[(Cross, 2.9, 4.2), (Disc, 1.25, 4.2)]) },
        "I211" => Plan { posts: Some(SHELL), ..bars(&[(Cross, 2.7, 2.8), (Disc, 1.1, 2.8)]) },
        "I212" => lit(&[(Cross, 2.9, 2.1), (Disc, 1.1, 4.2)]),
        "I213" => lit(&[(Cross, 2.9, 4.2), (Disc, 1.2, 2.8)]),
        "I214" => lit(&[(Long, 3.7, 4.2), (Disc, 1.2, 4.2), (Disc, 2.4, 4.2)]),
        "I215" => Plan { cove: 0.2, floor: Some(Floor::Dashes), ..lit(&[(Disc, 2.3, 2.8)]) },
        "I216" => Plan { wash: true, ..lit(&[(Cross, 2.8, 4.2), (Disc, 1.2, 4.2)]) },
        "I217" => lit(&[(Cross, 2.8, 4.2), (Disc, 1.2, 2.8)]),
        "I218" => Plan { cove: 0.2, floor: Some(Floor::Edge), ..lit(&[(Cross, 2.9, 4.2)]) },
        "I219" => Plan { floor: Some(Floor::Wave), ..lit(&[(Long, 1.1, 1.75), (Long, 3.6, 4.2), (Disc, 2.3, 4.2)]) },
        "I220" => Plan { floor: Some(Floor::Check), ..lit(&[(Long, 1.1, 1.75), (Long, 3.6, 4.2), (Disc, 2.3, 4.2)]) },
        "I221" => Plan { posts: Some(RED), ..lit(&[(Disc, 1.2, 2.8), (Disc, 2.4, 4.2), (Cross, 3.2, 8.4)]) },
        "I222" => lit(&[(Cross, 2.9, 4.2), (Disc, 1.2, 4.2)]),
        "I223" => Plan { stone: true, ..lit(&[(Cross, 2.8, 2.8), (Disc, 1.2, 4.2)]) },
        "I224" => bars(&[(Cross, 1.3, 4.2), (Long, 2.9, 4.2), (Disc, 2.1, 4.2)]),
        "I225" => bars(&[(Cross, 1.3, 4.2), (Long, 3., 4.2), (Disc, 2.1, 4.2)]),
        "I227" => Plan { deck: true, ..PLAN },
        _ => return None,
    })
}
pub fn incheon2_underground(c: &Course, st: &Platform) -> Option<Plan> {
    if c.line.code != "Kb" || st.outside || incheon2(c, st).is_some() {
        return None;
    }
    plan(&st.stop.code)
}

/// Unyeon lies in an open cutting and has its hall beside the track.
pub fn incheon2_hall(st: &Platform) -> bool {
    !plan(&st.stop.code).is_some_and(|p| p.deck)
}

const JOINT: u32 = 0x585a5b;
const CHARCOAL: u32 = 0x2a2c2f;
/// Service rooms narrow the platform beyond the stairs.
const ROOM: f64 = 16.2;
pub const AISLE: f64 = 3.5;
const FOOT: f64 = 12.4;
/// Half length of the opening in the ceiling over the stairs.
const SHAFT: f64 = FOOT - 1.9;
const RISE: f64 = 0.157;
const RUN: f64 = 0.292;
const STEPS: f64 = 33.;

/// Offsets from the middle of a station that keep their place on the ground
/// in both running directions, though local chainage runs the other way on
/// the return. Those of a stair bank count outwards from its middle.
#[derive(Clone, Copy)]
pub struct Along {
    d: f64,
    dir: f64,
    side: f64,
    bank: f64,
}
impl Along {
    pub fn new(d: f64, dir: f64) -> Self {
        Self { d, dir, side: 1., bank: 0. }
    }
    pub fn bank(self, side: f64, bank: f64) -> Self {
        Self { side, bank, ..self }
    }
    pub fn at(&self, t: f64) -> f64 {
        self.d + self.side * (self.bank + t) * self.dir
    }
    /// Both ends in the order of the line.
    pub fn run(&self, from: f64, to: f64) -> (f64, f64) {
        let (p, q) = (self.at(from), self.at(to));
        (js::min(p, q), js::max(p, q))
    }
}
/// Multiples of the pitch between two offsets, with their number.
pub fn span(from: f64, to: f64, pitch: f64) -> impl Iterator<Item = (f64, f64)> {
    js::range(js::ceil(from / pitch - 1e-6), f64::INFINITY).take_while(move |i| i * pitch <= to + 1e-6).map(move |i| (i * pitch, i))
}
/// Lateral position at a distance from the platform edge.
pub type Lateral<'a> = &'a dyn Fn(f64) -> f64;

pub fn incheon2_interior(b: &Batch, st: &Platform, plan: &Plan, aprons: &[Apron], labels: &Signs, a: f64, z: f64, f: f64, y: f64) {
    let dir = b.course.dir;
    // The box over the tracks stays under the floor of the ticket hall.
    let below = station_hall(&b.course, st).is_some();
    let y = if below { js::min(y, f + STEPS * RISE - 0.24) } else { y };
    let (route, id) = (&*b.course.line.code, &*st.stop.code);
    let survey = station_survey(route, id);
    let line = Along::new(st.d, dir);
    let at = |t: f64| line.at(t);
    let end = js::min(st.d - a, z - st.d);
    let roof = if plan.deck { y - 0.5 } else { f + 3.55 };
    let upper = y + 2.1;
    // Over the tracks the box stays dark above the hood.
    let dark = if plan.deck { 0x8b8e90 } else { 0x454749 };
    let shafts = [[aprons[0].left, aprons[0].right - AISLE], [aprons[1].left + AISLE, aprons[1].right]];
    lid(b, [a, z], [aprons[0].left, aprons[1].right], y + 0.16, &[st.d], &shafts, dark);

    // A pale concrete wall stands between the tracks. Its openings, with a
    // post in each, show in the front views of Asiad Stadium and Gajeong.
    let axis = (aprons[0].right + aprons[1].left) / 2.;
    let wall = if plan.deck { 0x9b9a96 } else { 0xb9b8b2 };
    let count = js::floor((end * 2. - 0.6) / 6.3);
    let half = count * 3.15;
    for i in js::range(0., count) {
        let t = -half + (i + 0.5) * 6.3;
        b.box_(Mat::CEMENT, at(t), axis, (y + 0.16 - 0.41) / 2., 0.28, y + 0.57, 4.5, tint(wall, 1.5));
        b.box_(Mat::CEMENT, at(t + 3.15), axis, (y + 0.16 - 0.41) / 2., 0.24, y + 0.57, 0.4, tint(wall, 1.3));
        b.box_(Mat::CEMENT, at(t + 3.15), axis, y - 0.55, 0.26, 1.4, 1.8, tint(wall, 1.1));
        for k in [-1., 1.] {
            b.box_(Mat::STEEL, at(t), axis + k * 0.17, 2.9, 0.06, 0.07, 6.3, 0x55585a);
        }
    }

    for (index, p) in aprons.iter().enumerate() {
        let near = index == 0;
        let s = if near { 1. } else { -1. };
        let edge = if near { p.right } else { p.left };
        let width = p.right - p.left;
        let x = |u: f64| edge - s * u;
        let yaw = s * HALF;
        let detail = platform_details(route, id, if near { dir } else { -dir });
        let tile = detail.tile.or(survey.tile);
        let panel = tint(tile.unwrap_or(0xdad8d3), 2.6);
        let pale = tint(detail.ceiling.or(survey.ceiling).unwrap_or(0xd0cecb), 0.86);
        let white = tint(0xe9e8e4, 3.1);

        // A lined wall from chainage offset t to v. Rows are .9 m high.
        let lined = |t: f64, v: f64, u: f64, top: f64| {
            let face = x(u) + s * 0.012;
            let (lo, hi) = line.run(t, v);
            let (key, color) = if plan.stone { (Mat::GRANITE, stone(tile.unwrap_or(0xaaa8ae), 16.)) } else { (Mat::PAINT, panel) };
            let lining = [P3(x(u), f, 0.62), P3(x(u), f + 0.9, 0.86), P3(x(u), f + 2.2, 1.02), P3(x(u), top, 0.84)];
            b.sweep(key, lo, hi, &lining, color, 1.6, 2.4);
            b.sweep(Mat::GRANITE, lo, hi, &[P(x(u) + s * 0.02, f), P(x(u) + s * 0.02, f + 0.13)], 0x343536, 1., 3.2);
            for h in js::upto(0.86, top - f - 0.2, 0.9) {
                b.sweep(Mat::BASE, lo, hi, &[P(face, f + h), P(face, f + h + 0.016)], JOINT, 1., 3.2);
            }
            for (q, _) in span(t + 0.2, v - 0.2, 1.8) {
                b.box_(Mat::BASE, at(q), face, (f + top) / 2., 0.012, top - f, 0.014, JOINT);
            }
        };
        lined(-ROOM, ROOM, width, roof);
        for k in [-1., 1.] {
            lined(js::min(k * ROOM, k * end), js::max(k * ROOM, k * end), AISLE, roof);
            // Return of the service rooms.
            let w = width - AISLE;
            let mid = x(AISLE + w / 2.);
            b.box_(Mat::PAINT, at(k * ROOM), mid, (f + roof) / 2., w, roof - f, 0.03, panel);
            b.box_(Mat::GRANITE, at(k * (ROOM - 0.03)), mid, f + 0.065, w, 0.13, 0.03, 0x343536);
            for h in js::upto(0.86, roof - f - 0.2, 0.9) {
                b.box_(Mat::BASE, at(k * (ROOM - 0.018)), mid, f + h, w, 0.016, 0.014, JOINT);
            }
            // Steel service door.
            b.box_(Mat::STEEL, at(k * (ROOM - 0.03)), x(AISLE + 1.05), f + 1.05, 0.96, 2.1, 0.05, 0xa7a8a6);
            b.box_(Mat::RUBBER, at(k * (ROOM - 0.06)), x(AISLE + 1.42), f + 1.02, 0.05, 0.14, 0.05, 0x2f3133);
        }
        let depth = |t: f64| if js::abs(t) > ROOM { AISLE } else { width };
        if plan.blue {
            for t in [-15.3, 14.4, 19.8] {
                b.box_(
                    Mat::PAINT,
                    at(t),
                    x(depth(t)) + s * 0.012,
                    (f + roof) / 2. + 0.07,
                    0.014,
                    roof - f - 0.16,
                    0.44,
                    tint(0x9dc0d3, 2.4),
                );
            }
        }

        hood(b, a, z, &x, f, roof, y, plan.deck, white, true);
        door_lamps(b, st, &x, s, f, labels.led, if near { labels.header } else { labels.far_header });
        if plan.deck {
            deck(b, a, z, &x, width, y, f);
        } else {
            ceiling(b, plan, &x, width, roof, pale, &line, end);
        }
        // The stairs climb along the track in both directions, as the ticket hall
        // does. No photograph tells which end of the platform has them.
        let cut = if below { hall_sill(f) } else { upper };
        access(b, &x, width, f, roof, upper, &Along::new(st.d, 1.), white, 1., false, false, cut);
        pavement(b, plan, &x, width, f, &line, end);

        if let Some(posts) = plan.posts {
            let red = posts == RED;
            for t in [-19.6, -14.5, 14.5, 19.6] {
                let u = AISLE - 0.75;
                let d = at(t);
                let h = roof - f;
                b.pole(Mat::PAINT, d, x(u), f + h / 2., 0.55, h, tint(posts, if red { 2.3 } else { 2.6 }));
                b.pole(Mat::STEEL, d, x(u), f + 0.07, 0.565, 0.14, 0x9d9e9c);
                for q in js::upto(0.86, h - 0.2, 0.9) {
                    band(b, Mat::BASE, d, x(u), f + q - 0.008, f + q + 0.008, 0.575, if red { 0x71151d } else { JOINT });
                }
            }
        }

        // Boards, benches, map cases and fire points against the walls.
        for t in [-14.5, 18.9] {
            let u = depth(t);
            b.box_(Mat::PAINT, at(t), x(u) + s * 0.035, f + 1.62, 0.07, 1.03, 1.79, 0xe0692a);
            b.face(labels.name_for(!near), at(t), x(u) + s * 0.074, f + 1.62, 1.74, 0.98, yaw, WHITE, 0.);
            for k in [-1., 1.] {
                for h in [-1., 1.] {
                    b.box_(Mat::STEEL, at(t + k * 0.6), x(u) + s * 0.08, f + 1.62 + h * 0.49, 0.03, 0.07, 0.05, 0xc7c8c6);
                }
            }
        }
        for t in [-19.2, 20.9] {
            b.box_(Mat::RUBBER, at(t), x(AISLE) + s * 0.05, f + 1.62, 0.1, 1.32, 2.7, CHARCOAL);
            b.face(labels.map, at(t), x(AISLE) + s * 0.103, f + 1.52, 2.6, 0.65, yaw, WHITE, 0.);
            b.box_(Mat::STRIP, at(t), x(AISLE) + s * 0.1, f + 2.18, 0.012, 0.12, 2.6, 0xd9e6e8);
        }
        for (t, u) in [(-21., AISLE), (14.6, width), (17.2, AISLE)] {
            seat(b, at(t), x(u - 0.34), f);
        }
        let fire = at(-13.1);
        b.box_(Mat::STEEL, fire, x(width) + s * 0.03, f + 1.05, 0.06, 1.5, 1.15, 0xd8d8d5);
        b.box_(Mat::RED, fire - dir * 0.24, x(width) + s * 0.064, f + 1.32, 0.012, 0.72, 0.5, tint(0xb02020, 0.7));
        for h in [0.62, 1.05, 1.48] {
            b.box_(Mat::GLASS, fire + dir * 0.3, x(width) + s * 0.066, f + h, 0.012, 0.3, 0.38, 0x50565a);
        }
        let vend = at(15.75);
        b.box_(Mat::PAINT, vend, x(width - 0.42), f + 0.92, 0.72, 1.84, 0.8, 0xeef0ee);
        b.box_(Mat::LIGHT, vend, x(width - 0.79), f + 1.3, 0.02, 0.84, 0.62, 0xb9cbd6);

        // Black direction boards, yellow exit boards and paired screens.
        let hang = |t: f64, u: f64, w: f64, h: f64, k: f64, key: SignKey, dark: u32| {
            hang(b, at(t), &x, roof, [u, w, h, k], key, dark);
        };
        hang(-8.6, 1.8, 2.2, f + 2.62, 0.426, labels.platform, CHARCOAL);
        hang(17.6, 1.8, 2.2, f + 2.62, 0.426, labels.platform, CHARCOAL);
        let way_out = if plan.posts.is_none() { 14.9 } else { 13. };
        hang(-way_out, 2.1, 2.08, f + 2.68, 0.44, labels.exit, 0xe9c51d);
        hang(way_out, 2.1, 2.08, f + 2.68, 0.44, labels.exit, 0xe9c51d);
        for t in [-11.4, 10.6] {
            hang(t, 1.95, 2.1, f + 2.72, 0.6, labels.led, 0x15171a);
            b.box_(Mat::PAINT, at(t), x(1.95), f + 2.36, 2.18, 0.045, 0.2, 0xd0632a);
        }
    }
}

/// A case on two hangers with the same board on both faces. The numbers are
/// its distance from the edge, width, height above the rail and depth.
pub fn hang(b: &Batch, d: f64, x: Lateral, roof: f64, [u, w, h, k]: [f64; 4], key: SignKey, dark: u32) {
    for o in [-0.32, 0.32] {
        b.box_(Mat::RUBBER, d, x(u + o * w), (roof + h) / 2., 0.032, roof - h, 0.032, 0x24262a);
    }
    b.box_(Mat::RUBBER, d, x(u), h, w + 0.08, k + 0.07, 0.15, dark);
    for v in [-1., 1.] {
        b.face(key, d + v * 0.082, x(u), h, w, k, if v > 0. { PI } else { 0. }, WHITE, 0.);
    }
}

/// Dark cover over the track box. It leaves out the shafts that rise above
/// the banks of stairs, or the lit hall over them would be shut off.
pub fn lid(b: &Batch, [a, z]: [f64; 2], [left, right]: [f64; 2], h: f64, banks: &[f64], shafts: &[[f64; 2]], color: u32) {
    let sheet = |from: f64, to: f64, l: f64, r: f64| b.sweep(Mat::CEMENT, from, to, &[P(l, h), P(r, h)], color, 2., 3.2);
    let mut from = a;
    let mut banks = banks.to_vec();
    banks.sort_by(f64::total_cmp);
    for d in banks {
        if d - SHAFT > from {
            sheet(from, d - SHAFT, left, right);
        }
        let mut edge = left;
        for &[lo, hi] in shafts.iter().chain([&[right, right]]) {
            if lo > edge + 0.01 {
                sheet(d - SHAFT, d + SHAFT, edge, lo);
            }
            edge = hi;
        }
        from = d + SHAFT;
    }
    if z > from {
        sheet(from, z, left, right);
    }
}

/// The hood leans over the platform from the head of the screen doors. A
/// ribbed grille runs along it. Its back closes the gap to the track box. It
/// carries on from the lintel, or with `whole` hides it and runs in one piece
/// from the orange strip to the ceiling.
#[allow(clippy::too_many_arguments)]
pub fn hood(b: &Batch, a: f64, z: f64, x: Lateral, f: f64, roof: f64, y: f64, deck: bool, white: Color, whole: bool) {
    let sill = f + 3.21;
    let lip = if deck { 0.34 } else { 0.62 };
    let top = if deck { f + 3.72 } else { roof };
    b.sweep(Mat::BASE, a, z, &[P3(x(0.05), sill, 0.4), P3(x(0.05), if deck { top } else { y + 0.16 }, 0.3)], 0x9b9d9e, 1., 3.2);
    let front = if whole {
        [
            P3(x(0.325), f + 2.342, 0.74),
            P3(x(0.335), f + 2.75, 0.84),
            P3(x(0.38), f + 3.1, 0.94),
            P3(x(if deck { 0.4 } else { 0.47 }), top - 0.1, 1.),
            P3(x(if deck { 0.42 } else { lip }), top, 1.06),
        ]
    } else {
        [
            P3(x(0.312), f + 2.905, 0.78),
            P3(x(0.318), sill, 0.84),
            P3(x(0.335), sill + 0.12, 0.9),
            P3(x(0.42), top - 0.1, 1.),
            P3(x(if deck { 0.43 } else { lip }), top, 1.06),
        ]
    };
    b.sweep(Mat::PAINT, a, z, &front, white, 1., 3.2);
    if deck {
        b.sweep(Mat::PAINT, a, z, &[P(x(0.43), top), P(x(0.05), top)], white, 1., 3.2);
    }
    if whole {
        b.sweep(Mat::BASE, a, z, &[P(x(0.382), f + 3.1), P(x(0.385), f + 3.108)], 0x6f7374, 1., 3.2);
        return;
    }
    if deck {
        return;
    }
    for i in js::range(0., 3.) {
        let h = sill + 0.05 + i * 0.028;
        let u = 0.331 + i * 0.008;
        b.sweep(Mat::BASE, a, z, &[P(x(u), h), P(x(u), h + 0.011)], 0x7f8384, 1., 3.2);
    }
}

/// A red lozenge lights over every door of Incheon Line 2, and one door of
/// each car has a small display above it, the others the names (#7992). Sizes
/// are estimates.
fn door_lamps(b: &Batch, st: &Platform, x: Lateral, s: f64, f: f64, led: SignKey, names: SignKey) {
    for car in car_centres(&b.course, st) {
        for (i, off) in b.course.line.train.doors.iter().enumerate() {
            let d = car - off;
            b.box_(Mat::RED, d, x(0.337), f + 2.44, 0.03, 0.045, 0.17, 0xd8323a);
            if i != 0 {
                b.face(names, d, x(0.358), f + 2.69, 2.22, 0.37, -s * HALF, WHITE, 0.);
                continue;
            }
            b.box_(Mat::PAINT, d, x(0.35), f + 2.7, 0.03, 0.2, 0.58, 0xb5c43a);
            b.box_(Mat::RUBBER, d, x(0.357), f + 2.7, 0.026, 0.17, 0.55, 0x17181a);
            b.face(led, d, x(0.372), f + 2.7, 0.52, 0.15, -s * HALF, WHITE, 0.);
        }
    }
}

fn ceiling(b: &Batch, plan: &Plan, x: Lateral, width: f64, roof: f64, pale: Color, line: &Along, end: f64) {
    let at = |t: f64| line.at(t);
    let from = 0.62 + plan.cove;
    let inner = AISLE + 0.02;
    let wash = if plan.wash { 0.22 } else { 0. };
    // Diffuse light returned by the floor, fuller between the fixtures.
    let lit = |(lo, hi): (f64, f64), u: f64, v: f64| {
        b.sweep(Mat::LIGHT, lo, hi, &[P3(x(u), roof, 0.8), P3(x((u + v) / 2.), roof, 1.), P3(x(v), roof, 0.82)], pale, 1., 2.1);
    };
    let whole = line.run(-end, end);
    lit(whole, from, inner);
    let f = roof - 3.55;
    if plan.cove != 0. {
        let (lo, hi) = line.run(-end + 0.3, end - 0.3);
        b.sweep(Mat::REFLECTION, lo, hi, &[P(x(1.06), f + 0.021), P(x(1.4), f + 0.021)], tint(0xffffff, 3.), 0.34, 3.2);
    }
    let mouth = FOOT - 1.9;
    for k in [-1., 1.] {
        lit(line.run(k * mouth, k * ROOM), inner, width - wash);
    }
    for u in js::upto(1.2, inner, 1.2) {
        b.sweep(Mat::PAINT, whole.0, whole.1, &[P(x(u), roof - 0.006), P(x(u + 0.012), roof - 0.006)], 0x77797a, 1., 3.2);
    }
    for (t, _) in span(-end + 0.3, end - 0.3, 1.2) {
        b.box_(Mat::PAINT, at(t), x((from + inner) / 2.), roof - 0.005, inner - from, 0.008, 0.012, 0x77797a);
    }
    if plan.cove != 0. {
        b.sweep(Mat::STRIP, whole.0, whole.1, &[P(x(0.62), roof + 0.05), P(x(from), roof + 0.05)], 0xffffff, 1., 3.2);
        b.sweep(Mat::PAINT, whole.0, whole.1, &[P(x(from), roof), P(x(from), roof + 0.05)], 0xdadbd9, 1., 3.2);
    }
    if plan.wash {
        for k in [-1., 1.] {
            let (lo, hi) = line.run(k * mouth, k * ROOM);
            b.sweep(Mat::STRIP, lo, hi, &[P(x(width - wash), roof + 0.03), P(x(width), roof + 0.03)], 0xffffff, 1., 3.2);
            let (lo, hi) = line.run(k * ROOM, k * end);
            b.sweep(Mat::STRIP, lo, hi, &[P(x(AISLE - 0.2), roof - 0.012), P(x(AISLE), roof - 0.012)], 0xffffff, 1., 3.2);
        }
    }
    for &(kind, u, pitch) in plan.lamps {
        for (t, _) in span(-end + 0.8, end - 0.8, pitch) {
            let o = js::abs(t);
            if u > inner && (o < mouth + 0.7 || o > ROOM - 0.7) {
                continue;
            }
            let (w, l) = match kind {
                Disc => (0.3, 0.34),
                Cross => (1.2, 0.3),
                Long => (0.3, 1.5),
            };
            glint(b, at(t), x(u), f, w, l);
            if kind == Disc {
                b.pole(Mat::LAMP, at(t), x(u), roof - 0.008, 0.11, 0.02, 0xf4f6ff);
            } else {
                tubes(b, at(t), x(u), roof, 1.2, kind == Cross);
            }
        }
    }
    // Air grilles between the fixtures.
    for (t, _) in span(-end + 3., end - 3., 8.4) {
        b.box_(Mat::STEEL, at(t + 2.1), x(2.2), roof - 0.012, 0.62, 0.02, 0.62, 0xb5b7b6);
        for i in js::range(0., 4.) {
            b.box_(Mat::RUBBER, at(t + 2.1), x(1.98 + i * 0.147), roof - 0.024, 0.05, 0.008, 0.54, 0x3b3d3e);
        }
    }
}

/// Two tubes in a steel tray, across the platform or along it.
pub fn tubes(b: &Batch, d: f64, x: f64, roof: f64, long: f64, cross: bool) {
    let (w, l) = if cross { (long, 0.3) } else { (0.3, long) };
    b.box_(Mat::STEEL, d, x, roof - 0.012, w + 0.05, 0.024, l + 0.05, 0xb8babb);
    for v in [-0.07, 0.07] {
        let (u, o, w, l) = if cross { (v, 0., w, 0.075) } else { (0., v, 0.075, l) };
        b.box_(Mat::LAMP, d + u, x + o, roof - 0.03, w, 0.014, l, 0xeaf2ff);
    }
}

// Unyeon: corrugated deck on steel beams, cable trays and bare tubes.
fn deck(b: &Batch, a: f64, z: f64, x: Lateral, width: f64, y: f64, f: f64) {
    let under = y - 0.5;
    b.sweep(Mat::BASE, a, z, &[P3(x(-0.2), y, 0.7), P3(x(width), y, 0.7)], 0x9b9fa2, 1., 3.2);
    for u in js::upto(0.2, width, 0.72) {
        let rib =
            [P3(x(u), y - 0.002, 0.55), P3(x(u + 0.1), y - 0.08, 0.8), P3(x(u + 0.34), y - 0.08, 0.8), P3(x(u + 0.44), y - 0.002, 0.55)];
        b.sweep(Mat::BASE, a, z, &rib, 0xa6aaad, 1., 3.2);
    }
    for d in js::upto(a + 1.4, z, 4.2) {
        b.box_(Mat::STEEL, d, x(width / 2.), y - 0.25, width, 0.38, 0.2, 0x73777b);
    }
    for u in [1.15, 3.1] {
        let h = f + 3.5;
        b.sweep(
            Mat::STEEL,
            a,
            z,
            &[P(x(u - 0.12), h), P(x(u - 0.08), h + 0.08), P(x(u + 0.08), h + 0.08), P(x(u + 0.12), h)],
            0xbabcbc,
            1.,
            3.2,
        );
        b.sweep(Mat::STRIP, a, z, &[P(x(u - 0.04), h - 0.012), P(x(u + 0.04), h - 0.012)], 0xffffff, 1., 3.2);
        for d in js::upto(a + 2., z, 5.6) {
            b.pole(Mat::STEEL, d, x(u), (h + under) / 2., 0.016, under - h + 0.4, 0x9d9fa0);
        }
    }
    for (u, r) in [(1.95, 0.07), (2.2, 0.05), (2.46, 0.09)] {
        let pipe = [P(x(u) - r, under), P(x(u) - r * 0.6, under - r * 0.8), P(x(u) + r * 0.6, under - r * 0.8), P(x(u) + r, under)];
        b.sweep(Mat::STEEL, a, z, &pipe, 0xb4b7b8, 1., 3.2);
    }
    let tray = [P(x(3.5), under + 0.1), P(x(3.5), under), P(x(4.05), under), P(x(4.05), under + 0.1)];
    b.sweep(Mat::STEEL, a, z, &tray, 0x8c9092, 1., 3.2);
}

/// What the common ticket hall needs to know of a bank of stairs that climbs
/// along the track from `d`, its middle: the flight, where the opening over it
/// starts and the one over the escalators that face it. `x` lies in the middle
/// of the opening, and `width` is all of it.
pub fn bank_flight(d: f64, x: f64, width: f64) -> (Flight, f64, [f64; 2]) {
    let top = d - FOOT + STEPS * RUN;
    let flight = Flight { d: d - FOOT + RUN / 2., x, width: width - 0.22, low: js::ceil(3.55 / RISE), count: STEPS };
    (flight, d - SHAFT, [top + 1.9, d + SHAFT])
}
/// Height at which the ticket hall takes over the lining of the stairs.
pub fn hall_sill(f: f64) -> f64 {
    f + STEPS * RISE - 0.52
}

/// Stairs from one side and a pair of escalators from the other lead to the
/// same landing above. White panels close the space under both flights. The
/// opening above them ends at `cut` where the ticket hall takes over
/// (concourse.rs), or else at `upper`.
#[allow(clippy::too_many_arguments)]
pub fn access(
    b: &Batch,
    x: Lateral,
    width: f64,
    f: f64,
    roof: f64,
    upper: f64,
    line: &Along,
    white: Color,
    dir: f64,
    open: bool,
    unlit: bool,
    cut: f64,
) {
    let at = |t: f64| line.at(t);
    let lo = AISLE + 0.12;
    let hi = width - 0.12;
    let w = hi - lo;
    let mid = x((lo + hi) / 2.);
    let hall = f + STEPS * RISE;
    let top = -FOOT + STEPS * RUN;
    for j in js::range(0., STEPS) {
        let h = (j + 1.) * RISE;
        let t = -FOOT + (j + 0.5) * RUN;
        b.box_(Mat::GRANITE, at(t), mid, f + h - 0.1, w - 0.12, 0.2, RUN + 0.003, stone(0xb9b7b1, 4.2));
        b.box_(Mat::STEEL, at(t - RUN / 2. + 0.02), mid, f + h + 0.001, w - 0.12, 0.008, 0.04, 0x77787a);
    }
    // Escalators, stationary: two dark step bands between glass balusters.
    let start = FOOT - 0.4;
    let finish = top + 1.9;
    let len = js::hypot(&[start - finish, hall - f]);
    let tilt = js::atan2(hall - f, start - finish);
    let mt = (start + finish) / 2.;
    let mh = (f + hall) / 2.;
    let sloped = |key: Mat, q: f64, h: f64, w: f64, k: f64, c: u32| b.box_r(key, at(mt), q, h, w, k, len, c, 0., -dir * tilt, 0.);
    for k in [-1., 1.] {
        sloped(Mat::RUBBER, mid + k * w * 0.25, mh + 0.02, w * 0.5 - 0.3, 0.1, 0x2b2d30);
    }
    for j in js::range(0., 25.) {
        let t = start + (finish - start) * (j + 0.5) / 25.;
        let h = f + (hall - f) * (j + 0.5) / 25.;
        for k in [-1., 1.] {
            b.box_(Mat::STEEL, at(t), mid + k * w * 0.25, h + 0.085, w * 0.5 - 0.34, 0.012, 0.05, 0x6c6f72);
        }
    }
    for u in [-1., 0., 1.] {
        let q = mid + u * (w / 2. - 0.09);
        sloped(Mat::STEEL, q, mh + 0.14, 0.16, 0.24, 0xaeb0b0);
        sloped(Mat::GLASS, q, mh + 0.62, 0.03, 0.72, 0x4f8f7b);
        sloped(Mat::RUBBER, q, mh + 1.02, 0.09, 0.07, 0x1d2022);
        b.box_(Mat::STEEL, at(start + 0.45), q, f + 0.5, 0.14, 1., 0.9, 0xb4b6b5);
        b.box_(Mat::RUBBER, at(start + 0.55), q, f + 1.02, 0.09, 0.07, 1.1, 0x1d2022);
        b.box_(Mat::PAINT, at(start + 1.35), q, f + 0.55, 0.1, 1.1, 0.14, 0xf0efe9);
        b.box_(Mat::PAINT, at(start + 1.35), q, f + 0.86, 0.104, 0.36, 0.144, 0xe6c63a);
    }
    b.box_(Mat::STEEL, at(start + 0.6), mid, f + 0.012, w, 0.024, 1., 0x8a8c8c);

    // Stringers, handrails and the panelled block below.
    let p = |t: f64, u: f64, h: f64| b.coord(at(t), x(u), h);
    for u in [lo - 0.02, hi + 0.02] {
        let o = if u < (lo + hi) / 2. { -0.016 } else { 0.016 };
        let sill = hall - 0.34;
        let joint = |t: f64, v: f64, low: f64, high: f64| {
            b.quad(Mat::BASE, p(t, u + o, low), p(v, u + o, low), p(v, u + o, high), p(t, u + o, high), JOINT, 1.);
        };
        // White wall panels fill the flank. The steel stringer is a narrow band.
        for (low, high) in [(-FOOT, top), (start, finish)] {
            let slope = |t: f64| f + (hall - f) * (t - low) / (high - low);
            b.quad(Mat::PAINT, p(low, u, f), p(high, u, f), p(high, u, hall), p(low, u, f + 0.01), white, 1.);
            b.quad(
                Mat::STEEL,
                p(low, u + o * 1.3, f),
                p(high, u + o * 1.3, sill),
                p(high, u + o * 1.3, hall + 0.12),
                p(low, u + o * 1.3, f + 0.12),
                0xb4b6b5,
                1.,
            );
            for h in js::upto(0.86, sill - f, 0.9) {
                let t = low + (high - low) * (h + 0.34) / (hall - f);
                joint(t, high, f + h, f + h + 0.016);
            }
            for q in js::upto(1.8, js::abs(high - low), 1.8) {
                let t = high - js::sign(high - low) * q;
                let k = slope(t) - 0.34 - f;
                if k > 0.2 {
                    joint(t - 0.007, t + 0.007, f, f + k);
                }
            }
        }
        b.box_(Mat::GRANITE, at((top + finish) / 2.), x(u + o * 1.4), f + 0.065, 0.01, 0.13, finish - top + 3., 0x343536);
        for h in js::upto(0.86, hall - f, 0.9) {
            joint(top, finish, f + h, f + h + 0.016);
        }
        b.quad(Mat::PAINT, p(top, u, f), p(finish, u, f), p(finish, u, hall), p(top, u, hall), white, 1.);
        for h in [0.62, 0.92] {
            b.rod(Mat::STEEL, p(-FOOT, u, f + h), p(top, u, hall + h), 0.022, 0xd3d5d4, 0.);
        }
    }
    for j in js::range_to(0., 8.) {
        let t = -FOOT + (top + FOOT) * j / 8.;
        let h = f + (hall - f) * j / 8.;
        for u in [Some(lo - 0.02), open.then_some(hi + 0.02)].into_iter().flatten() {
            b.box_(Mat::STEEL, at(t), x(u), h + 0.46, 0.035, 0.92, 0.035, 0xd3d5d4);
        }
    }
    let (d, e) = line.run(top, finish);
    b.sweep(Mat::GRANITE, d, e, &[P(x(lo), hall), P(x(hi), hall)], stone(0xb9b7b1, 4.2), 2., 3.2);
    if unlit {
        return;
    }
    // The opening through the ceiling and the lit hall above it.
    let lit = tint(0xdddcd8, 0.8);
    let (d, e) = line.run(-SHAFT, SHAFT);
    // Its walls are lit from above, out of reach of the platform lights.
    b.sweep(Mat::LIGHT, d, e, &[P3(x(AISLE), roof, 0.62), P3(x(AISLE), cut, 0.8)], lit, 2., 3.2);
    b.sweep(Mat::LIGHT, d, e, &[P3(x(width), roof, 0.66), P3(x(width), cut, 0.84)], lit, 2., 3.2);
    if cut == upper {
        b.sweep(Mat::LIGHT, d, e, &[P(x(AISLE), upper), P(x(width), upper)], tint(0xd4d3d0, 0.86), 1., 3.2);
        b.sweep(Mat::STRIP, d, e, &[P(x(AISLE + 0.9), upper - 0.02), P(x(AISLE + 1.05), upper - 0.02)], 0xffffff, 1., 3.2);
    }
    for h in js::upto(roof + 0.75, cut, 0.9) {
        for u in [AISLE + 0.01, width - 0.01] {
            b.sweep(Mat::BASE, d, e, &[P(x(u), h), P(x(u), h + 0.016)], JOINT, 1., 3.2);
        }
    }
    for k in [-1., 1.] {
        let mid = x((AISLE + width) / 2.);
        b.box_(Mat::PAINT, at(k * SHAFT), mid, (roof + cut) / 2., width - AISLE, cut - roof, 0.05, white);
        b.box_(Mat::STEEL, at(k * (SHAFT + 0.03)), mid, roof + 0.02, width - AISLE, 0.05, 0.03, 0x8e9092);
    }
}

fn pavement(b: &Batch, plan: &Plan, x: Lateral, width: f64, f: f64, line: &Along, end: f64) {
    let at = |t: f64| line.at(t);
    let dark = 0x48474a;
    let wide = |t: f64| if js::abs(t) > FOOT + 0.3 && js::abs(t) < ROOM { width } else { AISLE };
    let tile = |t: f64, u: f64, w: f64, l: f64| b.box_(GLOSS_PAVING, at(t), x(u), f + 0.004, w, 0.007, l, dark);
    let bars = |from: f64, pitch: f64, l: f64| {
        for (t, _) in span(from, end - 1., pitch) {
            let w = wide(t);
            tile(t, (w + 0.95) / 2., w - 0.95, l);
        }
    };
    match plan.floor {
        None => {}
        Some(Floor::Bars) => bars(-end + 1., 4.8, 0.16),
        Some(Floor::Dashes) => {
            for (t, _) in span(-end + 1., end - 1., 1.6) {
                let i = js::round(t / 1.6);
                if i % 2. == 0. {
                    tile(t, 1.35 + js::abs(i * 7.) % 5. * 0.4, 0.16, 0.95);
                } else if i % 3. == 0. {
                    tile(t, 2.2, 0.95, 0.16);
                }
            }
        }
        Some(Floor::Check) => {
            for (t, _) in span(-end + 1., end - 1., 1.2) {
                let i = js::round(t / 1.2);
                for j in js::range(0., 3.) {
                    if (i + j) % 2. == 0. {
                        tile(t + if j % 2. != 0. { 0.2 } else { 0. }, 1.25 + j * 0.82, 0.6, 0.6);
                    }
                }
            }
        }
        Some(Floor::Wave) => {
            // A dark band winds along the aisle and meets straight ones (I219).
            bars(-end + 3., 9.6, 0.3);
            let (lo, hi) = line.run(-end + 1., end - 1.);
            let mid = at(0.);
            let shift = |d: f64| x(0.62 * js::sin((d - mid) * PI / 9.6)) - x(0.);
            let band = [P(x(1.68), f + 0.006), P(x(2.06), f + 0.006)];
            b.sweep_with(GLOSS_PAVING, lo, hi, &band, dark, 1., 1.2, Sweep { shift: Some(&shift), ..Default::default() });
        }
        Some(Floor::Edge) => {
            for k in [-1., 1.] {
                tile(k * (ROOM + end) / 2., AISLE - 0.3, 0.3, end - ROOM);
            }
        }
    }
    // Tactile lines ahead of the first treads.
    for k in [-1., 1.] {
        let t = k * (FOOT + 1.15 + if k * (at(1.) - at(0.)) > 0. { 0.7 } else { 0. });
        b.box_(Mat::BUMPS, at(t), x((AISLE + width) / 2.), f + 0.013, width - AISLE - 0.2, 0.025, 0.3, WHITE);
    }
}
