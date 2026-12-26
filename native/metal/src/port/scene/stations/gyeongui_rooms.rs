//! Rooms of three stations of the Gyeongui Line that had none: the hall over
//! the tracks at Sinchon, and the halls inside the houses of Uncheon and
//! Imjingang. Kinds of things and colours are read off the photographs named
//! at each piece. Lengths, heights and places are estimates, prints our own.
use super::bridge_hall::{building_hall, deck_slab};
use super::hall_fittings::print;
use super::house_parts::Site;
use super::line2_halls::Upper;
use crate::course::{Course, Platform};
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{Hall, gate_span, rect, write};
use crate::scene::geometry::*;
use crate::scene::open_station::Apron;
use crate::scene::platform_finish::TACTILE_TINT;
use crate::scene::turnout::platform_access;
use crate::scene::way::gap_at;
use crate::scene::wayside::cross_section;

const FRAME: u32 = 0xb9c0c2;
const PANE: u32 = 0xc3dcdc;
const WOOD: u32 = 0xb07c46;

/// Front of the steel machine that tops up cards (38279, 36948, 36951).
fn top_up_front(b: &Batch) -> Mat {
    print(b, "Gyeongui rooms top-up", 336., 768., 1., |p| {
        rect(p, "#b3b8ba", 0., 0., 336., 768.);
        rect(p, "#24509a", 0., 0., 336., 64.);
        write(p, "교통카드 정산 · 충전", 168., 34., 30., 312., "#fff", 700);
        rect(p, "#4a4f54", 0., 64., 336., 430.);
        rect(p, "#e9eef0", 50., 100., 236., 170.);
        rect(p, "#5aa66a", 50., 100., 236., 34.);
        rect(p, "#c22f35", 36., 320., 100., 66.);
        rect(p, "#2b5ea8", 170., 320., 120., 34.);
        rect(p, "#24282b", 170., 376., 120., 60.);
    })
}

