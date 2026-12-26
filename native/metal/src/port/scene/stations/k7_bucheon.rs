//! Line 7 from Cheonwang to Bucheon City Hall: parts found by comparing the
//! stations with their photographs. Numbers are photographs in the ledger.
//! Pieces along the walls of a hall are placed by `Room` in k7_survey.rs.
//! Places and sizes are estimates, words are our own.
use super::exit_form::{Site, TINTED};
use super::hall_crown::{Crown, crown_oval};
use super::hall_fittings::print;
use super::hall_garden::planting;
use super::k7_east::certificates;
use super::k7_river::booth_pillar;
use super::k7_south::{board, over};
use super::k7_survey::{Face::*, Room, Spot, both};
use super::line2_halls::Upper;
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{MOUTH_WIDTH, rect, write};
use crate::scene::exit_shape::panes;
use crate::scene::geometry::*;
use crate::scene::subway_entrances::Entrance;

/// Called when the common hall stands.
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if WEB_LOOK || b.course.line.code != "K7" || upper.hall.windows.is_some() {
        return;
    }
    // 25223, 36131, 31085, 42146, 37116.
    if matches!(id, "751" | "752" | "753" | "754" | "755") {
        booth_pillar(b, upper.hall);
    }
    match id {
        "752" => {
            let mut room = Room::new(b, upper);
            bed(&mut room, upper, Bed::Neon);
            // 36125.
            if let Some(s) = room.slot(Left, -8.5, 1.4) {
                city_screen(&s);
            }
            // 36132.
            if let Some(s) = room.slot(Left, -10., 0.8) {
                s.adjuster();
            }
            // 36128.
            if let Some(s) = room.slot(Right, -8.5, 0.9) {
                photo_kiosk(&s);
            }
        }
        "753" => {
            let mut room = Room::new(b, upper);
            bed(&mut room, upper, Bed::Rocks);
            // 36331.
            if let Some(s) = room.slot(Left, -8.5, 0.8) {
                s.adjuster();
            }
            // 36333.
            if let Some(s) = room.slot(Left, -10.5, 2.7) {
                notices(&s);
            }
            // 36330.
            if let Some(s) = room.slot(Right, -8.5, 0.9) {
                photo_kiosk(&s);
            }
        }
        "754" => {
            bed(&mut Room::new(b, upper), upper, Bed::Lamps);
            pink_ring(b, upper);
        }
        "755" => {
            let mut room = Room::new(b, upper);
            // 37112.
            if let Some(s) = room.slot(Left, -8.5, 1.4) {
                certificates(&s);
            }
            // 53936, 53937.
            if let Some(s) = room.slot(Left, -10.5, 2.7) {
                notices(&s);
            }
            // 37119.
            if let Some(s) = room.slot(Right, -8.5, 0.8) {
                s.adjuster();
            }
            // 37115.
            if let Some(s) = room.slot(Right, -10., 1.4) {
                city_screen(&s);
            }
        }
        _ => {}
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Bed {
    /// Bucheon Stadium: green pillars and coloured tubes on gravel (36126).
    Neon,
    /// Chunui: rocks, shrubs and small lights (36323, 41967).
    Rocks,
    /// Sinjung-dong: shrubs under hanging lamps (42153).
    Lamps,
}
/// A bed behind a granite kerb beyond the network map. It keeps clear of the
/// columns and the way out.
fn bed(room: &mut Room, upper: &Upper, kind: Bed) {
    const WIDE: f64 = 4.2;
    const DEEP: f64 = 0.95;
    const HIGH: f64 = 0.42;
    let hall = upper.hall;
    let Some(s) = room.slot(Left, 14.2, WIDE) else { return };
    let [d, _] = s.place(0., 0.);
    let clear = |reach: f64| {
        let line = hall.left + reach;
        let way = hall.mouths[0] - MOUTH_WIDTH / 2. > line + 0.1 || d + WIDE / 2. + 3. < hall.z;
        way && upper.posts.iter().all(|p| js::abs(p[0] - d) > WIDE / 2. + p[2] + 0.1 || p[1] - p[2] > line + 0.1)
    };
    if !clear(DEEP) {
        return;
    }
    let b = s.b;
    s.block(Mat::BASE, [0., HIGH / 2., 0.], [WIDE, HIGH, DEEP], 0xb3b0aa);
    let soil = if kind == Bed::Lamps { 0x4b4136 } else { 0x8f918f };
    s.block(Mat::BASE, [0., HIGH + 0.004, 0.02], [WIDE - 0.36, 0.012, DEEP - 0.22], soil);
    let spot = |u: f64, out: f64, h: f64| {
        let [d, x] = s.place(u, out);
        b.coord(d, x, s.y + h)
    };
    let shrubs = |count: u32, tall: f64, from: f64, long: f64| {
        planting(b, 740. + f64::from(count), count, tall, 0., |along, deep| spot(from + along * long, 0.62 - 0.4 * deep, HIGH));
    };
    match kind {
        Bed::Neon => {
            for i in 0..6 {
                let (u, high) = (-1.75 + f64::from(i) * 0.42, 1.15 + f64::from(i) * 0.1);
                s.block(Mat::PAINT, [u, HIGH + high / 2., 0.5], [0.22, high, 0.22], 0x14614a);
            }
            for (u, high, color) in [(0.8, 1.05, 0xb8cc3a), (1.1, 1.5, 0xe6ec6a), (1.42, 0.95, 0x46c05a), (1.72, 1.1, 0xd873d0)] {
                s.block(Mat::LAMP, [u, HIGH + high / 2., 0.34], [0.07, high, 0.07], color);
            }
        }
        Bed::Rocks => {
            for (u, out, r, high) in [(1.5, 0.36, 0.26, 1.05), (1.16, 0.4, 0.22, 0.7), (1.78, 0.42, 0.18, 0.55), (0.3, 0.55, 0.13, 0.22)] {
                let [d, x] = s.place(u, out);
                b.octagon(Mat::BASE, d, x, s.y + HIGH + high / 2., r, high, 0x4d4a47);
            }
            shrubs(9, 0.95, -1.75, 2.5);
            for (u, color) in [(-1.3, 0x7f6be0), (-0.5, 0x5a86e8), (0.62, 0xb06be0)] {
                s.block(Mat::LAMP, [u, HIGH + 0.3, 0.7], [0.05, 0.6, 0.05], color);
            }
        }
        Bed::Lamps => {
            shrubs(15, 0.95, -1.75, 3.5);
            let top = upper.top - s.y;
            for u in [-1.3, 0., 1.3] {
                let [d, x] = s.place(u, 0.5);
                b.rod(Mat::RUBBER, spot(u, 0.5, 2.3), spot(u, 0.5, top), 0.012, 0x26282a, 0.);
                b.pole(Mat::PAINT, d, x, s.y + 2.26, 0.07, 0.12, 0x2b2d30);
                b.pole(Mat::PAINT, d, x, s.y + 2.14, 0.15, 0.13, 0x2b2d30);
                b.pole(Mat::LAMP, d, x, s.y + 2.065, 0.11, 0.02, 0xfff1d6);
            }
        }
    }
    // Seats of steel before the kerb.
    if kind != Bed::Lamps && clear(DEEP + 0.5) {
        for u in [-1.1, 1.1] {
            s.block(Mat::STEEL, [u, 0.43, DEEP + 0.06], [1.5, 0.05, 0.36], 0x8f9698);
            for side in [-0.7, 0.7] {
                s.block(Mat::STEEL, [u + side, 0.2, DEEP + 0.06], [0.05, 0.4, 0.36], 0xb4b9bb);
            }
        }
    }
}
/// A thick pink rim round the oval in the ceiling (42145, 42147, 42148).
fn pink_ring(b: &Batch, upper: &Upper) {
    const PARTS: u32 = 40;
    let hall = upper.hall;
    if hall.tall.is_some() {
        return;
    }
    let o = crown_oval(Crown::Well, hall.gate, hall.z, hall.left, hall.right);
    let at = |i: u32| {
        let t = PI * 2. * f64::from(i) / f64::from(PARTS);
        b.coord(o.d + js::cos(t) * (o.rd + 0.08), o.x + js::sin(t) * (o.rx + 0.08), upper.top - 0.04)
    };
    for i in 0..PARTS {
        b.rod(Mat::PAINT, at(i), at(i + 1), 0.2, 0xd8b0b2, 0.);
    }
}
/// The blue stand of the city with a wide screen (36125, 37115).
fn city_screen(s: &Spot) {
    let title = print(s.b, "Bucheon city screen", 384., 128., 1.05, |p| {
        rect(p, "#1f4fb4", 0., 0., 384., 128.);
        write(p, "부천시", 192., 66., 76., 350., "#fff", 700);
    });
    s.block(Mat::PAINT, [0., 0.04, 0.05], [1., 0.08, 0.6], 0x1f4fb4);
    s.block(Mat::PAINT, [0., 0.6, 0.26], [0.52, 1.1, 0.16], 0x1f4fb4);
    s.block(Mat::PAINT, [0., 1.52, 0.24], [1.3, 0.8, 0.14], 0x1f4fb4);
    s.block(Mat::LIGHT, [0., 1.52, 0.38], [1.16, 0.66, 0.006], 0x9cc3a4);
    s.face(title, [0., 0.72, 0.426], [0.42, 0.14]);
}
/// Grey and pink machine that prints pictures at once (36128, 36330).
pub(super) fn photo_kiosk(s: &Spot) {
    s.block(Mat::PAINT, [0., 0.8, 0.02], [0.78, 1.6, 0.56], 0x5c6266);
    s.block(Mat::PAINT, [0., 0.38, 0.58], [0.74, 0.7, 0.02], 0xcf3f8c);
    s.block(Mat::PAINT, [0., 0.86, 0.58], [0.74, 0.24, 0.05], 0xe9e6e8);
    s.block(Mat::RUBBER, [0., 1.26, 0.58], [0.74, 0.5, 0.014], 0x202428);
    s.block(Mat::LIGHT, [-0.12, 1.28, 0.594], [0.4, 0.32, 0.004], 0xcfdde2);
    s.block(Mat::LIGHT, [0., 1.66, 0.1], [0.7, 0.12, 0.44], 0xcf3f8c);
}
/// Two notice boards under black heads with rounded corners (36333, 53936).
pub(super) fn notices(s: &Spot) {
    for (u, words) in [(-0.66, "일반 게시판"), (0.66, "지하철 소식")] {
        let title = print(s.b, &format!("Bucheon notices {words}"), 768., 144., 1.05, |p| {
            rect(p, "#1b1b20", 0., 0., 768., 144.);
            write(p, words, 384., 74., 78., 700., "#fff", 700);
        });
        s.block(Mat::PAINT, [u, 2.02, 0.], [1.28, 0.24, 0.05], 0x1b1b20);
        s.face(title, [u, 2.02, 0.056], [1.26, 0.236]);
        for (side, color) in [(-0.32, 0x9cc653), (0.32, 0xe9e2c4)] {
            s.block(Mat::STEEL, [u + side, 1.44, 0.], [0.62, 0.88, 0.04], 0xa9aeb0);
            s.block(Mat::PAINT, [u + side, 1.44, 0.04], [0.56, 0.82, 0.004], 0xeceeec);
            s.block(Mat::PAINT, [u + side, 1.46, 0.044], [0.42, 0.62, 0.003], color);
        }
    }
}

/// Tiles of the stairs: brick at Kkachiul (25027, 28247), pink granite at
/// Bucheon City Hall (31476).
pub fn lining(station: &str, exit: &str) -> Option<u32> {
    if WEB_LOOK {
        return None;
    }
    match (station, exit) {
        ("까치울", "1" | "2") => Some(0x9c654c),
        ("부천시청", "1") => Some(0xcbb39f),
        _ => None,
    }
}

/// Exits with a roof of this file.
pub fn own_roof(station: &str, exit: &str) -> bool {
    !WEB_LOOK
        && match station {
            "춘의" | "신중동" | "부천시청" => true,
            "부천종합운동장" => matches!(exit, "1" | "2" | "3"),
            "천왕" => matches!(exit, "1" | "3"),
            _ => false,
        }
}
pub fn roof(b: &Batch, e: &Entrance, s: &Site) {
    match (e.station, e.exit) {
        ("천왕", "3") => gable(b, e, s),
        ("부천종합운동장", "3") => house(b, e, s),
        _ => metal_brow(b, e, s),
    }
}

/// A deep metal brow on two piers that widen upwards, a glass box behind it and
/// granite walls that run on beside the steps. Bucheon Stadium (6642, 29259,
/// 44384), Chunui (5705 to 5708, 29316, 41972, 41975, 41979, 41982),
/// Sinjung-dong (24474, 42125, 42128, 42129), Bucheon City Hall (4496, 19006,
/// 47075). Exit 1 of Cheonwang has the same in brown without the walls (28413).
pub(super) fn metal_brow(b: &Batch, e: &Entrance, s: &Site) {
    const LOW: f64 = 2.72;
    const HIGH: f64 = 3.08;
    const WALL: f64 = 1.02;
    const POST: u32 = 0xb4bcb9;
    let (point, block) = (s.point, s.block);
    let (w, l) = (e.width, e.length);
    let (front, back) = (-l / 2., l / 2.);
    let edge = w / 2. - 0.13;
    let brown = e.station == "천왕";
    let skin = match e.station {
        "천왕" => 0x8a7b70,
        "춘의" => 0x8b9096,
        "신중동" => 0x978f8a,
        "상동" => 0xa99e94,
        "부천종합운동장" if e.exit == "2" => 0xd6d8d7,
        _ => 0xa6a8a7,
    };
    let granite = if brown { 0x6d6660 } else { 0xb1afaa };
    let (lo, hi) = (-w / 2. - over(e, 0, 0.32), w / 2. + over(e, 1, 0.32));
    let tip = front - js::max(0.2, js::min(1., e.apron[2] - 0.3));
    let behind = front + 0.8;
    let (mid, wide) = ((lo + hi) / 2., hi - lo);
    block(Mat::PAINT, mid, (LOW + HIGH) / 2., (tip + behind) / 2., wide, HIGH - LOW, behind - tip, skin);
    for u in [-w * 0.26, w * 0.26] {
        block(Mat::LAMP, u, LOW - 0.012, front - 0.05, 0.2, 0.02, 0.2, 0xf4f6f2);
    }
    let out = if brown { 0. } else { js::max(0., js::min(0.9, e.apron[2] - 0.3)) };
    for side in [-1., 1.] {
        let (near, far) = (side * (edge - 0.2), side * (edge + 0.12));
        // The front of a pier leans out, its back is upright.
        let foot = front + 0.24;
        let head = if brown { foot } else { front };
        let rear = front + 0.72;
        let at = |u: f64, top: bool, v: f64| point(u, if top { LOW } else { WALL }, v);
        both(b, Mat::PAINT, [at(near, false, foot), at(far, false, foot), at(far, true, head), at(near, true, head)], skin);
        both(b, Mat::PAINT, [at(near, false, rear), at(far, false, rear), at(far, true, rear), at(near, true, rear)], skin);
        for u in [near, far] {
            both(b, Mat::PAINT, [at(u, false, foot), at(u, false, rear), at(u, true, rear), at(u, true, head)], skin);
        }
        block(Mat::BASE, side * edge, WALL / 2., 0., 0.22, WALL, l - 0.04, granite);
        block(Mat::BASE, side * (edge - 0.04), WALL / 2., front + 0.48, 0.34, WALL + 0.01, 0.56, granite);
        if out > 0.05 {
            block(Mat::BASE, side * (edge - 0.03), 0., front - out / 2. + 0.2, 0.32, 1.7, out + 0.02, granite);
        }
        panes(b, s, side * edge, behind, back - 0.05, &|_| LOW, POST);
        block(Mat::STEEL, side * edge, LOW + 0.06, (behind + back) / 2., 0.1, 0.12, back - behind, POST);
    }
    let bays = js::max(2., js::round((back - behind) / 0.9));
    for i in js::range(0., bays + 1.) {
        let v = behind + (back - 0.04 - behind) * i / bays;
        block(Mat::STEEL, 0., LOW + 0.05, v, w - 0.3, 0.1, 0.06, POST);
    }
    both(b, TINTED, [point(-w / 2., LOW + 0.14, behind), point(w / 2., LOW + 0.14, behind), point(w / 2., LOW + 0.14, back), point(-w / 2., LOW + 0.14, back)], 0xb7d0c6);
    let v = back - 0.06;
    both(b, Mat::GLASS, [point(-edge, WALL, v), point(edge, WALL, v), point(edge, LOW, v), point(-edge, LOW, v)], 0xa9c4c4);
}

/// Exit 3 of Cheonwang: a steep roof whose ridge juts out over the mouth and
/// falls to the far end, green panes in the gable, blue ones along the stairs
/// and a white frame below (3687).
fn gable(b: &Batch, e: &Entrance, s: &Site) {
    const EAVES: f64 = 2.8;
    const PEAK: f64 = 4.7;
    const STONE: u32 = 0x958b80;
    const FRAME: u32 = 0xe4e2da;
    const BLUE: u32 = 0x4f7fa8;
    let (point, block) = (s.point, s.block);
    let (w, l) = (e.width, e.length);
    let (front, back) = (-l / 2., l / 2.);
    let edge = w / 2. - 0.13;
    let half = w / 2. + js::min(over(e, 0, 0.2), over(e, 1, 0.2));
    let tip = front - js::max(0.2, js::min(1.3, e.apron[2] - 0.3));
    let eave = |v: f64| EAVES - 1.55 * (v - front) / l;
    let ridge = |v: f64| PEAK - 2.7 * (v - tip) / (back - tip);
    const BAYS: f64 = 6.;
    let row = |from: f64, i: f64| from + (back - from) * i / BAYS;
    for side in [-1., 1.] {
        let low = |i: f64| point(side * half, eave(row(front, i)), row(front, i));
        let high = |i: f64| point(0., ridge(row(tip, i)), row(tip, i));
        for i in js::range(0., BAYS) {
            both(b, TINTED, [low(i), high(i), high(i + 1.), low(i + 1.)], BLUE);
        }
        for i in js::range(0., BAYS + 1.) {
            b.rod(Mat::PAINT, low(i), high(i), if i == 0. { 0.13 } else { 0.05 }, STONE, 0.);
        }
        b.rod(Mat::PAINT, low(0.), low(BAYS), 0.09, STONE, 0.);
        block(Mat::BASE, side * edge, 0.5, 0., 0.22, 1., l - 0.04, 0xa8a29a);
        // Blue panes between the wall and the eaves.
        for i in js::range(0., BAYS) {
            let (u, v0, v1) = (side * edge, row(front, i), row(front, i + 1.));
            both(b, TINTED, [point(u, 1., v0), point(u, 1., v1), point(u, eave(v1), v1), point(u, eave(v0), v0)], BLUE);
            b.rod(Mat::PAINT, point(u, 1., v0), point(u, eave(v0), v0), 0.035, STONE, 0.);
        }
        block(Mat::PAINT, side * (edge - 0.04), EAVES / 2., front + 0.2, 0.34, EAVES, 0.34, FRAME);
    }
    b.rod(Mat::PAINT, point(0., ridge(tip), tip), point(0., ridge(back), back), 0.1, STONE, 0.);
    block(Mat::PAINT, edge * 0.35, 1.2, front + 0.2, 0.26, 2.4, 0.26, FRAME);
    block(Mat::PAINT, 0., 2.6, front + 0.2, w, 0.4, 0.36, FRAME);
    // The gable, with its bars.
    let v = front + 0.16;
    let top = ridge(v);
    both(b, TINTED, [point(-edge, EAVES, v), point(edge, EAVES, v), point(0.02, top, v), point(-0.02, top, v)], 0x1f7a5c);
    for k in [-0.6, -0.3, 0., 0.3, 0.6] {
        b.rod(Mat::PAINT, point(k * edge, EAVES, v), point(k * edge, EAVES + (top - EAVES) * (1. - js::abs(k)), v), 0.025, 0xcfd3cc, 0.);
    }
    let bar = |k: f64| point(k * edge * 0.55, EAVES + (top - EAVES) * 0.45, v);
    b.rod(Mat::PAINT, bar(-1.), bar(1.), 0.025, 0xcfd3cc, 0.);
    let v = back - 0.06;
    both(b, TINTED, [point(-edge, 1., v), point(edge, 1., v), point(edge, eave(v), v), point(-edge, eave(v), v)], BLUE);
}

/// Exit 3 of Bucheon Stadium: a granite house in a retaining wall with a band
/// of metal over its mouth (6643, 44378, 44385).
fn house(b: &Batch, e: &Entrance, s: &Site) {
    const STONE: u32 = 0xb9b2ab;
    let block = s.block;
    let (w, l) = (e.width, e.length);
    let (front, back) = (-l / 2., l / 2.);
    let edge = w / 2. - 0.13;
    for side in [-1., 1.] {
        block(Mat::BASE, side * edge, 1.45, 0.02, 0.28, 2.9, l - 0.02, STONE);
    }
    block(Mat::BASE, 0., 1.45, back - 0.12, w - 0.3, 2.9, 0.22, STONE);
    block(Mat::BASE, 0., 3., 0., w + 0.02, 0.2, l, STONE);
    block(Mat::BASE, 0., 3.35, front + 0.14, w + 0.02, 0.9, 0.28, 0xcac6c0);
    let out = js::max(0.1, js::min(0.5, e.apron[2] - 0.3));
    block(Mat::STEEL, 0., 2.92, front - out / 2., w + 0.02, 0.3, out, 0xb4bbbd);
    for v in [front + 1.4, front + 3.4] {
        block(Mat::LAMP, 0., 2.87, v, 1.1, 0.04, 0.12, 0xf3f4e6);
    }
    board(b, e, s, 2.58, front + 0.02);
}
