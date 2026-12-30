//! src/scene/stations/incheon2-underground.ts
//!
//! The underground stations of Incheon Line 2 were fitted out as one set:
//! large pale enamel panels with dark joints, a black skirting, a white
//! hood above the orange screen doors and stairs in the middle of the
//! platform with narrow aisles towards both ends. No posts stand on the
//! platforms except at Gajeong and Incheon City Hall. The plan below keeps
//! what the platform photographs linked from docs/seoul-station-survey.md
//! show to differ. Dimensions are estimated from doors, people and trains.
use super::fit_out::{cowl, phone_flag};
use super::hall_garden::planting;
use super::incheon2::{band, incheon2, seat, stone};
use super::incheon2_guide::{incheon2_exit, incheon2_guide, incheon2_mark};
use super::moving_stairs::{Climb, Side};
use super::tower_cooler::tower_cooler;
use crate::course::{Course, Platform};
use crate::geom::Color;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{Flight, station_hall};
use crate::scene::geometry::*;
use crate::scene::nine_signs::SignKey;
use crate::scene::open_station::Apron;
use crate::scene::platform_access::PlatformExit;
use crate::scene::platform_details::platform_details;
use crate::scene::platform_finish::{GLOSS_PAVING, OWN_GLOW};
use crate::scene::signs::Signs;
use crate::scene::spare_cars::car_centres;
use crate::scene::station_survey::station_survey;