/// Sinchon on the branch to Seoul Station.
pub fn over_tracks(line: &str, id: &str) -> bool {
    !WEB_LOOK && line == "KcS" && id == "P314"
}
/// Ends of the hall over the platform, from the middle of the stairs. Just
/// short of the length at which such a hall gets windows: this one has none.
const REACH: [f64; 2] = [-6.75, 28.2];
pub fn hall_ends(c: &Course, st: &Platform) -> Option<[f64; 2]> {
    let o = platform_access(c, st);
    over_tracks(&c.line.code, &st.stop.code).then_some(REACH.map(|d| o + d))
}
pub fn under_hall(c: &Course, st: &Platform, d: f64) -> bool {
    hall_ends(c, st).is_some_and(|[from, to]| d > from - 0.4 && d < to + 0.4)
}
/// Lengths of the low roof beside the hall.
pub fn low_roof(c: &Course, st: &Platform, a: f64, z: f64) -> Vec<[f64; 2]> {
    hall_ends(c, st).map_or_else(|| vec![[a, z]], |[from, to]| vec![[a, from], [to, z]])
}
/// The hall stands on the walls of the cutting.
pub fn sinchon(b: &Batch, st: &Platform, aprons: &[Apron]) {
    let c = &*b.course;
    let Some([from, to]) = hall_ends(c, st) else { return };
    let gap = gap_at(c, st.d);
    let hall = building_hall(c, st, aprons, -3.4, gap + 3.4, REACH[1]);
    deck_slab(b, st, &hall, REACH, [-3.8, gap + 3.8], 0x4a4d4f);
    let (d, x, wide) = ((from + to) / 2., gap / 2., gap + 8.2);
    for s in [-1., 1.] {
        b.box_(Mat::BASE, d, x + s * (gap / 2. + 3.95), 8.8, 0.3, 4.8, to - from, 0xc6c9c8);
    }
    for end in [from, to] {
        b.box_(Mat::BASE, end, x, 8.8, wide, 4.8, 0.3, 0xc6c9c8);
    }
    b.box_(Mat::BASE, d, x, 11.3, wide + 0.3, 0.3, to - from + 0.6, 0xa9acac);
}
/// What stands in the hall of Sinchon beside the common parts.
pub fn hall(b: &Batch, st: &Platform, upper: &Upper) {
    if !over_tracks(&b.course.line.code, &st.stop.code) {
        return;
    }
    let hall = upper.hall;
    let &Hall { y, a, z, gate, left, right, .. } = hall;
    let lane = gate_span(&b.course, st, hall)[1] - 0.68;
    // A course of pinkish stone in the grey (38276, 38277).
    for (x, s) in [(left, 1.), (right, -1.)] {
        b.sweep(Mat::BASE, a, z, &[P(x + s * 0.007, y + 1.3), P(x + s * 0.007, y + 1.62)], 0xb8a69c, 1., 3.2);
    }
    // Rows of slatted benches under the light well (26839).
    for d in [gate + 6.4, gate + 8.1] {
        for x in js::upto(left + 3.4, lane - 1.9, 2.1) {
            for k in [-0.15, 0., 0.15] {
                b.box_(Mat::PAINT, d + k, x, y + 0.42, 1.5, 0.04, 0.12, WOOD);
            }
            b.box_(Mat::STEEL, d, x, y + 0.38, 1.3, 0.04, 0.06, 0x3a3d40);
            for o in [-0.5, 0.5] {
                b.pole(Mat::STEEL, d, x + o, y + 0.2, 0.03, 0.36, 0x3a3d40);
                b.box_(Mat::STEEL, d, x + o, y + 0.015, 0.08, 0.03, 0.44, 0x3a3d40);
            }
        }
    }
    // Two dark blue boards on feet beside the way out (26839, 29899).
    let notice = print(b, "Sinchon standing notice", 384., 768., 1., |p| {
        rect(p, "#1f3057", 0., 0., 384., 768.);
        write(p, "이용 안내", 192., 70., 44., 330., "#fff", 700);
        for i in 0..14 {
            rect(p, "#c9d1de", 40., 130. + 40. * f64::from(i), 304. - 36. * f64::from(i % 3), 9.);
        }
        rect(p, "#e9edf0", 0., 708., 384., 60.);
    });
    for d in [gate + 3.4, gate + 5.] {
        let x = lane + 1.8;
        if x + 0.6 > right - 0.9 {
            break;
        }
        b.box_(Mat::PAINT, d, x, y + 1.08, 0.96, 1.92, 0.1, 0x1f3057);
        b.box_(Mat::STEEL, d, x, y + 0.05, 1., 0.1, 0.56, 0x33383d);
        b.face(notice, d - 0.056, x, y + 1.08, 0.92, 1.84, 0., WHITE, 0.);
        b.face(notice, d + 0.056, x, y + 1.08, 0.92, 1.84, PI, WHITE, 0.);
    }
    // The glazed front of the waiting room under a blue head (38275).
    let head = print(b, "Sinchon waiting room", 1024., 128., 1.05, |p| {
        rect(p, "#1f4fa3", 0., 0., 1024., 128.);
        write(p, "고객대기실", 512., 66., 80., 700., "#fff", 700);
    });
    let (u, v) = (gate + 1.9, gate + 5.3);
    let mid = (u + v) / 2.;
    b.box_(Mat::LIGHT, mid, right - 0.02, y + 1.1, 0.03, 2.2, v - u, 0xcfd6d4);
    for i in js::range_to(0., 4.) {
        b.box_(Mat::STEEL, u + (v - u) * i / 4., right - 0.05, y + 1.1, 0.08, 2.2, 0.06, FRAME);
    }
    b.box_(Mat::PAINT, mid, right - 0.06, y + 2.42, 0.12, 0.44, v - u + 0.1, 0x1f4fa3);
    b.face(head, mid, right - 0.126, y + 2.42, 3.2, 0.4, -HALF, WHITE, 0.);
    // The machine by the glass screen (38279).
    if (upper.bare)(gate - 1.25, 0.5, 0) {
        b.box_(Mat::STEEL, gate - 1.25, left + 0.34, y + 0.98, 0.66, 1.96, 0.84, 0xaeb3b5);
        b.face(top_up_front(b), gate - 1.25, left + 0.676, y + 0.98, 0.82, 1.9, HALF, WHITE, 0.);
    }
}

