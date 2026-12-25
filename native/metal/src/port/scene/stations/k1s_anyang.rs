//! Line 1 south of the river, from Anyang to Hwaseo: the foot of the walls, the
//! ceilings and what stands along the walls in the ticket halls, the hall over the
//! tracks of Geumjeong and the drink machines on the platforms. The walls of
//! k1n_survey.rs say where there is room in a common hall. Colours and kinds of
//! things are read off the photographs named at each piece. Where a piece stands
//! and how large it is are estimates. The words and pictures are our own.
use super::canopies::vendors;
use super::k1n_far::{case, desk};
use super::k1n_survey::Face::*;
use super::k1n_survey::{Room, Spot};
use super::landing::HEAD;
use super::line2_halls::Upper;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{DOOR_HEAD, Hall, MOUTH_WIDTH, door_span};
use crate::scene::geometry::*;
use crate::scene::platform_finish::{Wall, finish_materials};

fn ours(b: &Batch) -> bool {
    !WEB_LOOK && b.course.line.code.starts_with("K1")
}

// ---- Ticket halls ----

/// Clear height of the hall of Anyang, which stands under one high roof (19085,
/// 29738, 31692, 31693, 47138). It is held under the roof of the building.
pub fn high(line: &str, id: &str) -> Option<f64> {
    (!WEB_LOOK && line.starts_with("K1") && id == "P147").then_some(5.6)
}
/// Called when the common hall stands.
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if !ours(b) || upper.hall.windows.is_some() {
        return;
    }
    let build = match id {
        "P147" => anyang,
        "P148" => myeonghak,
        "P150" => gunpo,
        "P151" => dangjeong,
        "P152" => uiwang,
        "P153" => sungkyunkwan,
        "P154" => hwaseo,
        _ => return,
    };
    finish_materials(&b.kit);
    let hall = upper.hall;
    match id {
        "P147" => space_frame(b, hall, upper.top),
        "P148" => edges(b, hall, upper.top),
        "P152" => stripes(b, hall, upper.top),
        "P153" => discs(b, hall, upper.top),
        "P154" => ribs(b, hall, upper.top),
        _ => {}
    }
    build(&mut Room::new(b, upper));
}

