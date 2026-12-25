//! `src/scene/stations/ground-houses.ts`.
//!
//! Stations with their gates on the level of the platform.
use crate::course::{Course, Platform};
use crate::js::{self, PI};
use crate::material::{Mat, mat};
use crate::scene::geometry::*;
use crate::scene::platform_finish::{PAVING, PAVING_PITCH, TACTILE_TINT};
use crate::scene::verge::verge_land;
use crate::scene::way::gap_at;
use crate::scene::wayside::cross_section;

const SKYLIGHT: Mat = mat("dangsan-skylight");

/// Polished grey stone, and a guide strip of ribbed yellow slabs.
fn paved(b: &Batch, [u, w]: [f64; 2], [left, right]: [f64; 2], y: f64, color: u32) {
    let line = [P(js::min(left, right), y), P(js::max(left, right), y)];
    b.sweep(
        PAVING,
        js::min(u, w),
        js::max(u, w),
        &line,
        color,
        PAVING_PITCH,
        1.55,
    );
}

// Sindap on the Seongsu branch has its ticket hall beside the platform to
// Sinseol-dong, on the same level (photographs 23383, 23385, 23387, 28291). The
// other platform is reached by a glass footbridge. The side and the place
// follow the OpenStreetMap footprint in `SITE`. Sizes are read off doors and
// are estimates.
/// World point on the axis of the door.
const DOOR: [f64; 2] = [6127., -417.8];
const SITE: [f64; 2] = [6124., -425.];
const LONG: f64 = 23.;
const DEEP: f64 = 13.;
const HIGH: f64 = 6.6;
const WALL: u32 = 0xe3e5e4;
const FLOOR: u32 = 0xa4a7a8;
const ROOF: u32 = 0xd5d8d8;
pub fn ground_station(line: &str, code: &str) -> bool {
    line == "K2S" && code == "211-2"
}
/// The footprint drawn here instead of with the generic town.
pub fn ground_site(line: &str, x: f64, z: f64) -> bool {
    line == "K2S" && SITE == [x, z]
}

const DOOR_WIDTH: f64 = 5.2;
/// How far the floor goes on behind the platform edge.
const ROOM: f64 = 6.4;
#[derive(Clone, Copy, Debug)]
pub struct Gate {
    pub d: f64,
    /// Side of the tracks with the house.
    pub town: f64,
    /// Half the length of the house.
    pub half: f64,
}
pub fn ground_gate(c: &Course, st: &Platform) -> Option<Gate> {
    ground_station(&c.line.code, &st.stop.code).then(|| {
        let (d, q) = cross_section(c, DOOR[0], DOOR[1], st.d);
        Gate {
            d,
            town: if q > gap_at(c, d) / 2. { 1. } else { -1. },
            half: LONG / 2.,
        }
    })
}
/// From just inside the platform to the middle of the hall behind it.
pub const GROUND_WAY: f64 = ROOM - 1.6;