#[derive(Clone, Copy, PartialEq)]
enum Lamp {
    Cross,
    Long,
    Disc,
}
use self::Lamp::{Cross, Disc, Long};
#[derive(Clone, Copy, PartialEq)]
enum Floor {
    Bars,
    Dashes,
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
    /// The posts line the whole passage (#6248), not only the ends.
    row: bool,
    floor: Option<Floor>,
    /// Only the tactile line along the doors, no second one.
    single: bool,
    stone: bool,
    blue: bool,
    /// Shrubs grow in a bay below the landing of the stairs.
    garden: bool,
    /// Escalators between colourless glass, not green (#1974, #7272, #20479).
    clear: bool,
    /// Round stickers on the floor before the escalators.
    marks: bool,
    /// Round air outlets.
    cowls: bool,
    /// A pale flower box stands under a name plate (3591).
    planter: bool,
    /// The lowest row of the wall is a darker grey (#23131, #23128).
    foot: bool,
    /// A white air purifier stands beside a name plate (#41260, #41264, #34554):
    /// where it is, and the bench below the plate.
    purifier: Option<[f64; 2]>,
    /// Unyeon lies in a cutting under an open steel deck.
    deck: bool,
}
const PLAN: Plan = Plan {
    cove: 0.,
    wash: false,
    lamps: &[],
    posts: None,
    row: false,
    floor: None,
    single: false,
    stone: false,
    blue: false,
    garden: false,
    clear: false,
    marks: false,
    cowls: false,
    planter: false,
    foot: false,
    purifier: None,
    deck: false,
};
const RED: u32 = 0xb51f2c;
const SHELL: u32 = 0xdedbd4;
fn plan(code: &str) -> Option<Plan> {
    let lit = |lamps| Plan { lamps, ..PLAN };
    let bars = |lamps| Plan { lamps, floor: Some(Floor::Bars), ..PLAN };
    Some(match code {
        "I203" => Plan { clear: true, cove: 0.14, blue: true, single: true, ..bars(&[(Long, 3.9, 4.2), (Disc, 2.1, 4.2)]) },
        "I204" => Plan { cove: 0.14, ..bars(&[(Cross, 3.3, 4.2), (Disc, 1.9, 4.2)]) },
        "I205" => Plan { cove: 0.5, ..lit(&[(Cross, 2.9, 4.2)]) },
        "I206" => Plan { clear: true, marks: true, cove: 0.5, wash: true, ..lit(&[(Cross, 2.7, 4.2)]) },
        "I209" => Plan { marks: true, foot: true, cove: 0.42, floor: Some(Floor::Dashes), ..lit(&[(Cross, 2.9, 4.2), (Disc, 1.9, 4.2)]) },
        "I210" => Plan { floor: Some(Floor::Dashes), ..lit(&[(Cross, 2.9, 4.2), (Disc, 1.25, 4.2)]) },
        "I211" => Plan { posts: Some(SHELL), ..bars(&[(Cross, 2.7, 2.8), (Disc, 1.1, 2.8)]) },
        "I212" => Plan { purifier: Some([16.85, 19.55]), ..lit(&[(Cross, 2.9, 2.1), (Disc, 1.1, 4.2)]) },
        "I213" => Plan { clear: true, marks: true, garden: true, ..lit(&[(Cross, 2.9, 4.2), (Disc, 1.2, 2.8)]) },
        "I214" => Plan { garden: true, ..lit(&[(Long, 3.2, 4.2), (Disc, 1.2, 4.2), (Disc, 2.4, 4.2)]) },
        "I215" => Plan { cove: 0.2, floor: Some(Floor::Dashes), planter: true, ..lit(&[(Disc, 2.3, 2.8)]) },
        "I216" => Plan { wash: true, ..lit(&[(Cross, 2.8, 4.2), (Disc, 1.2, 4.2)]) },
        "I217" => lit(&[(Cross, 2.8, 4.2), (Disc, 1.2, 2.8)]),
        "I218" => Plan { cove: 0.2, floor: Some(Floor::Edge), single: true, ..lit(&[(Cross, 2.9, 4.2)]) },
        "I219" | "I220" => Plan { foot: code == "I220", cowls: true, floor: Some(Floor::Wave), ..lit(&[(Long, 1.1, 1.75), (Long, 3.1, 4.2), (Disc, 2.3, 4.2)]) },
        // Between the third and the fourth red pillar.
        "I221" => Plan { posts: Some(RED), row: true, purifier: Some([16.5, 18.05]), ..lit(&[(Disc, 1.2, 2.8), (Disc, 2.4, 4.2), (Cross, 3.2, 8.4)]) },
        "I222" => lit(&[(Cross, 2.9, 4.2), (Disc, 1.2, 4.2)]),
        "I223" => Plan { stone: true, ..lit(&[(Cross, 2.8, 2.8), (Disc, 1.2, 4.2)]) },
        "I224" => bars(&[(Cross, 1.3, 4.2), (Long, 2.9, 4.2), (Disc, 2.1, 4.2)]),
        "I225" => Plan { single: true, ..bars(&[(Cross, 1.3, 4.2), (Long, 3., 4.2), (Disc, 2.1, 4.2)]) },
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
/// Joints between the panels of a wall: the lowest over the floor, the height
/// of a row and the width of a panel.
#[derive(Clone, Copy)]
pub struct Joints {
    pub first: f64,
    pub row: f64,
    pub pitch: f64,
    /// Lowest joint in the shaft over the stairs, above the ceiling.
    pub shaft: f64,
}
/// Five rows reach the ceiling beside a door of two metres (#23131), and a name
/// plate fills one panel (#600, #41260, #34554). Sizes follow the ceiling here.
const PANELS: Joints = Joints { first: 0.72, row: 0.66, pitch: 1.2, shaft: 0.47 };
/// Middle of a name plate, in the third row.
const PLATE: f64 = PANELS.first + PANELS.row * 1.5;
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
/// 계단의 마지막 단과 마주 보는 에스컬레이터 사이의 계단참.
pub const LANDING: f64 = 1.9;
/// 대합실로 이어지지 않는 쪽에서 계단참을 덮는 천장의 높이. 계단참은 승강장에서 5.18 m 위다. 천장이 `y + 2.1`이면 그 밑의
/// 등까지 1.8 m쯤이라 머리가 닿는다. 2.2 m는 추정이다.
pub fn above_landing(f: f64, y: f64) -> f64 {
    if WEB_LOOK { y + 2.1 } else { js::max(y + 2.1, f + STEPS * RISE + 2.2) }
}
/// `access`가 지은 계단인지. 계단참을 지나면 마주 보는 에스컬레이터가 같은 승강장으로 도로 내려가므로, 위에
/// 대합실이 없는 쪽에서는 계단참이 길의 끝이다. 역 이름 대신 단의 수와 높이, 길이로 알아본다.
pub fn turns_back(c: &Course, r: &PlatformExit) -> bool {
    matches!(&*c.line.code, "Ka" | "Kb" | "Ki")
        && r.steps == STEPS
        && js::abs(r.end_y - r.y - STEPS * RISE) < 0.05
        && js::abs(js::abs(r.end_d - r.d) - STEPS * RUN) < 0.3
}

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
    let upper = above_landing(f, y);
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
        // The panels are 165 to 190 of 255 in #7272, #1977 and #6487. At 2.6 they
        // came out at 245 and lost their joints.
        let panel = tint(tile.unwrap_or(0xdad8d3), 1.6);
        let pale = tint(detail.ceiling.or(survey.ceiling).unwrap_or(0xd0cecb), 0.86 * OWN_GLOW);
        let white = tint(0xe9e8e4, 3.1);

        // A lined wall from chainage offset t to v. Rows are .9 m high.
        let lined = |t: f64, v: f64, u: f64, top: f64| {
            let face = x(u) + s * 0.012;
            let (lo, hi) = line.run(t, v);
            let (key, color) = if plan.stone { (Mat::GRANITE, stone(tile.unwrap_or(0xaaa8ae), 16.)) } else { (Mat::PAINT, panel) };
            let lining = [P3(x(u), f, 0.62), P3(x(u), f + 0.9, 0.86), P3(x(u), f + 2.2, 1.02), P3(x(u), top, 0.84)];
            b.sweep(key, lo, hi, &lining, color, 1.6, 2.4);
            b.sweep(Mat::GRANITE, lo, hi, &[P(x(u) + s * 0.02, f), P(x(u) + s * 0.02, f + 0.13)], 0x343536, 1., 3.2);
            if plan.foot && !plan.stone {
                let q = x(u) + s * 0.008;
                b.sweep(Mat::PAINT, lo, hi, &[P3(q, f + 0.13, 0.44), P3(q, f + PANELS.first, 0.58)], panel, 1.6, 2.4);
            }
            for h in js::upto(PANELS.first, top - f - 0.15, PANELS.row) {
                b.sweep(Mat::BASE, lo, hi, &[P(face, f + h), P(face, f + h + 0.016)], JOINT, 1., 3.2);
            }
            for (q, _) in span(t + 0.2, v - 0.2, PANELS.pitch) {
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
            for h in js::upto(PANELS.first, roof - f - 0.15, PANELS.row) {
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

        // The cover of the doors is 140 to 205 in #1977, #7272, #29891 and #30699,
        // and came out at 249, at Unyeon in the open at 217.
        hood(b, a, z, &x, f, roof, y, plan.deck, dimmed(white, if plan.deck { 0.8 } else { FACE }), true);
        door_lamps(b, st, &x, s, f, labels.led, if near { labels.header } else { labels.far_header });
        if plan.deck {
            deck(b, [a, z], st.d, &x, width, y, f);
        } else {
            ceiling(b, plan, &x, width, roof, pale, &line, end);
        }
        // The stairs climb along the track in both directions, as the ticket hall
        // does. No photograph tells which end of the platform has them.
        let cut = if below { hall_sill(f) } else { upper };
        let kind = Access { garden: plan.garden, tone: if plan.clear { 0x9aa5a4 } else { 0x4f8f7b }, joints: PANELS, ..Access::new(cut) };
        access(b, &x, width, f, roof, upper, &Along::new(st.d, 1.), white, &kind);
        pavement(b, plan, &x, width, f, &line, end);

        if let Some(posts) = plan.posts {
            let red = posts == RED;
            let row: &[f64] = if plan.row { &[-4., -3., -2., -1., 0., 1., 2., 3., 4.] } else { &[] };
            let ends: &[f64] = if plan.row { &[] } else { &[-19.6, -14.5, 14.5, 19.6] };
            for t in row.iter().map(|i| i * 4.84).chain(ends.iter().copied()) {
                let u = AISLE - 0.75;
                let d = at(t);
                let h = roof - f;
                b.pole(Mat::PAINT, d, x(u), f + h / 2., 0.55, h, tint(posts, if red { 1.6 } else { 1.7 }));
                b.pole(Mat::STEEL, d, x(u), f + 0.07, 0.565, 0.14, 0x9d9e9c);
                // Upright joints of the curved sheets, as in the hall (#27396).
                for [w, l] in [[1.146, 0.01], [0.01, 1.146]] {
                    b.box_(Mat::BASE, d, x(u), f + h / 2., w, h - 0.02, l, if red { 0x71151d } else { JOINT });
                }
                for q in js::upto(PANELS.first, h - 0.15, PANELS.row) {
                    band(b, Mat::BASE, d, x(u), f + q - 0.008, f + q + 0.008, 0.575, if red { 0x71151d } else { JOINT });
                }
            }
        }

        // Boards, benches, map cases and fire points against the walls.
        for t in [-15., 18.6] {
            let u = depth(t);
            let h = f + PLATE;
            b.box_(Mat::PAINT, at(t), x(u) + s * 0.035, h, 0.07, 0.69, 1.2, 0xe0692a);
            b.face(labels.name_for(!near), at(t), x(u) + s * (0.074 + b.print_gap(at(t))), h, 1.17, 0.66, yaw, WHITE, 0.);
            for k in [-1., 1.] {
                for h in [-1., 1.] {
                    b.box_(Mat::STEEL, at(t + k * 0.42), x(u) + s * 0.08, f + PLATE + h * 0.33, 0.03, 0.06, 0.04, 0xc7c8c6);
                }
            }
        }
        if plan.planter {
            let (t, v) = (-15.2, width - 0.27);
            b.box_(Mat::PAINT, at(t), x(v), f + 0.35, 0.52, 0.7, 2.2, 0xd9dad8);
            b.box_(Mat::PAINT, at(t), x(v), f + 0.71, 0.58, 0.05, 2.26, 0xe6e7e5);
            b.box_(Mat::BASE, at(t), x(v), f + 0.738, 0.44, 0.01, 2.12, 0xb9b6aa);
            planting(b, 3591., 9, 0.6, 0., |q, u| b.coord(at(t - 0.9 + 1.8 * q), x(v + 0.14 * (u * 2. - 1.)), f + 0.72));
            for i in 0..14u32 {
                let (u, h) = (v + (f64::from(i * 5 % 7) / 7. - 0.45) * 0.36, f + 0.86 + f64::from(i * 3 % 5) * 0.045);
                b.box_(Mat::PAINT, at(t - 0.92 + f64::from(i) * 0.14), x(u), h, 0.075, 0.07, 0.075, [0xe9a821, 0xb3252c, 0xe58a1f][i as usize % 3]);
            }
        }
        for t in if plan.posts.is_none() { [-19.2, 20.9] } else { [-17.6, 21.7] } {
            b.box_(Mat::RUBBER, at(t), x(AISLE) + s * 0.05, f + 1.62, 0.1, 1.32, 2.7, CHARCOAL);
            b.face(labels.map, at(t), x(AISLE) + s * (0.103 + b.print_gap(at(t))), f + 1.52, 2.6, 0.65, yaw, WHITE, 0.);
            b.box_(Mat::STRIP, at(t), x(AISLE) + s * 0.1, f + 2.18, 0.012, 0.12, 2.6, 0xd9e6e8);
        }
        // The purifier stands where a bench does elsewhere, and the bench begins
        // below the plate.
        if let Some([t, _]) = plan.purifier {
            tower_cooler(b, at(t), x(AISLE - 0.22), s, f, 0xe6e6e3);
        }
        for (t, u) in [(-21., AISLE), (14.6, width), (plan.purifier.map_or(17.2, |p| p[1]), AISLE)] {
            seat(b, at(t), x(u - 0.34), f);
        }
        let fire = at(-13.1);
        b.box_(Mat::STEEL, fire, x(width) + s * 0.03, f + 1.05, 0.06, 1.5, 1.15, 0xd8d8d5);
        // A bell over the hose, the red panel of the emergency telephone and
        // three small windows (#23128, #7260, #7532, #35484). Only the button
        // of the telephone and the lamp beside the bell shine.
        let on = x(width) + s * 0.064;
        b.box_(Mat::PAINT, fire - dir * 0.03, on, f + 1.4, 0.012, 0.74, 0.34, tint(0xb02020, 0.7));
        b.box_(Mat::STEEL, fire - dir * 0.03, on + s * 0.008, f + 1.44, 0.012, 0.52, 0.22, 0xa9adae);
        b.box_(Mat::RED, fire - dir * 0.03, on + s * 0.018, f + 1.33, 0.012, 0.03, 0.03, 0xd8323a);
        b.box_(Mat::PAINT, fire - dir * 0.43, on + s * 0.014, f + 1.42, 0.05, 0.13, 0.11, 0xb3202a);
        b.box_(Mat::RED, fire - dir * 0.31, on + s * 0.012, f + 1.44, 0.04, 0.045, 0.06, 0xd8323a);
        for h in [0.62, 1.05, 1.48] {
            b.box_(Mat::GLASS, fire + dir * 0.36, x(width) + s * 0.066, f + h, 0.012, 0.3, 0.3, 0x50565a);
        }
        phone_flag(b, fire - dir * 0.5, x(width), s, f + 2.42, false);
        let vend = at(15.75);
        b.box_(Mat::PAINT, vend, x(width - 0.42), f + 0.92, 0.72, 1.84, 0.8, 0xeef0ee);
        b.box_(Mat::LIGHT, vend, x(width - 0.79), f + 1.3, 0.02, 0.84, 0.62, 0xb9cbd6);

        // Black direction boards, yellow exit boards and paired screens.
        // The arrow points to the doors on either face.
        let guides = [-1., 1.].map(|v| incheon2_guide(b, st, near, v * s * b.course.layout_sign(st.d) < 0.));
        for t in [-8.6, 17.6] {
            hang_deep(b, at(t), &x, roof, [1.95, 2.9, f + 2.7, 0.378], guides, CHARCOAL, 0.15);
        }
        let way_out = if plan.posts.is_none() { 14.9 } else { 13. };
        let exits = [-1., 1.].map(|v| incheon2_exit(b, st, v * s * b.course.layout_sign(st.d) > 0., false));
        for k in [-1., 1.] {
            hang_deep(b, at(k * way_out), &x, roof, [1.92, 2.4, f + 2.7, 0.3125], exits, 0x24262a, 0.15);
        }
        if plan.marks {
            for k in [-1., 1.] {
                let u = (AISLE + width) / 2. + k * (width - AISLE) * 0.24;
                b.face(incheon2_mark(b, k > 0.), at(14.95), x(u), f + 0.012, 0.5, 0.5, if dir > 0. { PI } else { 0. }, WHITE, -HALF);
            }
        }
        for t in [-11.4, 10.6] {
            hang(b, at(t), &x, roof, [1.95, 2.1, f + 2.72, 0.6], labels.led, 0x15171a);
            b.box_(Mat::PAINT, at(t), x(1.95), f + 2.36, 2.18, 0.045, 0.2, 0xd0632a);
        }
    }
}

/// A case on two hangers with the same board on both faces. The numbers are
/// its distance from the edge, width, height above the rail and depth.
pub fn hang(b: &Batch, d: f64, x: Lateral, roof: f64, size: [f64; 4], key: SignKey, dark: u32) {
    hang_deep(b, d, x, roof, size, [key; 2], dark, 0.15);
}
/// The same with a board of its own for the face towards smaller distances and
/// the other one, and with the depth of the case.
#[allow(clippy::too_many_arguments)]
pub fn hang_deep(b: &Batch, d: f64, x: Lateral, roof: f64, [u, w, h, k]: [f64; 4], keys: [SignKey; 2], dark: u32, deep: f64) {
    for o in [-0.32, 0.32] {
        b.box_(Mat::RUBBER, d, x(u + o * w), (roof + h) / 2., 0.032, roof - h, 0.032, 0x24262a);
    }
    b.box_(Mat::RUBBER, d, x(u), h, w + 0.08, k + 0.07, deep, dark);
    for (v, key) in [-1., 1.].into_iter().zip(keys) {
        b.face(key, d + v * (deep / 2. + 0.007), x(u), h, w, k, if v > 0. { PI } else { 0. }, WHITE, 0.);
    }
}

/// Dark cover over the track box. It leaves out the shafts that rise above
/// the banks of stairs, or the lit hall over them would be shut off.
pub fn lid(b: &Batch, [a, z]: [f64; 2], [left, right]: [f64; 2], h: f64, banks: &[f64], shafts: &[[f64; 2]], color: u32) {
    let wells: Vec<_> = banks.iter().map(|d| [d - SHAFT, d + SHAFT]).collect();
    lid_around(b, [a, z], [left, right], h, &wells, shafts, color);
}
/// The same where each opening is given by its two ends.
pub fn lid_around(b: &Batch, [a, z]: [f64; 2], [left, right]: [f64; 2], h: f64, wells: &[[f64; 2]], shafts: &[[f64; 2]], color: u32) {
    let sheet = |from: f64, to: f64, l: f64, r: f64| b.sweep(Mat::CEMENT, from, to, &[P(l, h), P(r, h)], color, 2., 3.2);
    let mut from = a;
    let mut wells = wells.to_vec();
    wells.sort_by(|p, q| p[0].total_cmp(&q[0]));
    for [start, stop] in wells {
        if start > from {
            sheet(from, start, left, right);
        }
        let mut edge = left;
        for &[lo, hi] in shafts.iter().chain([&[right, right]]) {
            if lo > edge + 0.01 {
                sheet(start, stop, edge, lo);
            }
            edge = hi;
        }
        from = stop;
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
            if kind == Disc {
                b.pole(Mat::LAMP, at(t), x(u), roof - 0.008, 0.11, 0.02, 0xf4f6ff);
            } else {
                tubes(b, at(t), x(u), roof, 1.2, kind == Cross);
            }
        }
    }
    // Air grilles between the fixtures.
    for (t, _) in span(-end + 3., end - 3., if plan.cowls { 5.6 } else { 8.4 }) {
        if plan.cowls {
            cowl(b, at(t + 2.1), x(2.1), roof);
            continue;
        }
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
/// 계단 위에는 `access`의 벽과 뚜껑이 지붕 위로 솟으므로, 그 자리의 강판과 보와 선반은 비운다.
/// 막혀 있으면 계단 한가운데에서 머리가 걸린다. `middle`은 계단의 가운데다.
fn deck(b: &Batch, [a, z]: [f64; 2], middle: f64, x: Lateral, width: f64, y: f64, f: f64) {
    let under = y - 0.5;
    let (from, to) = (middle - SHAFT, middle + SHAFT);
    // 길이 방향의 토막마다 승강장 끝에서 덮는 폭.
    let parts = if WEB_LOOK { vec![(a, z, width)] } else { vec![(a, from, width), (from, to, AISLE), (to, z, width)] };
    for &(a, z, reach) in &parts {
        b.sweep(Mat::BASE, a, z, &[P3(x(-0.2), y, 0.7), P3(x(reach), y, 0.7)], 0x9b9fa2, 1., 3.2);
        for u in js::upto(0.2, width, 0.72).filter(|u| reach == width || u + 0.44 <= reach) {
            let rib =
                [P3(x(u), y - 0.002, 0.55), P3(x(u + 0.1), y - 0.08, 0.8), P3(x(u + 0.34), y - 0.08, 0.8), P3(x(u + 0.44), y - 0.002, 0.55)];
            b.sweep(Mat::BASE, a, z, &rib, 0xa6aaad, 1., 3.2);
        }
    }
    for d in js::upto(a + 1.4, z, 4.2) {
        let reach = if !WEB_LOOK && d > from - 0.1 && d < to + 0.1 { AISLE } else { width };
        b.box_(Mat::STEEL, d, x(reach / 2.), y - 0.25, reach, 0.38, 0.2, 0x73777b);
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
    for &(a, z, _) in parts.iter().filter(|part| part.2 == width) {
        b.sweep(Mat::STEEL, a, z, &tray, 0x8c9092, 1., 3.2);
    }
}

/// What the common ticket hall needs to know of a bank of stairs that climbs
/// along the track from `d`, its middle: the flight, where the opening over it
/// starts and the one over the escalators that face it. `x` lies in the middle
/// of the opening, and `width` is all of it.
pub fn bank_flight(d: f64, x: f64, width: f64) -> (Flight, f64, [f64; 2]) {
    let top = d - FOOT + STEPS * RUN;
    let flight = Flight { d: d - FOOT + RUN / 2., x, width: width - 0.22, low: js::ceil(3.55 / RISE), count: STEPS };
    (flight, d - SHAFT, [top + LANDING, d + SHAFT])
}
/// Height at which the ticket hall takes over the lining of the stairs.
pub fn hall_sill(f: f64) -> f64 {
    f + STEPS * RISE - 0.52
}

/// Facing of the block under the stairs where it goes with the wall.
#[derive(Clone, Copy)]
pub struct Flank {
    pub color: Color,
    /// Material of tiles laid in courses.
    pub tiles: Option<Mat>,
    /// Bright strips instead of dark joints.
    pub line: Option<u32>,
}
/// What sets one bank of stairs apart from the others.
#[derive(Clone, Copy)]
pub struct Access {
    /// A handrail on both sides.
    pub open: bool,
    pub unlit: bool,
    /// The opening above ends here, where the ticket hall takes over
    /// (concourse.rs), or else at `upper`.
    pub cut: f64,
    /// How much sooner the opening starts over the foot of the stairs, where
    /// the ceiling hangs too low for a head on the treads.
    pub early: f64,
    /// Free width beside the stairs.
    pub lane: f64,
    /// One escalator climbs beside the stairs, along the wall.
    pub mixed: bool,
    /// Shrubs grow in a bay below the landing.
    pub garden: bool,
    /// Shade of the glass balustrades.
    pub tone: u32,
    pub flank: Option<Flank>,
    pub joints: Joints,
}
impl Access {
    pub const fn new(cut: f64) -> Self {
        let joints = Joints { first: 0.86, row: 0.9, pitch: 1.8, shaft: 0.75 };
        Self { open: false, unlit: false, cut, early: 0., lane: AISLE, mixed: false, garden: false, tone: 0x4f8f7b, flank: None, joints }
    }
}

/// The panels beside the stairs stand upright under the lamps over the doors and
/// look as bright as the cover of the doors, about 200 of 255 on both in #7264,
/// #1977 and #3350. The shade they share with it came out at 241.
const FACE: f64 = 0.6;
fn dimmed(c: Color, k: f64) -> Color {
    Color { r: c.r * k, g: c.g * k, b: c.b * k }
}

/// Stairs from one side and a pair of escalators from the other lead to the
/// same landing above. White panels close the space under both flights.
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
    kind: &Access,
) {
    let &Access { open, unlit, cut, early, lane, mixed, garden, tone, flank, joints } = kind;
    let at = |t: f64| line.at(t);
    let lo = lane + 0.12;
    let hi = width - 0.12;
    let w = hi - lo;
    let mid = x((lo + hi) / 2.);
    let hall = f + STEPS * RISE;
    // The rest of the well is no brighter than its flank. An estimate.
    let well = if flank.is_none() { dimmed(white, 0.7) } else { white };
    let top = -FOOT + STEPS * RUN;
    let split = if mixed { hi - 1.24 } else { hi };
    let flight = split - lo;
    let step = x((lo + split) / 2.);
    for j in js::range(0., STEPS) {
        let h = (j + 1.) * RISE;
        let t = -FOOT + (j + 0.5) * RUN;
        b.box_(Mat::GRANITE, at(t), step, f + h - 0.1, flight - 0.12, 0.2, RUN + 0.003, stone(0xb9b7b1, 4.2));
        b.box_(Mat::STEEL, at(t - RUN / 2. + 0.02), step, f + h + 0.001, flight - 0.12, 0.008, 0.04, 0x77787a);
    }
    // Escalators, stationary: dark step bands between glass balusters.
    let start = FOOT - 0.4;
    let finish = top + LANDING;
    let moving = |start: f64, finish: f64, lanes: &[f64], wide: f64, rails: &[f64]| {
        let (from, to) = (at(start), at(finish));
        let out = js::sign(start - finish);
        let steps = js::ceil((hall - f) / 0.2);
        let climb = Climb { b, d: from, way: js::sign(to - from), f, steps, run: js::abs(to - from) / steps, rise: (hall - f) / steps, drift: 0., crest: true };
        for &q in lanes {
            climb.lane(q, wide - 0.33);
        }
        // Deep green or colourless panes.
        let side = if green(tone) { Side::Tint(0x2f7a62) } else { Side::Glass(tone) };
        for &q in rails {
            climb.side(q, side);
        }
        // Slim black posts with a strip of yellow pictograms and a signal light
        // (#23128, #1977, #7272, #23132). One of them stops, the others are dark.
        for (i, &q) in rails.iter().enumerate() {
            let t = start + out * 1.35;
            b.box_(Mat::PAINT, at(t), q, f + 0.53, 0.13, 1.06, 0.16, 0x1f2123);
            b.box_(Mat::PAINT, at(t + out * 0.076), q, f + 0.52, 0.1, 0.62, 0.02, 0xe6e6e2);
            for j in js::range(0., 4.) {
                b.box_(Mat::PAINT, at(t + out * 0.084), q, f + 0.31 + j * 0.14, 0.066, 0.066, 0.02, 0xe2b71f);
            }
            let (key, c) = if i == 0 { (Mat::LIGHT, 0xe0303c) } else { (Mat::PAINT, 0x33383a) };
            b.box_(key, at(t + out * 0.076), q, f + 0.97, 0.08, 0.08, 0.02, c);
        }
        // A bare post keeps trolleys off one of the lanes.
        if lanes.len() > 1 {
            b.pole(Mat::STEEL, at(start + out * 1.2), lanes[1] + (rails[0] - rails[1]) * 0.12, f + 0.47, 0.03, 0.94, 0xc4c7c7);
        }
    };
    moving(start, finish, &[-1., 1.].map(|k| mid + k * w * 0.25), w * 0.5, &[-1., 0., 1.].map(|u| mid + u * (w / 2. - 0.09)));
    if mixed {
        moving(0.4 - FOOT, top, &[x((split + hi) / 2.)], hi - split, &[x(split + 0.09), x(hi - 0.09)]);
    }

    // Stringers, handrails and the panelled block below.
    let p = |t: f64, u: f64, h: f64| b.coord(at(t), x(u), h);
    let mid = (lo + hi) / 2.;
    for u in [lo - 0.02, hi + 0.02] {
        let outer = u < mid;
        let o = if outer { -0.016 } else { 0.016 };
        let sill = hall - 0.34;
        let seam = flank.and_then(|f| f.line).unwrap_or(JOINT);
        let joint = |t: f64, v: f64, low: f64, high: f64| {
            b.quad(Mat::BASE, p(t, u + o, low), p(v, u + o, low), p(v, u + o, high), p(t, u + o, high), seam, 1.);
        };
        let tiles = flank.filter(|_| outer).and_then(|f| Some((f.tiles?, f.color)));
        let face = match flank.filter(|_| outer) {
            None => dimmed(white, FACE),
            Some(Flank { tiles: Some(_), .. }) => tint(0xc9c7c2, 1.9),
            Some(flank) => dimmed(flank.color, 0.8),
        };
        let deep = if flank.is_some_and(|f| f.line.is_some()) { 0.045 } else { 0.016 };
        // With a bay below the landing the panels stop where the flight passes
        // the ceiling.
        let bay = garden && outer;
        // White wall panels fill the flank. The steel stringer is a narrow band.
        for (low, high) in [(-FOOT, top), (start, finish)] {
            let slope = |t: f64| f + (hall - f) * (t - low) / (high - low);
            // The lower edge of the stringer: every joint runs up to it.
            let edge = |t: f64| (sill - f) * (t - low) / (high - low);
            let stop = if bay { low + (high - low) * (roof - f) / (hall - f) } else { high };
            b.quad(Mat::PAINT, p(low, u, f), p(stop, u, f), p(stop, u, if bay { roof } else { hall }), p(low, u, f + 0.01), face, 1.);
            if bay {
                b.quad(Mat::PAINT, p(stop, u, roof), p(high, u, roof), p(high, u, hall), p(stop, u, roof + 0.01), well, 1.);
            }
            b.quad(
                Mat::STEEL,
                p(low, u + o * 1.3, f),
                p(high, u + o * 1.3, sill),
                p(high, u + o * 1.3, hall + 0.12),
                p(low, u + o * 1.3, f + 0.12),
                0xb4b6b5,
                1.,
            );
            if let Some((key, color)) = tiles {
                if !bay {
                    // Cut along the stringer like the real tiles, in step with
                    // those under the landing.
                    const PICTURE: f64 = 0.69;
                    let whole = PICTURE * 40.;
                    let origin = js::floor(line.run(low, high).0 / whole) * whole;
                    let corner = |t: f64, h: f64| (p(t, u + o * 0.6, f + h), [h / PICTURE, (at(t) - origin) / PICTURE]);
                    b.quad_uv(key, [corner(low, 0.), corner(high, 0.), corner(high, sill - f + 0.05), corner(low, 0.05)], color);
                }
                continue;
            }
            for h in js::upto(joints.first, sill - f, joints.row) {
                let t = low + (high - low) * h / (sill - f);
                if !bay || f + h + 0.34 < roof {
                    joint(t, stop, f + h, f + h + deep);
                }
            }
            for q in js::upto(joints.pitch, js::abs(high - low), joints.pitch) {
                let t = high - js::sign(high - low) * q;
                let k = edge(t) + 0.05;
                if k > 0.2 && (!bay || slope(t) < roof) {
                    joint(t - 0.007, t + 0.007, f, f + k);
                }
            }
        }
        let base = if bay { roof } else { f };
        if !bay {
            // The dark plinth goes on to the foot of either flight (#7264).
            for (low, high) in [(-FOOT, top), (start, finish)] {
                let from = low + (high - low) * 0.13 / (hall - f);
                let q = u + o * 1.45;
                b.quad(Mat::GRANITE, p(from, q, f), p(high, q, f), p(high, q, f + 0.13), p(from, q, f + 0.13), 0x343536, 1.);
            }
            b.box_(Mat::GRANITE, at((top + finish) / 2.), x(u + o * 1.4), f + 0.065, 0.01, 0.13, finish - top + 3., 0x343536);
        }
        match tiles {
            Some((key, color)) if !bay => {
                let (d, e) = line.run(top, finish);
                b.sweep(key, d, e, &[P(x(u), f), P(x(u), hall)], color, 0.69, 3.2);
            }
            _ => {
                if tiles.is_none() {
                    for h in js::upto(joints.first, hall - f, joints.row).filter(|h| f + h > base) {
                        joint(top, finish, f + h, f + h + deep);
                    }
                }
                b.quad(Mat::PAINT, p(top, u, base), p(finish, u, base), p(finish, u, hall), p(top, u, hall), face, 1.);
            }
        }
        let hold = if mixed && !outer { split - 0.06 } else { u };
        for h in [0.62, 0.92] {
            b.rod(Mat::STEEL, p(-FOOT, hold, f + h), p(top, hold, hall + h), 0.022, 0xd3d5d4, 0.);
        }
    }
    for j in js::range_to(0., 8.) {
        let t = -FOOT + (top + FOOT) * j / 8.;
        let h = f + (hall - f) * j / 8.;
        for u in [Some(lo - 0.02), open.then_some(hi + 0.02)].into_iter().flatten() {
            b.box_(Mat::STEEL, at(t), x(u), h + 0.46, 0.035, 0.92, 0.035, 0xd3d5d4);
        }
    }
    if garden {
        planted(b, x, line, [lo, hi], [f, roof, hall], [(-FOOT, top), (start, finish)], well);
    }
    let (d, e) = line.run(top, finish);
    b.sweep(Mat::GRANITE, d, e, &[P(x(lo), hall), P(x(hi), hall)], stone(0xb9b7b1, 4.2), 2., 3.2);
    if unlit {
        return;
    }
    // The opening through the ceiling and the lit hall above it.
    let lit = tint(0xdddcd8, 0.8);
    let (d, e) = line.run(-SHAFT - early, SHAFT);
    // Its walls are lit from above, out of reach of the platform lights.
    b.sweep(Mat::LIGHT, d, e, &[P3(x(lane), roof, 0.62), P3(x(lane), cut, 0.8)], lit, 2., 3.2);
    b.sweep(Mat::LIGHT, d, e, &[P3(x(width), roof, 0.66), P3(x(width), cut, 0.84)], lit, 2., 3.2);
    if cut == upper {
        b.sweep(Mat::LIGHT, d, e, &[P(x(lane), upper), P(x(width), upper)], tint(0xd4d3d0, 0.86), 1., 3.2);
        b.sweep(Mat::STRIP, d, e, &[P(x(lane + 0.9), upper - 0.02), P(x(lane + 1.05), upper - 0.02)], 0xffffff, 1., 3.2);
    }
    for h in js::upto(roof + joints.shaft, cut, joints.row) {
        for u in [lane + 0.01, width - 0.01] {
            b.sweep(Mat::BASE, d, e, &[P(x(u), h), P(x(u), h + 0.016)], JOINT, 1., 3.2);
        }
    }
    for (k, end) in [(-1., SHAFT + early), (1., SHAFT)] {
        let mid = x((lane + width) / 2.);
        b.box_(Mat::PAINT, at(k * end), mid, (roof + cut) / 2., width - lane, cut - roof, 0.05, well);
        b.box_(Mat::STEEL, at(k * (end + 0.03)), mid, roof + 0.02, width - lane, 0.05, 0.03, 0x8e9092);
    }
}
/// Whether glass is green rather than colourless.
fn green(tone: u32) -> bool {
    (tone >> 8 & 0xff) > (tone >> 16 & 0xff) + 24
}

/// The bay below the landing: sloping soffits at both ends, two lamps and a bed
/// of shrubs behind a granite curb (#6474, #43870, #40659 at I214, #38262 at
/// I213). The bed in the photographs lies under the back of one flight; here it
/// takes the middle, between the two. Its size is an estimate.
fn planted(b: &Batch, x: Lateral, line: &Along, [lo, hi]: [f64; 2], [f, roof, hall]: [f64; 3], flights: [(f64, f64); 2], white: Color) {
    let at = |t: f64| line.at(t);
    let p = |t: f64, u: f64, h: f64| b.coord(at(t), x(u), h);
    let back = hi - 0.03;
    let [a, z] = flights.map(|(low, high)| {
        let place = |h: f64| low + (high - low) * (h + 0.34 - f) / (hall - f);
        let (edge, wall, head) = (place(roof), place(f + 2.35), f + 2.35);
        b.quad(Mat::PAINT, p(edge, lo, roof), p(edge, back, roof), p(wall, back, head), p(wall, lo, head), white, 1.);
        b.quad(Mat::PAINT, p(wall, lo, f), p(wall, back, f), p(wall, back, head), p(wall, lo, head), white, 1.);
        (edge, wall)
    });
    let m = (a.0 + z.0) / 2.;
    b.quad(Mat::PAINT, p(a.0, lo, roof), p(z.0, lo, roof), p(z.0, back, roof), p(a.0, back, roof), white, 1.);
    for o in [-1.1, 1.1] {
        b.pole(Mat::LAMP, at(m + o), x((lo + hi) / 2.), roof - 0.008, 0.11, 0.02, 0xf4f6ff);
    }
    let (from, to, front) = (a.1 + 0.05, z.1 - 0.05, lo + 0.55);
    b.box_(Mat::GRANITE, at((from + to) / 2.), x(front), f + 0.25, 0.34, 0.5, to - from, stone(0xb9b7b1, 5.));
    b.quad(Mat::BASE, p(from, front, f + 0.45), p(to, front, f + 0.45), p(to, back, f + 0.62), p(from, back, f + 0.62), 0x4b6136, 1.);
    planting(b, 2140., 26, 2., 0., |t, u| p(from + 0.3 + (to - from - 0.6) * t, front + 0.4 + (back - front - 0.8) * u, f + 0.46));
    // Flowers along the curb.
    for i in 0..13u32 {
        let (q, u) = (from + 0.4 + (to - from - 0.8) * f64::from(i) / 12., front + 0.3 + f64::from(i * 7 % 4) * 0.07);
        b.box_(Mat::PAINT, at(q), x(u), f + 0.55, 0.16, 0.14, 0.2, [0xd8b72e, 0x8f7cc4, 0xb9a58d][i as usize % 3]);
    }
}

/// 대합실이 없는 쪽의 계단참과 천장의 등 사이가 2 m보다 넓다.
#[test]
fn a_person_fits_on_the_landing_without_a_hall() {
    if WEB_LOOK {
        return;
    }
    let (f, y) = (1.124, 6.04);
    assert!(above_landing(f, y) - 0.02 > f + STEPS * RISE + 2.);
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
        Some(Floor::Wave) => {
            // Dark slabs lie scattered beside the stairs (#30689, #30686).
            // Towards both ends a dark band winds along instead and meets
            // straight ones (#1058 at I219, #23131 at I220).
            for (t, i) in span(-FOOT, FOOT, 1.2) {
                for j in js::range(0., 3.) {
                    if (i + j) % 2. == 0. {
                        tile(t + if j % 2. != 0. { 0.2 } else { 0. }, 1.25 + j * 0.82, 0.6, 0.6);
                    }
                }
            }
            let mid = at(0.);
            let shift = |d: f64| x(0.62 * js::sin((d - mid) * PI / 9.6)) - x(0.);
            let band = [P(x(1.68), f + 0.006), P(x(2.06), f + 0.006)];
            for k in [-1., 1.] {
                if end - 1. < FOOT + 2. {
                    continue;
                }
                let (lo, hi) = line.run(k * (FOOT + 1.2), k * (end - 1.));
                b.sweep_with(GLOSS_PAVING, lo, hi, &band, dark, 1., 1.2, Sweep { shift: Some(&shift), ..Default::default() });
                for (t, _) in span(FOOT + 1.2, end - 1., 9.6) {
                    let w = wide(t);
                    tile(k * t, (w + 0.95) / 2., w - 0.95, 0.3);
                }
            }
        }
        Some(Floor::Edge) => {
            for k in [-1., 1.] {
                tile(k * (ROOM + end) / 2., AISLE - 0.3, 0.3, end - ROOM);
            }
        }
    }
    // A second guiding line runs about 1.7 m inside the one along the doors and
    // is tied to it ahead of the stairs (#6498, #1975, #6487, #41265, #30701).
    if !plan.single {
        let u = if plan.posts.is_none() { 2.4 } else { 1.9 };
        let (lo, hi) = line.run(-end + 1.2, end - 1.2);
        b.sweep(Mat::RIBS, lo, hi, &[P(x(u - 0.15), f + 0.0105), P(x(u + 0.15), f + 0.0105)], 0xf6ecdc, 0.3, 3.2);
        for k in [-1., 1.] {
            b.box_(Mat::BUMPS, at(k * (FOOT + 1.3)), x((0.8 + u + 0.3) / 2.), f + 0.0105, u - 0.5, 0.027, 0.3, WHITE);
        }
    }
    // Tactile lines ahead of the first treads.
    for k in [-1., 1.] {
        let t = k * (FOOT + 1.15 + if k * (at(1.) - at(0.)) > 0. { 0.7 } else { 0. });
        b.box_(Mat::BUMPS, at(t), x((AISLE + width) / 2.), f + 0.0105, width - AISLE - 0.2, 0.025, 0.3, WHITE);
    }
}