/// Anyang.
fn anyang(room: &mut Room) {
    // High glass in a dark grid (31692, 31693, 47138), here above the boards.
    room.windows([3., 3.7], 0x4a5053);
    room.windows([3.76, 4.46], 0x4a5053);
    // 37778.
    room.adjuster(Left, -1.65);
    // Navy board by the panelled wall (37775).
    if let Some(s) = room.slot(Left, -8., 1.2) {
        s.doorway(0xb4babc, "화장실");
    }
    // Shops in dark grey frames (29738, 34947, 47138).
    if let Some(s) = room.slot(Left, 14.2, 3.6) {
        s.shop(3.6, "#3a3e42", "편의점", 0x3f4447);
    }
    // 37777.
    if let Some(s) = room.slot(Right, 1.9, 2.2) {
        desk(room.b, &s, "표 사는 곳", 0xb5dbe8);
    }
    // The dark grey case (34948, 37776).
    room.vending(Right, 4., &[0x55595d]);
    // White doors (34949).
    if let Some(s) = room.slot(End, -1.2, 1.8) {
        s.lockers(0xe6e8e8);
    }
}
/// Myeonghak.
fn myeonghak(room: &mut Room) {
    // 31688, 31689, 37764, 37765, 37769, 37770.
    room.windows([2.25, 2.8], 0x33383c);
    // 37769.
    room.adjuster(Left, -1.65);
    // 37766.
    if let Some(s) = room.slot(Left, 1.6, 0.5) {
        s.phone(0., 0x4a4e52);
    }
    // 34943.
    if let Some(s) = room.slot(Left, 14.2, 3.6) {
        s.shop(3.6, "#33373a", "편의점", 0x33373a);
    }
    // Two grey machines (37765, 37770) and the steel door in cream panels (37767).
    room.vending(Right, 2.05, &[0xaeb4b7, 0xaeb4b7]);
    if let Some(s) = room.slot(Right, 4., 1.2) {
        s.doorway(0xd9d2bf, "역무실");
    }
    // 33504.
    if let Some(s) = room.slot(End, 0., 0.9) {
        s.timetable("#4fae5a");
    }
}
/// Gunpo.
fn gunpo(room: &mut Room) {
    // The machine for fares and the white doors beside it (38226).
    room.adjuster(Left, -1.65);
    if let Some(s) = room.slot(Left, 1.6, 0.84) {
        s.cabinet(0xe6e8e8, "#24509a", "물품 보관함");
    }
    // Frosted glass under a navy board (38225).
    if let Some(s) = room.slot(Left, -8., 1.2) {
        s.doorway(0xb9c8c4, "화장실");
    }
    // 29878, 31893.
    if let Some(s) = room.slot(Left, 14.2, 3.6) {
        s.shop(3.6, "#4a4e52", "편의점", 0x8d9294);
    }
    // Three sheets in a case beside the steel door (38224).
    if let Some(s) = room.slot(Right, 1.9, 1.6) {
        case(room.b, &s, 0x9aa0a3, 3);
    }
    if let Some(s) = room.slot(Right, 4., 1.2) {
        s.doorway(0xb4babc, "역무실");
    }
}
/// Dangjeong.
fn dangjeong(room: &mut Room) {
    // 31891, 38218.
    room.windows([2.25, 2.85], 0x5f7f7c);
    // 38219.
    room.adjuster(Left, -1.65);
    // 35036.
    if let Some(s) = room.slot(Left, 1.6, 0.9) {
        s.timetable("#4fae5a");
    }
    // 35036, 38219.
    if let Some(s) = room.slot(Left, 14.2, 3.6) {
        s.shop(3.6, "#33373a", "편의점", 0x33373a);
    }
    // Two machines (38218) and the black door (38216).
    room.vending(Right, 2.05, &[0xb4b9bc, 0xc9cdce]);
    if let Some(s) = room.slot(Right, 4., 1.2) {
        s.doorway(0x2c3033, "역무실");
    }
    // 38220, 38218.
    if let Some(s) = room.slot(End, -1.1, 1.6) {
        case(room.b, &s, 0x9aa0a3, 3);
    }
    if let Some(s) = room.slot(End, 1.1, 1.9) {
        s.bench(1.8);
    }
}
/// Uiwang.
fn uiwang(room: &mut Room) {
    // 25874, 29873, 31885, 31886, 38209.
    room.windows([2.25, 2.85], 0x2c3a40);
    // 38209.
    room.adjuster(Left, -1.65);
    // White under a navy head (38205).
    if let Some(s) = room.slot(Left, 1.6, 0.84) {
        s.cabinet(0xe6e8e8, "#24509a", "무인 민원발급기");
    }
    // 35034.
    if let Some(s) = room.slot(Left, 14.2, 3.6) {
        s.shop(3.6, "#4a5458", "편의점", 0x8d9294);
    }
    // Three telephones over a blue shelf (38206).
    if let Some(s) = room.slot(Right, 1.9, 1.6) {
        for u in [-0.5, 0., 0.5] {
            s.phone(u, 0x8a9195);
        }
        s.block(Mat::PAINT, [0., 0.98, 0.], [1.5, 0.08, 0.3], 0x2f6fb8);
    }
    // The pale blue door (38208).
    if let Some(s) = room.slot(Right, 4., 1.2) {
        s.doorway(0xb5cfdc, "역무실");
    }
    // 33593.
    if let Some(s) = room.slot(End, 0., 0.9) {
        s.timetable("#4fae5a");
    }
}
/// Sungkyunkwan Univ.
fn sungkyunkwan(room: &mut Room) {
    // 38200.
    room.adjuster(Left, -1.65);
    // 35032. The short hall has no wall this long but the one at its end.
    if let Some(s) = room.slot(End, -2., 3.6) {
        s.shop(3.6, "#3a3e42", "편의점", 0x33373a);
    }
    // A pale machine and a grey one (38197), the steel door of the office (38198).
    room.vending(Right, 2.05, &[0xd9dcdc, 0x8d9396]);
    if let Some(s) = room.slot(Right, 4., 1.2) {
        s.doorway(0xb4babc, "역무실");
    }
    // The plan on a steel stand (35032, 38196).
    if let Some(s) = room.slot(End, 2., 0.7) {
        s.touch_plan();
    }
}
/// Hwaseo.
fn hwaseo(room: &mut Room) {
    // Dark frames on both sides (18588, 46461).
    room.windows([2.1, 2.8], 0x2c3a3c);
    // The shop at the far end (46461).
    if let Some(s) = room.slot(End, 0., 2.8) {
        s.shop(2.8, "#b5382e", "편의점", 0xe6e8e8);
    }
}