/// Uncheon: behind the gates a glass wall with an open door, and the hall up to
/// the doors to the street (29542, 33352, 36946). `at`, `x` and `s` are those of
/// `uncheon_gates`: `u` runs along the house, `v` away from the platform. False
/// where the plain wall is to be drawn.
pub fn uncheon(b: &Batch, at: f64, x: f64, s: f64, f: f64) -> bool {
    if WEB_LOOK {
        return false;
    }
    const FROM: f64 = 3.3;
    const DARK: u32 = 0x43484c;
    let c = &*b.course;
    let dir = c.dir;
    // Up to the back of the glass front of the house.
    let to = js::min(9.5, js::max(7.4, js::abs(cross_section(c, UNCHEON[0], UNCHEON[1], at).1 - x) + 3.5));
    let box_ = |key: Mat, [u, w]: [f64; 2], [v, z]: [f64; 2], [low, high]: [f64; 2], color: u32| {
        b.box_(key, at + dir * (u + w) / 2., x + s * (v + z) / 2., f + (low + high) / 2., z - v, high - low, w - u, color);
    };
    let (l, r) = (-6., 6.5);
    box_(Mat::BASE, [l, r], [FROM, to], [-0.16, 0.], 0xa9a69f);
    for u in js::upto(l + 0.9, r, 0.9) {
        box_(Mat::BASE, [u - 0.006, u + 0.006], [FROM, to], [0., 0.003], 0x8b8983);
    }
    for v in js::upto(FROM + 0.9, to, 0.9) {
        box_(Mat::BASE, [l, r], [v - 0.006, v + 0.006], [0., 0.003], 0x8b8983);
    }
    box_(Mat::BASE, [l, r], [FROM, to], [2.6, 2.72], 0xd9d8d4);
    for u in [-4., 0.2, 4.4] {
        for v in js::upto(FROM + 1., to - 0.4, 1.6) {
            b.pole(Mat::LAMP, at + dir * u, x + s * v, f + 2.585, 0.09, 0.03, 0xf6f3e8);
        }
    }
    box_(Mat::BASE, [0.6, 1.8], [FROM + 1.8, FROM + 2.6], [2.55, 2.6], 0xc2c3c0);
    // The ticket machines stand before a white wall, the rest is glass.
    box_(Mat::BASE, [3.2, r], [FROM - 0.06, FROM + 0.06], [0., 2.6], 0xd6d6d1);
    let door = [-0.95, 1.1];
    for [u, w] in [[l, door[0]], [door[1], 3.2]] {
        box_(Mat::GLASS, [u, w], [FROM - 0.01, FROM + 0.01], [0.06, 2.6], PANE);
        box_(Mat::STEEL, [u, w], [FROM - 0.04, FROM + 0.04], [0., 0.06], DARK);
    }
    box_(Mat::GLASS, door, [FROM - 0.01, FROM + 0.01], [2.2, 2.6], PANE);
    for u in [l + 0.05, -4.3, -2.6, door[0], door[1], 3.15] {
        box_(Mat::STEEL, [u - 0.045, u + 0.045], [FROM - 0.06, FROM + 0.06], [0., 2.6], DARK);
    }
    box_(Mat::STEEL, [l, 3.2], [FROM - 0.05, FROM + 0.05], [2.13, 2.21], DARK);
    // The street doors, with the daylight behind them.
    box_(Mat::LIGHT, [l, r], [to - 0.04, to], [0., 2.6], 0xc4d4d6);
    for i in js::range_to(0., 5.) {
        let u = l + 0.05 + (r - l - 0.1) * i / 5.;
        box_(Mat::STEEL, [u - 0.06, u + 0.06], [to - 0.16, to - 0.04], [0., 2.6], DARK);
    }
    box_(Mat::STEEL, [l, r], [to - 0.14, to - 0.04], [2.13, 2.21], DARK);
    // Windows and a wooden bench on one side.
    box_(Mat::LIGHT, [r - 0.03, r], [FROM + 0.6, to - 0.4], [0.9, 2.4], 0xc4d4d6);
    for v in js::through(FROM + 0.6, to - 0.4, (to - FROM - 1.) / 3.) {
        box_(Mat::STEEL, [r - 0.07, r], [v - 0.04, v + 0.04], [0.9, 2.4], DARK);
    }
    box_(Mat::PAINT, [r - 0.62, r - 0.2], [FROM + 0.9, FROM + 3.1], [0.39, 0.46], WOOD);
    for v in [FROM + 1.2, FROM + 2.8] {
        box_(Mat::STEEL, [r - 0.56, r - 0.26], [v - 0.04, v + 0.04], [0., 0.39], 0x9da3a5);
    }
    // The office on the other: a window, a shelf with two vases and a steel door in the brick.
    box_(Mat::PAINT, [l, l + 0.04], [FROM + 0.5, FROM + 1.4], [1.05, 2.05], 0x3d4448);
    box_(Mat::PAINT, [l, l + 0.4], [FROM + 0.45, FROM + 1.7], [0.84, 0.89], WOOD);
    for v in [FROM + 0.75, FROM + 1.25] {
        b.pole(Mat::PAINT, at + dir * (l + 0.2), x + s * v, f + 1., 0.09, 0.22, 0xe3dfd2);
    }
    box_(Mat::STEEL, [l, l + 0.05], [FROM + 2.1, FROM + 3.1], [0., 2.15], 0xb4b9ba);
    box_(Mat::STEEL, [l + 0.05, l + 0.09], [FROM + 2.2, FROM + 2.23], [0.7, 1.5], 0xd8dcdc);
    box_(Mat::PAINT, [l, l + 0.4], [FROM + 3.2, FROM + 3.28], [2.1, 2.5], 0x2a2e36);
    for (v, color) in [(FROM + 3.5, 0x4f9cc4), (FROM + 3.95, 0xe8ebe8)] {
        if v + 0.4 < to - 0.2 {
            box_(Mat::PAINT, [l, l + 0.02], [v, v + 0.36], [1.2, 1.75], color);
        }
    }
    // Two rows of departures hang before the glass (33352).
    let board = print(b, "Uncheon departures", 640., 384., 1.05, |p| {
        rect(p, "#16191c", 0., 0., 640., 384.);
        for (y, name) in [(16., "임진강"), (200., "문산")] {
            rect(p, "#35a08c", 16., y, 200., 168.);
            write(p, name, 116., y + 58., 54., 180., "#fff", 700);
            write(p, "방면", 116., y + 118., 42., 180., "#fff", 500);
            for (i, color) in ["#e8a040", "#69c06a", "#e8a040"].into_iter().enumerate() {
                rect(p, color, 240. + 128. * i as f64, y + 36., 104., 18.);
            }
            rect(p, "#dfe5e8", 240., y + 116., 376., 8.);
        }
    });
    box_(Mat::RUBBER, [-2.75, -1.75], [FROM + 0.25, FROM + 0.35], [1.92, 2.54], 0x17191b);
    b.face(board, at - dir * 2.25, x + s * (FROM + 0.37), f + 2.23, 0.96, 0.576, s * HALF, WHITE, 0.);
    // From the middle gate through the door, along the way out of platform_access.rs.
    let line = [x + s * 2.5, x + s * (to - 0.3)];
    let line = [P(js::min(line[0], line[1]), f + 0.008), P(js::max(line[0], line[1]), f + 0.008)];
    let d = at + dir * 0.075;
    b.sweep(Mat::RIBS, d - 0.15, d + 0.15, &line, TACTILE_TINT, 0.3, 3.2);
    // The machine against the brick on the platform (36948).
    box_(Mat::STEEL, [7.1, 7.94], [-0.72, -0.06], [0., 1.96], 0xaeb3b5);
    b.face(top_up_front(b), at + dir * 7.52, x - s * 0.74, f + 0.98, 0.82, 1.9, -s * HALF, WHITE, 0.);
    true
}
/// The footprint of Uncheon station building.
pub(super) const UNCHEON: [f64; 2] = [-18392.8, -34849.2];