/// The house beside one platform, whose outer edge lies at `edge`.
pub fn ground_house(b: &Batch, st: &Platform, edge: f64, s: f64, f: f64, exterior: Mat) {
    let c = &*b.course;
    let Some(Gate { d, .. }) = ground_gate(c, st) else {
        return;
    };
    let q = |v: f64| edge + s * v;
    let under = |v: f64| {
        let p = c.place(d, q(v) * c.layout_sign(d), 0.);
        let y = verge_land(c).and_then(|land| land.ground.as_ref().map(|ground| ground(p.x, p.z)));
        js::min(f - 0.6, y.map_or(-2.2, |y| y - c.frame(d).y))
    };
    // Boxes from u to w along the line and from v to z away from the platform.
    let box_ = |key: Mat, [u, w]: [f64; 2], [v, z]: [f64; 2], [low, high]: [f64; 2], color: u32| {
        b.box_(
            key,
            d + (u + w) / 2.,
            q((v + z) / 2.),
            (low + high) / 2.,
            js::abs(z - v),
            high - low,
            w - u,
            color,
        );
    };
    let half = DOOR_WIDTH / 2.;
    let (a, z) = (-LONG / 2., LONG / 2.);
    let low = under(DEEP + 3.);
    let base = low - 0.6;
    let head = f + 2.75;
    let top = f + HIGH;
    // Mass of the house around the room behind the door.
    box_(Mat::BASE, [a, z], [0.12, DEEP], [base, f - 0.14], 0xa8a59d);
    box_(
        Mat::BASE,
        [-half, half],
        [0., ROOM],
        [f - 0.14, f - 0.006],
        FLOOR,
    );
    paved(b, [d - half, d + half], [q(0.), q(ROOM)], f, FLOOR);
    let strip = [q(0.3), q(ROOM - 0.2)];
    let strip = [
        P(js::min(strip[0], strip[1]), f + 0.006),
        P(js::max(strip[0], strip[1]), f + 0.006),
    ];
    b.sweep(
        Mat::RIBS,
        d - 0.15,
        d + 0.15,
        &strip,
        TACTILE_TINT,
        0.3,
        3.2,
    );
    for (u, w, y) in [
        (a, -half, f - 0.14),
        (half, z, f - 0.14),
        (-half, half, head + 0.12),
    ] {
        box_(Mat::BASE, [u, w], [0.12, DEEP], [y, top], WALL);
    }
    box_(
        Mat::BASE,
        [-half, half],
        [0.12, ROOM],
        [head, head + 0.12],
        0xe2e2de,
    );
    for o in [-0.9, 0.9] {
        box_(
            Mat::LAMP,
            [o - 0.6, o + 0.6],
            [ROOM / 2. - 0.08, ROOM / 2. + 0.08],
            [head - 0.03, head],
            0xf6f3e8,
        );
    }
    // Walls of the room.
    for o in [-1., 1.] {
        box_(
            Mat::BASE,
            [o * half - 0.03, o * half + 0.03],
            [0.12, ROOM],
            [f, head],
            WALL,
        );
    }
    // Street doors: glass in steel frames, with the daylight behind them.
    box_(
        Mat::LIGHT,
        [-half, half],
        [ROOM - 0.05, ROOM],
        [f, head],
        0xc4d4d6,
    );
    for i in js::range_to(0., 4.) {
        let u = -half + DOOR_WIDTH * i / 4.;
        box_(
            Mat::STEEL,
            [u - 0.045, u + 0.045],
            [ROOM - 0.14, ROOM - 0.05],
            [f, head],
            0x8d9598,
        );
    }
    box_(
        Mat::STEEL,
        [-half, half],
        [ROOM - 0.14, ROOM - 0.05],
        [f + 2.16, f + 2.26],
        0x8d9598,
    );
    box_(
        Mat::BASE,
        [-half, half],
        [ROOM, DEEP],
        [f - 0.14, head + 0.12],
        WALL,
    );
    // Four fare gates in line with the doors of the room.
    for i in js::range(0., 4.) {
        let u = -1.62 + i * 1.08;
        box_(
            Mat::STEEL,
            [u - 0.1, u + 0.1],
            [1.5, 2.9],
            [f, f + 0.98],
            0xc3c7c8,
        );
        box_(
            Mat::RUBBER,
            [u - 0.085, u + 0.085],
            [1.62, 2.78],
            [f + 0.98, f + 1.],
            0x24303a,
        );
        box_(
            Mat::PAINT,
            [u - 0.104, u + 0.104],
            [1.5, 1.56],
            [f + 0.55, f + 0.9],
            0x3f9a63,
        );
    }
    // Face to the square, doors and steps. White panels below, a wide blue
    // window above the doors.
    let front = DEEP;
    for u in js::upto(a + 1.9, z, 1.9) {
        box_(
            Mat::PAINT,
            [u - 0.012, u + 0.012],
            [front, front + 0.012],
            [low, top],
            0xb4b9b9,
        );
    }
    for y in js::upto(low + 1.2, top, 1.2) {
        box_(
            Mat::PAINT,
            [a, z],
            [front, front + 0.012],
            [y - 0.012, y + 0.012],
            0xb4b9b9,
        );
    }
    box_(
        Mat::LIGHT,
        [-7., z - 0.6],
        [front + 0.01, front + 0.06],
        [f + 3.5, top - 0.5],
        0x2f6ea8,
    );
    for u in js::through(-7., z - 0.5, 1.49) {
        box_(
            Mat::STEEL,
            [u - 0.03, u + 0.03],
            [front + 0.06, front + 0.12],
            [f + 3.5, top - 0.5],
            0xc9d2d6,
        );
    }
    for y in js::upto(f + 3.5, top - 0.4, 0.65) {
        box_(
            Mat::STEEL,
            [-7., z - 0.6],
            [front + 0.06, front + 0.1],
            [y - 0.025, y + 0.025],
            0xc9d2d6,
        );
    }
    box_(
        Mat::BASE,
        [-4., 5.4],
        [front, front + 2.6],
        [f + 2.95, f + 3.4],
        0xe6e8e7,
    );
    for u in [-3.6, 5.] {
        box_(
            Mat::BASE,
            [u - 0.3, u + 0.3],
            [front + 1.9, front + 2.5],
            [low, f + 2.95],
            0xe6e8e7,
        );
    }
    box_(
        Mat::BASE,
        [a - 0.15, z + 0.15],
        [0., front + 0.15],
        [top, top + 0.25],
        ROOF,
    );
    box_(
        Mat::LIGHT,
        [-half, half],
        [front, front + 0.04],
        [f, head],
        0x4d6468,
    );
    for i in js::range_to(0., 4.) {
        let u = -half + DOOR_WIDTH * i / 4.;
        box_(
            Mat::STEEL,
            [u - 0.04, u + 0.04],
            [front, front + 0.1],
            [f, head],
            0xc9cdcd,
        );
    }
    box_(
        Mat::GRANITE,
        [-half - 1.4, half + 1.4],
        [front, front + 2.],
        [base, f],
        FLOOR,
    );
    // Steps down to the square, with a rail at both ends.
    let (from, wide) = (front + 2., half + 1.4);
    let n = js::ceil((f - low) / 0.16);
    let rise = (f - low) / n;
    for i in js::range(0., n) {
        let top = f - (i + 1.) * rise;
        let tone = if i % 2. != 0. { 0xbab7af } else { 0xc4c1b9 };
        box_(
            Mat::GRANITE,
            [-wide, wide],
            [from + 0.32 * i, from + 0.32 * (i + 1.)],
            [low - 0.5, top],
            tone,
        );
    }
    for o in [-1., 1.] {
        let foot = b.coord(d + o * wide, q(from + 0.32 * n), low + 0.92);
        b.rod(
            Mat::STEEL,
            b.coord(d + o * wide, q(from), f + 0.92),
            foot,
            0.035,
            0x90989b,
            0.,
        );
    }
    // The name runs along the front of the porch.
    b.face(
        exterior,
        d + 0.7,
        q(front + 2.62),
        f + 3.175,
        2.2,
        0.44,
        s * HALF,
        WHITE,
        0.,
    );
}