// ---- Ceilings ----

/// Anyang: white tubes in two layers with slanting webs between them (19085,
/// 29738, 31692, 33507, 47138). The lamps hang between the tubes of the upper one.
fn space_frame(b: &Batch, hall: &Hall, top: f64) {
    const PITCH: f64 = 3.;
    const WHITE_TUBE: u32 = 0xdfe2e2;
    let &Hall { a, z, gate, left, right, .. } = hall;
    let (up, low) = (top - 0.16, top - 0.96);
    // Rows of lamps are 3 m apart from the gates.
    let first = gate - js::floor((gate - a - 1.7) / PITCH) * PITCH - PITCH / 2.;
    let rows: Vec<f64> = js::upto(first, z - 0.3, PITCH).collect();
    let n = js::max(3., js::round((right - left) / PITCH));
    let step = (right - left) / n;
    let across: Vec<f64> = js::range(0., n).map(|i| left + (i + 0.5) * step).collect();
    let rod = |p: [f64; 3], q: [f64; 3], r: f64| {
        let [p, q] = [p, q].map(|[d, x, y]| b.coord(d, x, y));
        b.rod(Mat::PAINT, p, q, r, WHITE_TUBE, 2. * r);
    };
    for &d in &rows {
        rod([d, left + 0.05, low], [d, right - 0.05, low], 0.05);
        for &x in &across {
            for o in [-1., 1.] {
                rod([d, x, low], [d, x + o * step / 2., up], 0.03);
                let end = d + o * PITCH / 2.;
                if end > a + 0.1 && end < z - 0.1 {
                    rod([d, x, low], [end, x, up], 0.03);
                }
            }
        }
    }
    if let (Some(&d0), Some(&d1)) = (rows.first(), rows.last()) {
        for &x in &across {
            rod([d0, x, low], [d1, x, low], 0.05);
        }
    }
}
/// A flat stripe just under the ceiling.
fn stripe(b: &Batch, top: f64, [u, v]: [f64; 2], [l, r]: [f64; 2], color: u32) {
    b.sweep(Mat::PAINT, u, v, &[P(l, top - 0.006), P(r, top - 0.006)], color, 1., 3.2);
}
/// Myeonghak: blue along both edges of the ceiling (29735, 31689, 37764).
fn edges(b: &Batch, hall: &Hall, top: f64) {
    let &Hall { a, z, left, right, .. } = hall;
    for at in [[left, left + 0.45], [right - 0.45, right]] {
        stripe(b, top, [a, z], at, 0x3f78b4);
    }
}
/// Uiwang: blue and pink panels run across between the lamps (29873, 31885, 35033,
/// 38204). Their order is an estimate.
fn stripes(b: &Batch, hall: &Hall, top: f64) {
    let &Hall { a, z, gate, left, right, .. } = hall;
    let first = gate - js::floor((gate - a - 1.) / 6.) * 6.;
    for d in js::upto(first, z - 2.8, 6.) {
        stripe(b, top, [d + 0.5, d + 1.1], [left, right], 0x5f8fc4);
        stripe(b, top, [d + 1.1, d + 2.3], [left, right], 0xd9a28f);
    }
}
/// Sungkyunkwan Univ.: white discs hang outside the gates (29870).
fn discs(b: &Batch, hall: &Hall, top: f64) {
    let &Hall { z, gate, left, right, .. } = hall;
    let mid = (left + right) / 2.;
    for d in [gate + 4.5, gate + 10.5].into_iter().filter(|d| d + 2.6 < z) {
        for o in [-1.7, 1.7] {
            b.pole(Mat::PAINT, d, mid + o, top - 0.14, 0.85, 0.05, 0xf2f2ee);
            b.pole(Mat::STEEL, d, mid + o, top - 0.06, 0.02, 0.12, 0xb4b9bb);
        }
    }
}
/// Hwaseo: dark ribs across the ceiling (18588, 46461). The barrel of the real
/// passage does not fit under the roof here, so they are flat.
fn ribs(b: &Batch, hall: &Hall, top: f64) {
    let &Hall { a, z, left, right, .. } = hall;
    for d in js::upto(a + 0.8, z - 0.4, 1.5) {
        b.box_(Mat::PAINT, d, (left + right) / 2., top - 0.02, right - left, 0.04, 0.12, 0x2c3436);
    }
}