/// Imjingang: the middle of the long house is one room between the doors to the
/// square and those to the trains. The gates stand before the latter. False
/// where the house is to stay solid.
pub fn imjingang(s: &Site) -> bool {
    if WEB_LOOK {
        return false;
    }
    const SKIN: u32 = 0xc6c9c9;
    const FLOOR: f64 = 0.16;
    const TOP: f64 = 3.55;
    let b = s.b;
    let box_ = |key: Mat, [u, w]: [f64; 2], [v, z]: [f64; 2], [low, high]: [f64; 2], color: u32| {
        s.box_(key, (u + w) / 2., (v + z) / 2., (low + high) / 2., w - u, z - v, high - low, color);
    };
    let (l, r) = (-9., 12.);
    // The wings stay solid.
    box_(Mat::BASE, [-26., l], [-5.8, 5.8], [-0.7, 3.9], SKIN);
    box_(Mat::BASE, [r, 26.], [-5.8, 5.8], [-0.7, 3.9], SKIN);
    box_(Mat::BASE, [l, r], [-5.8, 5.8], [-0.7, FLOOR], 0xb3afa7);
    box_(Mat::BASE, [-3.3, 3.3], [5.8, 7.], [-0.7, FLOOR], 0xb3afa7);
    box_(Mat::BASE, [l, r], [-5.8, 5.8], [TOP, 3.9], 0xd3d6d6);
    for [u, w] in [[l, -3.32], [3.32, r]] {
        box_(Mat::BASE, [u, w], [5.5, 5.8], [FLOOR, TOP], SKIN);
    }
    for [u, w] in [[l, 3.], [11., r]] {
        box_(Mat::BASE, [u, w], [-5.8, -5.5], [FLOOR, TOP], SKIN);
    }
    box_(Mat::BASE, [3., 11.], [-5.8, -5.5], [2.95, TOP], SKIN);
    // Joints of the polished floor and of the steel panels (36950).
    for u in js::upto(l + 1.2, r, 1.2) {
        box_(Mat::BASE, [u - 0.006, u + 0.006], [-5.5, 5.5], [FLOOR, FLOOR + 0.003], 0x96938c);
    }
    for v in js::upto(-4.3, 5.5, 1.2) {
        box_(Mat::BASE, [l, r], [v - 0.006, v + 0.006], [FLOOR, FLOOR + 0.003], 0x96938c);
        box_(Mat::BASE, [r - 0.02, r], [v - 0.01, v + 0.01], [FLOOR, TOP], 0x7f8587);
    }
    for y in [1.2, 2.3] {
        box_(Mat::BASE, [r - 0.02, r], [-5.5, 5.5], [y - 0.01, y + 0.01], 0x7f8587);
    }
    for u in [-1.5, 3., 7.5] {
        for v in [-3.8, -0.6, 2.6] {
            box_(Mat::LAMP, [u - 0.6, u + 0.6], [v - 0.12, v + 0.12], [TOP - 0.03, TOP], 0xf6f3e8);
        }
    }
    // The white gate to the square with sliding doors standing open (34833, 36951).
    for o in [-3.8, 3.8] {
        box_(Mat::BASE, [o - 0.5, o + 0.5], [5.6, 7.], [-0.6, 4.], 0xdfe1e0);
    }
    box_(Mat::BASE, [-3.3, 3.3], [5.6, 7.], [3., 4.], 0xdfe1e0);
    box_(Mat::GLASS, [-3.3, 3.3], [7.01, 7.03], [2.24, 3.], PANE);
    for [u, w] in [[-3.3, -1.1], [1.1, 3.3]] {
        box_(Mat::GLASS, [u, w], [7.01, 7.03], [FLOOR, 2.2], PANE);
        box_(Mat::STEEL, [u, w], [6.98, 7.06], [FLOOR, FLOOR + 0.08], FRAME);
    }
    for u in [-3.25, -2.2, -1.1, 1.1, 2.2, 3.25] {
        box_(Mat::STEEL, [u - 0.045, u + 0.045], [6.97, 7.17], [FLOOR, 3.], FRAME);
    }
    box_(Mat::STEEL, [-3.3, 3.3], [6.97, 7.17], [2.16, 2.24], FRAME);
    // The doors to the trains, open between the two middle bars of the house (31412).
    for [u, w] in [[3., 6.2], [7.8, 11.]] {
        box_(Mat::GLASS, [u, w], [-5.85, -5.83], [FLOOR, 2.9], PANE);
    }
    box_(Mat::GLASS, [6.2, 7.8], [-5.85, -5.83], [2.24, 2.9], PANE);
    box_(Mat::STEEL, [3., 11.], [-5.89, -5.79], [2.16, 2.24], FRAME);
    // Tall windows to the square beside the gate (36949, 46841).
    for [u, w] in [[-8.6, -4.7], [4.8, 11.6]] {
        box_(Mat::LIGHT, [u, w], [5.46, 5.5], [0.95, 3.1], 0xc4d4d6);
        let n = js::round((w - u) / 1.3);
        for i in js::range_to(0., n) {
            let at = u + (w - u) * i / n;
            box_(Mat::STEEL, [at - 0.04, at + 0.04], [5.4, 5.5], [0.95, 3.1], FRAME);
        }
        box_(Mat::STEEL, [u, w], [5.4, 5.5], [2.2, 2.28], FRAME);
    }
    // Five gates in a row, the wide way in line with the doors (31412, 29545).
    for u in [4.6, 5.5, 6.4, 7.6, 8.5] {
        box_(Mat::STEEL, [u - 0.1, u + 0.1], [-3.9, -2.4], [FLOOR, FLOOR + 0.98], 0xb4b8ba);
        box_(Mat::PAINT, [u - 0.12, u + 0.12], [-3.92, -2.38], [FLOOR + 0.98, FLOOR + 1.03], 0x2c4a9a);
        for v in [-3.85, -2.45] {
            box_(Mat::PAINT, [u - 0.03, u + 0.03], [v - 0.03, v + 0.03], [FLOOR + 1.03, FLOOR + 1.4], 0x2c4a9a);
        }
        box_(Mat::PAINT, [u - 0.03, u + 0.03], [-3.88, -2.42], [FLOOR + 1.37, FLOOR + 1.43], 0x2c4a9a);
        box_(Mat::PAINT, [u - 0.06, u + 0.06], [-2.4, -2.37], [FLOOR + 0.35, FLOOR + 0.85], 0x22262b);
    }
    for y in [0.3, 0.7, 1.1] {
        for [u, w] in [[3., 4.5], [8.6, r]] {
            box_(Mat::STEEL, [u, w], [-3.17, -3.13], [FLOOR + y - 0.02, FLOOR + y + 0.02], 0xc6cbcc);
        }
    }
    for u in [3.75, 9.5, 10.4, 11.3] {
        box_(Mat::STEEL, [u - 0.02, u + 0.02], [-3.17, -3.13], [FLOOR, FLOOR + 1.12], 0xc6cbcc);
    }
    // Milky glass closes the side of the way to the trains (29545).
    box_(Mat::PAINT, [2.98, 3.02], [-5.5, -3.1], [FLOOR + 0.08, 2.6], 0xdfe6e6);
    for v in [-5.45, -4.3, -3.15] {
        box_(Mat::STEEL, [2.95, 3.05], [v - 0.04, v + 0.04], [FLOOR, 2.65], FRAME);
    }
    // The ticket office behind the barred window: a wooden counter under a blue head (34833).
    let face = -3.6;
    box_(Mat::BASE, [l, face], [-5.5, 1.5], [FLOOR, TOP], 0xdcdcd7);
    box_(Mat::LIGHT, [face, face + 0.03], [-4.2, 0.6], [FLOOR + 1.05, FLOOR + 2.1], 0xcfd6d2);
    box_(Mat::PAINT, [face, face + 0.36], [-4.4, 0.8], [FLOOR, FLOOR + 1.], WOOD);
    box_(Mat::PAINT, [face, face + 0.42], [-4.45, 0.85], [FLOOR + 1., FLOOR + 1.05], 0xd9cfbc);
    for v in [-4.2, -2.6, -1., 0.6] {
        box_(Mat::STEEL, [face, face + 0.07], [v - 0.035, v + 0.035], [FLOOR + 1.05, FLOOR + 2.1], FRAME);
    }
    box_(Mat::PAINT, [face, face + 0.1], [-4.4, 0.8], [FLOOR + 2.1, FLOOR + 2.5], 0x2357a5);
    // Seats by the window and two drink machines in the corner (29545, 36949).
    box_(Mat::PAINT, [5.2, 9.2], [4.6, 5.02], [FLOOR + 0.39, FLOOR + 0.46], WOOD);
    for u in [5.6, 7.2, 8.8] {
        box_(Mat::STEEL, [u - 0.04, u + 0.04], [4.66, 4.96], [FLOOR, FLOOR + 0.39], 0x9da3a5);
    }
    for (v, color) in [(3.9, 0xa9b0b3), (2.8, 0x8f979b)] {
        box_(Mat::PAINT, [r - 0.82, r - 0.02], [v - 0.5, v + 0.5], [FLOOR, FLOOR + 1.85], color);
        box_(Mat::LIGHT, [r - 0.84, r - 0.82], [v - 0.38, v + 0.38], [FLOOR + 0.85, FLOOR + 1.72], 0xdbe6ea);
        for i in 0..3 {
            let y = FLOOR + 0.92 + 0.28 * f64::from(i);
            for j in 0..6 {
                let q = v - 0.31 + 0.125 * f64::from(j);
                let tone = [0xc9574a, 0x4a7fb8, 0x5f9a72, 0xe2b04a][(i + j) as usize % 4];
                box_(Mat::PAINT, [r - 0.87, r - 0.84], [q - 0.035, q + 0.035], [y, y + 0.17], tone);
            }
        }
    }
    // The way across the hall: in from the square, then to the wide gate.
    for ([u, w], [v, z]) in [([-0.15, 0.15], [0.35, 6.8]), ([-0.15, 7.15], [0.05, 0.35]), ([6.85, 7.15], [-5.4, 0.05])] {
        box_(Mat::BASE, [u, w], [v, z], [FLOOR, FLOOR + 0.008], 0xd29a52);
    }
    // Machine at the end of the row, and the blue board over the gates (31412).
    box_(Mat::STEEL, [9.2, 10.04], [-3.05, -2.4], [FLOOR, FLOOR + 1.96], 0xaeb3b5);
    s.sign(top_up_front(b), 9.62, -2.38, FLOOR + 0.98, 0.82, 1.9);
    let board = print(b, "Imjingang gates", 1024., 128., 1.05, |p| {
        rect(p, "#24509a", 0., 0., 1024., 128.);
        write(p, "문산 방면", 260., 66., 60., 380., "#fff", 700);
        write(p, "전철 타는 곳", 730., 66., 60., 460., "#fff", 700);
    });
    box_(Mat::PAINT, [4.9, 8.9], [-3.2, -3.1], [2.6, 3.12], 0x24509a);
    s.sign(board, 6.9, -3.08, 2.86, 3.9, 0.4875);
    for u in [5.4, 8.4] {
        box_(Mat::STEEL, [u - 0.02, u + 0.02], [-3.17, -3.13], [3.12, TOP], 0x7f888b);
    }
    true
}