/// The glass footbridge of Sindap between the stairs of its two platforms
/// (photographs 138, 23389, 26599). `mids` are the middles of the flights in
/// order, which end at `d` on the floor `y`. Its depth along the track is an
/// estimate.
pub fn footbridge(b: &Batch, d: f64, mids: &[f64], f: f64, y: f64) {
    const STEEL: u32 = 0xb4bbbd;
    const PANE: u32 = 0x9fc4c9;
    const BLUE: u32 = 0x4fc3e6;
    let lo = js::min_of(mids.iter().copied()) - 1.5;
    let hi = js::max_of(mids.iter().copied()) + 1.5;
    let (x, span, deep) = ((lo + hi) / 2., hi - lo, 3.6);
    let mid = d + deep / 2.;
    let top = y + 2.5;
    b.box_(Mat::CEMENT, mid, x, y - 0.22, span, 0.44, deep, 0xa3a7a7);
    paved(b, [d, d + deep], [lo, hi], y + 0.002, FLOOR);
    b.sweep(
        Mat::RIBS,
        mid - 0.15,
        mid + 0.15,
        &[P(lo + 0.4, y + 0.008), P(hi - 0.4, y + 0.008)],
        TACTILE_TINT,
        0.3,
        3.2,
    );
    let wall = |at: f64, from: f64, to: f64| {
        if to - from < 0.05 {
            return;
        }
        b.box_(
            Mat::GLASS,
            at,
            (from + to) / 2.,
            y + 1.2,
            to - from,
            2.3,
            0.04,
            PANE,
        );
        let n = js::max(1., js::round((to - from) / 1.5));
        for i in js::range_to(0., n) {
            b.box_(
                Mat::STEEL,
                at,
                from + (to - from) * i / n,
                y + 1.25,
                0.09,
                2.5,
                0.1,
                STEEL,
            );
        }
        for h in [0.06, 1.05, 2.44] {
            b.box_(
                Mat::STEEL,
                at,
                (from + to) / 2.,
                y + h,
                to - from,
                0.08,
                0.09,
                STEEL,
            );
        }
    };
    // Open towards the stairs.
    let mut from = lo;
    for q in mids {
        wall(d + 0.05, from, q - 1.12);
        from = q + 1.12;
    }
    wall(d + 0.05, from, hi);
    wall(d + deep - 0.05, lo, hi);
    for q in [lo, hi] {
        b.box_(Mat::GLASS, mid, q, y + 1.2, 0.04, 2.3, deep - 0.1, PANE);
        for h in [0.06, 1.05, 2.44] {
            b.box_(Mat::STEEL, mid, q, y + h, 0.09, 0.08, deep, STEEL);
        }
    }
    // Ridged roof of grey sheet with blue panes.
    for s in [-1., 1.] {
        let eave = mid + s * (deep / 2. + 0.25);
        let n = js::round(span / 1.6);
        for i in js::range(0., n) {
            let p = lo + span * i / n;
            let q = lo + span * (i + 1.) / n;
            let (key, color) = if i % 3. == 1. {
                (SKYLIGHT, BLUE)
            } else {
                (Mat::BASE, 0x6a7073)
            };
            b.quad(
                key,
                b.coord(eave, p, top),
                b.coord(eave, q, top),
                b.coord(mid, q, top + 0.75),
                b.coord(mid, p, top + 0.75),
                color,
                1.,
            );
        }
    }
    for q in mids {
        for s in [-0.95, 0.95] {
            b.box_(
                Mat::STEEL,
                mid + 0.5,
                q + s,
                (f + y - 0.44) / 2.,
                0.34,
                y - 0.44 - f,
                0.34,
                0xd8dcdb,
            );
        }
        // Glazed sides and roof over the upper part of the flight.
        let run = 9.;
        let slope = (y - f) / 14.4;
        let low = y - slope * run;
        for s in [-1.2, 1.2] {
            let x = q + s;
            b.quad(
                Mat::GLASS,
                b.coord(d - run, x, low + 0.3),
                b.coord(d, x, y + 0.3),
                b.coord(d, x, top),
                b.coord(d - run, x, low + 2.5),
                PANE,
                1.,
            );
            for h in [0.3, 2.5] {
                b.rod(
                    Mat::STEEL,
                    b.coord(d - run, x, low + h),
                    b.coord(d, x, y + h),
                    0.05,
                    STEEL,
                    0.,
                );
            }
            for i in js::range_to(0., 6.) {
                let t = i / 6.;
                b.box_(
                    Mat::STEEL,
                    d - run * (1. - t),
                    x,
                    low + slope * run * t + 1.4,
                    0.07,
                    2.2,
                    0.07,
                    STEEL,
                );
            }
        }
        let [l, r] = [q - 1.3, q + 1.3];
        b.quad(
            Mat::GLASS,
            b.coord(d - run, l, low + 2.52),
            b.coord(d - run, r, low + 2.52),
            b.coord(d, r, top + 0.02),
            b.coord(d, l, top + 0.02),
            BLUE,
            1.,
        );
    }
}