// ---- Walls ----

/// The foot of the walls. `runs` are the stretches of the left and the right wall
/// beside shops and passages.
pub fn walls(b: &Batch, id: &str, hall: &Hall, runs: &[Vec<[f64; 2]>; 2]) {
    if !ours(b) || !matches!(id, "P152" | "P153") {
        return;
    }
    finish_materials(&b.kit);
    let &Hall { z, gate, .. } = hall;
    if id == "P152" {
        // Square grey green tiles under a pale edge (29873, 31886, 38207, 38208, 38209).
        let tiles = (Wall::Square.material(), Wall::Square.pitch());
        sides(b, hall, runs, tiles, [0.13, 1.24], 0.008, 0xa9bcae);
        far_end(b, hall, tiles, [0.13, 1.24], z - 0.008, 0xa9bcae);
        near_end(b, hall, tiles, [0.13, 1.24], 0xa9bcae);
    } else {
        // White inside the gates, brown boards outside them (31882, 38198, 38199;
        // 29870, 35032, 38197).
        let plain = (Wall::Panel.material(), Wall::Panel.pitch());
        let inner = [0, 1].map(|i| runs[i].iter().map(|&[u, v]| [u, js::min(v, gate - 0.8)]).collect::<Vec<_>>());
        let high = hall.high.unwrap_or(crate::scene::concourse::ROOM);
        sides(b, hall, &inner, plain, [0.13, high], 0.006, 0xe2e2dd);
        near_end(b, hall, plain, [0.13, high], 0xe2e2dd);
    }
}
/// A course along both sides between two heights, `out` before the walls.
fn sides(b: &Batch, hall: &Hall, runs: &[Vec<[f64; 2]>; 2], (key, pitch): (Mat, f64), [low, high]: [f64; 2], out: f64, color: u32) {
    let &Hall { y, left, right, .. } = hall;
    for (i, (x, s)) in [(left, 1.), (right, -1.)].into_iter().enumerate() {
        for &[from, to] in runs[i].iter().filter(|[from, to]| to - from > 0.3) {
            b.sweep(key, from, to, &[P(x + s * out, y + low), P(x + s * out, y + high)], color, pitch, 3.2);
        }
    }
}
/// The same between the ways out.
fn far_end(b: &Batch, hall: &Hall, tiles: (Mat, f64), heights: [f64; 2], d: f64, color: u32) {
    let &Hall { left, right, mouths: [m, n], .. } = hall;
    let half = MOUTH_WIDTH / 2.;
    let (m, n) = (js::min(m, n), js::max(m, n));
    for across in [[left, m - half], [m + half, n - half], [n + half, right]] {
        sheet(b, hall.y, d, across, heights, tiles, color);
    }
}
/// The same round the doors to the platforms.
fn near_end(b: &Batch, hall: &Hall, tiles: (Mat, f64), [low, high]: [f64; 2], color: u32) {
    if !hall.doors {
        return;
    }
    let mut doors: Vec<[f64; 2]> = hall.flights.iter().map(door_span).collect();
    js::sort_by(&mut doors, |p, q| p[0] - q[0]);
    let d = hall.a + 0.008;
    let mut from = hall.left;
    for [l, r] in doors.into_iter().chain([[hall.right; 2]]) {
        sheet(b, hall.y, d, [from, l], [low, high], tiles, color);
        if high > DOOR_HEAD {
            sheet(b, hall.y, d, [l, r], [DOOR_HEAD, high], tiles, color);
        }
        from = r;
    }
}
fn sheet(b: &Batch, y: f64, d: f64, [l, r]: [f64; 2], [low, high]: [f64; 2], (key, pitch): (Mat, f64), color: u32) {
    if r - l > 0.02 {
        let at = |x: f64, h: f64| b.coord(d, x, y + h);
        b.quad(key, at(l, low), at(l, high), at(r, high), at(r, low), color, pitch);
    }
}

// ---- Geumjeong ----

/// The hall over the tracks with the brick front. `d` and `x` are its middle, `r`
/// half its length and `wide` its width inside, `y` its floor. The doors to the
/// platforms are in the walls across the line, so everything keeps to the others.
pub fn geumjeong(b: &Batch, [d, x, y]: [f64; 3], r: f64, wide: f64) {
    if WEB_LOOK {
        return;
    }
    finish_materials(&b.kit);
    let half = wide / 2.;
    // Single black slabs far apart in grey stone (24119, 30015, 32090, 38638, 48997,
    // 48999..49002).
    for (i, at) in js::upto(d - r + 3., d + r - 3., 1.8).enumerate() {
        for u in js::upto(x - half + 1.2 + (i * 5 % 8) as f64 * 0.6, x + half - 1.8, 4.8) {
            b.sweep(Mat::BASE, at, at + 0.6, &[P(u, y + 0.006), P(u + 1.2, y + 0.006)], 0x35373a, 1., 3.2);
        }
    }
    // Upright tiles of a pale brown over a black foot (24119, 38637, 38638, 38640,
    // 49000..49002).
    let (tiles, pitch) = (Wall::Upright.material(), Wall::Upright.pitch());
    for (at, s) in [(x - half, 1.), (x + half, -1.)] {
        b.sweep(tiles, d - r + 0.15, d + r - 0.15, &[P(at, y), P(at, y + HEAD - 0.05)], 0xb7a189, pitch, 3.2);
        b.sweep(Mat::BASE, d - r + 0.15, d + r - 0.15, &[P(at + s * 0.012, y), P(at + s * 0.012, y + 0.13)], 0x2a2829, 1., 3.2);
    }
    let left = |at: f64| Spot { b, y, face: Left, at: d + at, line: x - half };
    let right = |at: f64| Spot { b, y, face: Right, at: d + at, line: x + half };
    // The machine for fares by the lit sheet (38639, 49001).
    left(-7.4).adjuster();
    left(-6.2).timetable("#4a9fd0");
    // Thick benches (28284, 49001).
    for at in [-3.4, 3.4] {
        left(at).bench(1.8);
    }
    // The glass door of the office (38636).
    left(7.4).doorway(0xa3aaad, "역무실");
    // Warm lights behind glass (30015, 32090, 49000) and the way to the toilets (38637).
    right(-4.).shop(3.6, "#4a3a32", "커피 · 빵", 0x3a3e42);
    right(4.6).doorway(0xb4babc, "화장실");
    right(7.4).cabinet(0xe6e8e8, "#24509a", "충전 보관함");
}

// ---- Platforms ----

/// Two machines in one case on a platform, `[d, x, f]` at the middle of its foot,
/// facing side `s`. Anyang in white with an orange stripe (37780), Myeonghak in grey
/// (37772), Dangjeong with a yellow one (38222, 33596), Uiwang in a red case (29874,
/// 38211).
pub fn drinks(b: &Batch, id: &str, [d, x, f]: [f64; 3], s: f64) -> bool {
    if !ours(b) {
        return false;
    }
    let (frame, end, wide, paint) = match id {
        "P147" => (0xc9cdce, 0xdb7434, 0.14, [0xdfe2e2, 0xc3c8ca]),
        "P148" => (0x9aa0a4, 0x9aa0a4, 0., [0xb4b9bc, 0xa6acaf]),
        "P151" => (0x9aa0a4, 0x9aa0a4, 0., [0xb4b9bc, 0xdcb93c]),
        "P152" => (0xb23a30, 0xb23a30, 0., [0xc3c8ca, 0xb23a30]),
        _ => return false,
    };
    vendors(b, d, x, f, s, &paint, false);
    b.box_(Mat::PAINT, d, x, f + 1.95, 0.86, 0.16, 2.72, frame);
    b.box_(Mat::PAINT, d, x - s * 0.41, f + 0.95, 0.04, 1.84, 2.48, frame);
    for k in [-1., 1.] {
        b.box_(Mat::PAINT, d + k * 1.3, x, f + 0.935, 0.86, 1.87, 0.12, frame);
        if wide > 0. {
            b.box_(Mat::PAINT, d + k * 1.364, x, f + 0.95, wide, 1.8, 0.012, end);
        }
    }
    true
}