/// Where the platform of Seoul Station on the Gyeongui line ends.
#[derive(Clone, Copy, Debug)]
pub struct Terminal {
    pub d: f64,
    /// Points away from Sinchon.
    pub out: f64,
}
/// Seoul Station of the Gyeongui line: no stairs either. Beyond the end of the
/// platform a glass screen and a row of fare gates lead into the building
/// (photographs 19678, 26708, 28688).
pub fn terminal_gate(c: &Course, st: &Platform) -> Option<Terminal> {
    if c.line.code != "KcS" || st.stop.code != "P313" {
        return None;
    }
    let next = c.stations.iter().find(|o| o.stop.code == "P314")?;
    let out = if next.d > st.d { -1. } else { 1. };
    Some(Terminal {
        d: st.d + out * st.half,
        out,
    })
}
pub const TERMINAL_RUN: f64 = 6.8;
/// The gate room between the two tracks. Its length and height are estimates.
pub fn terminal_room(b: &Batch, end: f64, out: f64, left: f64, right: f64, f: f64, exit: Mat) {
    // Clear of the trains, which stop beside the end of the island.
    let x = (left + right) / 2.;
    let half = js::min(4.2, (right - left) / 2. - 0.5);
    let head = f + 3.;
    let box_ = |key: Mat, [u, v]: [f64; 2], q: f64, w: f64, [low, high]: [f64; 2], color: u32| {
        b.box_(
            key,
            end + out * (u + v) / 2.,
            x + q,
            (low + high) / 2.,
            w,
            high - low,
            js::abs(v - u),
            color,
        );
    };
    let run = TERMINAL_RUN;
    let wide = 2. * half;
    box_(Mat::CEMENT, [0., run], 0., wide, [-1.3, f - 0.14], 0x9b9c98);
    box_(
        Mat::BASE,
        [0.08, run],
        0.,
        wide,
        [f - 0.14, f - 0.006],
        0xb7b4ad,
    );
    paved(
        b,
        [end + out * 0.08, end + out * run],
        [x - half, x + half],
        f,
        0xb2b3b2,
    );
    box_(
        Mat::BASE,
        [0.1, run],
        0.,
        wide + 0.3,
        [head, head + 0.3],
        0xd9dad7,
    );
    for s in [-1., 1.] {
        box_(
            Mat::BASE,
            [0.1, run],
            s * (half - 0.06),
            0.12,
            [f, head],
            0xd6d4cc,
        );
        for u in [2., 4.8] {
            box_(
                Mat::LAMP,
                [u - 0.14, u + 0.14],
                s * half * 0.45,
                1.3,
                [head - 0.03, head],
                0xf6f3e8,
            );
        }
    }
    // Glass screen towards the platform with a gap of three metres.
    for s in [-1., 1.] {
        box_(
            Mat::GLASS,
            [0.12, 0.17],
            s * (half + 1.5) / 2.,
            half - 1.5,
            [f + 0.1, f + 2.3],
            0xa9bcc0,
        );
        for q in [1.5, (half + 1.5) / 2., half - 0.1] {
            box_(Mat::STEEL, [0.09, 0.2], s * q, 0.07, [f, head], 0xa7adb0);
        }
    }
    box_(Mat::BASE, [0.1, 0.19], 0., wide, [f + 2.3, head], 0xdfe1e0);
    box_(
        Mat::BASE,
        [0.02, 0.1],
        0.,
        3.6,
        [f + 2.38, f + 2.86],
        0x1d4f91,
    );
    b.face(
        exit,
        end + out * 0.012,
        x,
        f + 2.62,
        3.4,
        0.42,
        if out > 0. { PI } else { 0. },
        WHITE,
        0.,
    );
    let n = js::floor((wide - 1.) / 1.08);
    for i in js::range_to(0., n) {
        let q = (i - n / 2.) * 1.08;
        box_(Mat::STEEL, [2.7, 4.1], q, 0.2, [f, f + 0.98], 0xc3c7c8);
        box_(
            Mat::RUBBER,
            [2.82, 3.98],
            q,
            0.17,
            [f + 0.98, f + 1.],
            0x24303a,
        );
        box_(
            Mat::PAINT,
            [2.68, 2.7],
            q,
            0.2,
            [f + 0.3, f + 0.95],
            0x2a5ba6,
        );
    }
    super::gyeongui_sites::terminal(b, end, out, x, half, f);
    // Doors to the hall of the building, lit from behind.
    box_(Mat::LIGHT, [run - 0.05, run], 0., wide, [f, head], 0xd6dfdf);
    for i in js::range_to(0., 6.) {
        box_(
            Mat::STEEL,
            [run - 0.14, run - 0.05],
            (i / 6. - 0.5) * (wide - 0.2),
            0.08,
            [f, head],
            0x8d9598,
        );
    }
    box_(
        Mat::STEEL,
        [run - 0.14, run - 0.05],
        0.,
        wide,
        [f + 2.2, f + 2.3],
        0x8d9598,
    );
}
