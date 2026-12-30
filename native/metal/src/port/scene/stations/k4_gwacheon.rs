//! What photographs of Line 4 between Gwacheon and Surisan show beyond the
//! shared parts: roofs of single exits, struts and engraved posts beside the
//! sloping glass ones, things along the walls of the halls, lamps on the
//! columns of Pyeongchon and pink bands over the hall of Surisan. The kit is
//! that of k1n_survey.rs, some pieces come from the other files of the line.
//! Colours and kinds of things are read off the photographs named at each
//! piece. Places and sizes are estimates. Words and pictures are our own.
use super::exit_form::{Site, TINTED, stone_posts};
use super::globe_lamp::globe;
use super::hall_crown::{Crown, crown_oval, in_oval};
use super::hall_fittings::print;
use super::hall_walls::clad_lift;
use super::k1n_survey::{Face, Room as Walls, Spot};
use super::k4_north::notices;
use super::k4_south::{blue_board, octagons};
use super::k4_survey::{grey_lockers, photo_booth};
use super::k7_survey::both;
use super::line2_halls::Upper;
use crate::geom::Vector3;
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{rect, write};
use crate::scene::geometry::*;
use crate::scene::subway_entrances::Entrance;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Roof {
    /// Exit 6 of Gwacheon and exit 7 of Government Complex.
    Stained,
    /// Exits 1 and 2 of Government Complex.
    Turf,
    /// Exit 9 of Government Complex.
    Gate,
    /// Exit 3 of Sanbon.
    Passage,
}
fn roof_of(station: &str, exit: &str) -> Option<Roof> {
    Some(match (station, exit) {
        ("과천", "6") | ("정부과천청사", "7") => Roof::Stained,
        ("정부과천청사", "1" | "2") => Roof::Turf,
        ("정부과천청사", "9") => Roof::Gate,
        ("산본", "3") => Roof::Passage,
        _ => return None,
    })
}
/// Whether the exit brings a roof from here, see `own_hood` in line2_mouths.rs.
pub fn own(e: &Entrance) -> bool {
    !WEB_LOOK && roof_of(e.station, e.exit).is_some()
}
pub fn hood(b: &Batch, e: &Entrance, s: &Site) {
    match roof_of(e.station, e.exit) {
        Some(Roof::Stained) => stained(b, e, s),
        Some(Roof::Turf) => turf(b, e, s),
        Some(Roof::Gate) => gate(b, e, s),
        Some(Roof::Passage) => passage(b, e, s),
        None => {}
    }
}

/// Engraved posts before a roof of glass (46340, 46344, 46333, 46331; 46196,
/// 46199, 46185, 46195; 18564; 25177, 24979, 30016).
fn posted(station: &str, exit: &str) -> bool {
    matches!(
        (station, exit),
        ("과천", "2" | "4" | "5" | "7") | ("정부과천청사", "1" | "2" | "8" | "11") | ("인덕원", "8") | ("범계", "1" | "3" | "7")
    )
}
/// Pipes that lean against the glass from outside (46174, 7360, 46422; 46757,
/// 18564; 28238, 30016, 34401).
fn strutted(station: &str, exit: &str) -> bool {
    matches!((station, exit), ("정부과천청사", "5" | "8" | "11") | ("인덕원", "8") | ("범계", "7"))
}
/// The line of a sloping roof, as in exit_form.rs. `t` runs from the street to
/// the far end.
fn slope(t: f64) -> f64 {
    2.9 - 1.42 * js::pow(js::max(0., (t - 0.12) / 0.88), 1.35)
}
/// What stands beside an exit that keeps its shared roof.
pub fn exit(b: &Batch, e: &Entrance, s: &Site) {
    if WEB_LOOK {
        return;
    }
    if posted(e.station, e.exit) {
        stone_posts(b, e, s);
    }
    if strutted(e.station, e.exit) {
        for side in [-1., 1.] {
            let u = side * (e.width / 2. - 0.03);
            let at = |t: f64, h: f64| (s.point)(u, h, (t - 0.5) * e.length);
            for (foot, head) in [(0.3, 0.04), (0.58, 0.32)] {
                b.rod(Mat::PAINT, at(foot, 1.04), at(head, slope(head) - 0.04), 0.06, 0xc3cbca, 0.);
            }
        }
    }
}

/// Half of an arch on upright sides, from the left foot to the right one:
/// `u` and height. `k` moves it outwards, `flat` below 1 widens the shoulders.
fn arch(half: f64, k: f64, [foot, spring, rise]: [f64; 3], flat: f64) -> Vec<[f64; 2]> {
    const PARTS: usize = 10;
    let mut line = vec![[-half - k, foot]];
    for i in 0..=PARTS {
        let (sin, cos) = js::sin_cos(PI * i as f64 / PARTS as f64);
        line.push([-(half + k) * cos, spring + (rise + k) * js::pow(js::max(0., sin), flat)]);
    }
    line.push([half + k, foot]);
    line
}
/// Panes in many colours between dark leads. The layout is our own.
fn stained_print(b: &Batch) -> Mat {
    print(b, "Gwacheon stained glass", 1024., 512., 1.05, |p| {
        const TONES: [&str; 9] = ["#dfe9ee", "#7fb06a", "#c9552f", "#3f5fa8", "#e0c25a", "#a9cfe0", "#4f8f86", "#e9e4d2", "#7d5a94"];
        rect(p, "#23282b", 0., 0., 1024., 512.);
        for row in 0..8_usize {
            let mut x = -((row * 37 % 90) as f64);
            let mut i = row * 5;
            while x < 1024. {
                let wide = 60. + ((i * 53 + row * 29) % 80) as f64;
                rect(p, TONES[(i * 4 + row * 7 + i / 3) % 9], x + 3., row as f64 * 64. + 3., wide - 6., 58.);
                x += wide;
                i += 1;
            }
        }
    })
}
/// A picture on both sides of a pane.
fn picture(b: &Batch, key: Mat, corners: [(Vector3, [f64; 2]); 4]) {
    let [p, q, r, t] = corners;
    b.quad_uv(key, [p, q, r, t], WHITE);
    b.quad_uv(key, [t, r, q, p], WHITE);
}

/// A barrel of coloured panes behind a broad arched rim with short ears on
/// round posts (46327, 46328 in pale green; 46180, 46181 in black).
fn stained(b: &Batch, e: &Entrance, s: &Site) {
    const FRAME: u32 = 0x9aa3a4;
    let (rim, soffit) = if e.station == "과천" { (0x7fb3a4, 0xb9cdc6) } else { (0x2b3036, 0xc3c9c6) };
    let point = s.point;
    let (front, back) = (-e.length / 2., e.length / 2. - 0.06);
    let half = e.width / 2. - 0.1;
    let form = [1.05, 2.1, 0.95];
    let key = stained_print(b);
    let shell = arch(half, 0., form, 1.);
    let last = shell.len() - 1;
    let share = |i: usize| i as f64 / last as f64;
    const BAYS: usize = 5;
    let line = |k: usize| front + (back - front) * k as f64 / BAYS as f64;
    let at = |i: usize, v: f64| point(shell[i][0], shell[i][1], v);
    for i in 0..last {
        for k in 0..BAYS {
            let across = |k: usize| k as f64 / BAYS as f64 * 1.6;
            picture(
                b,
                key,
                [
                    (at(i, line(k)), [across(k), share(i)]),
                    (at(i, line(k + 1)), [across(k + 1), share(i)]),
                    (at(i + 1, line(k + 1)), [across(k + 1), share(i + 1)]),
                    (at(i + 1, line(k)), [across(k), share(i + 1)]),
                ],
            );
        }
        for k in 0..=BAYS {
            b.rod(Mat::PAINT, at(i, line(k)), at(i + 1, line(k)), 0.035, FRAME, 0.);
        }
        // The far end is a fan of the same panes.
        let place = |[u, h]: [f64; 2]| (point(u, h, back), [0.5 + u / half * 0.45, (h - 1.05) / 2.1]);
        let foot = place([0., 1.05]);
        picture(b, key, [foot, place(shell[i]), place(shell[i + 1]), foot]);
        if i % 2 == 1 {
            b.rod(Mat::PAINT, point(0., 1.05, back - 0.03), at(i, back - 0.03), 0.03, FRAME, 0.);
        }
    }
    for i in [1, last - 1] {
        b.rod(Mat::PAINT, at(i, front), at(i, back), 0.04, FRAME, 0.);
    }
    // The rim stands on two posts before the glass.
    let v0 = front - js::max(0.1, js::min(0.5, e.apron[2] - 0.3));
    let v1 = front + 0.1;
    let (inner, outer) = (arch(half, -0.04, form, 1.), arch(half, 0.26, form, 1.));
    let on = |line: &[[f64; 2]], i: usize, v: f64| point(line[i][0], line[i][1], v);
    for i in 1..last - 1 {
        for v in [v0, v1] {
            both(b, Mat::PAINT, [on(&inner, i, v), on(&outer, i, v), on(&outer, i + 1, v), on(&inner, i + 1, v)], rim);
        }
        for (line, color) in [(&inner, soffit), (&outer, rim)] {
            both(b, Mat::PAINT, [on(line, i, v0), on(line, i, v1), on(line, i + 1, v1), on(line, i + 1, v0)], color);
        }
    }
    let room = js::min(e.apron[0], e.apron[1]);
    let ear = js::max(0., js::min(0.22, room - 0.2));
    for side in [-1., 1.] {
        let wide = 0.3 + ear;
        (s.block)(Mat::PAINT, side * (half - 0.04 + wide / 2.), 2.13, (v0 + v1) / 2., wide, 0.12, v1 - v0, rim);
        b.rod(Mat::PAINT, point(side * (half - 0.03), 1., front + 0.12), point(side * (half - 0.03), 2.08, front + 0.12), 0.09, 0xb4b8b6, 0.);
    }
    blue_board(b, e, s, [3.17, v0 - 0.05], 1.1);
}

/// Grass in a brown rim on a solid sheet that bends down with the stairs, dark
/// beams below it and green glass at the sides (46196, 46198, 46199, 46754).
fn turf(b: &Batch, e: &Entrance, s: &Site) {
    const PALE: u32 = 0xb4b7b4;
    const DARK: u32 = 0x3b4242;
    const BAYS: usize = 7;
    let (point, block) = (s.point, s.block);
    let half = e.width / 2.;
    let edge = half - 0.13;
    let share = |i: usize| i as f64 / BAYS as f64;
    let at = |u: f64, i: usize, up: f64| point(u, slope(share(i)) + up, (share(i) - 0.5) * e.length);
    for i in 0..BAYS {
        let sheet = |wide: f64, up: f64, color: u32| {
            both(b, Mat::PAINT, [at(-wide, i, up), at(-wide, i + 1, up), at(wide, i + 1, up), at(wide, i, up)], color);
        };
        sheet(half, 0.03, DARK);
        sheet(half, 0.2, 0x7a4a3c);
        // Held inside the rim along the street and at the far end.
        if i > 0 && i < BAYS - 1 {
            sheet(half - 0.24, 0.215, 0x6d8740);
        }
        for side in [-1., 1.] {
            both(b, Mat::PAINT, [at(side * half, i, 0.), at(side * half, i + 1, 0.), at(side * half, i + 1, 0.22), at(side * half, i, 0.22)], PALE);
            let foot = |i: usize| point(side * edge, 1.07, (share(i) - 0.5) * e.length);
            both(b, TINTED, [foot(i), foot(i + 1), at(side * edge, i + 1, 0.), at(side * edge, i, 0.)], 0x4f988b);
        }
        for u in [-0.75, 0., 0.75] {
            b.rod(Mat::PAINT, at(u, i, 0.), at(u, i + 1, 0.), 0.035, DARK, 0.);
        }
    }
    for i in 0..=BAYS {
        let v = js::min(e.length / 2. - 0.07, js::max(-e.length / 2. + 0.07, (share(i) - 0.5) * e.length));
        let top = slope(share(i));
        block(Mat::PAINT, 0., top - 0.04, v, e.width - 0.1, 0.1, 0.08, DARK);
        for side in [-1., 1.] {
            block(Mat::PAINT, side * edge, (1.03 + top) / 2., v, 0.1, top - 1.03, 0.1, 0x8f9896);
        }
    }
    let front = -e.length / 2.;
    block(Mat::PAINT, 0., slope(0.) + 0.11, front, e.width + 0.06, 0.24, 0.08, PALE);
    blue_board(b, e, s, [slope(0.) + 0.11, front - 0.085], 1.1);
}

/// The portal of the newest exit: a slab on two square pillars with feet of
/// granite, a box of pale green glass behind it (7361).
fn gate(b: &Batch, e: &Entrance, s: &Site) {
    const PANEL: u32 = 0xc6c9c7;
    let (point, block) = (s.point, s.block);
    let (front, back) = (-e.length / 2., e.length / 2. - 0.08);
    let half = e.width / 2.;
    let edge = half - 0.13;
    let end = front + 1.7;
    for side in [-1., 1.] {
        let u = side * (half - 0.2);
        block(Mat::BASE, u, 0.45, front + 0.32, 0.44, 0.9, 0.64, 0xa6a5a1);
        block(Mat::PAINT, u, 1.83, front + 0.32, 0.42, 1.86, 0.62, PANEL);
        for h in [1.52, 2.14] {
            block(Mat::RUBBER, u, h, front + 0.32, 0.424, 0.012, 0.624, 0x7f8482);
        }
    }
    let v0 = front - js::max(0., js::min(0.55, e.apron[2] - 0.3));
    block(Mat::PAINT, 0., 3., (v0 + end) / 2., e.width + 0.1, 0.48, end - v0, PANEL);
    for u in [-0.7, 0.7] {
        block(Mat::LAMP, u, 2.752, front + 0.9, 0.16, 0.02, 0.16, 0xfaf8ee);
    }
    blue_board(b, e, s, [3., v0 - 0.05], 2.1);
    let bays = 4.;
    let line = |i: f64| end + (back - end) * i / bays;
    for i in js::range(0., bays + 1.) {
        for side in [-1., 1.] {
            block(Mat::PAINT, side * edge, 1.83, line(i), 0.07, 1.6, 0.07, 0xaeb4b2);
        }
        b.rod(Mat::PAINT, point(-edge, 2.62, line(i)), point(edge, 2.62, line(i)), 0.035, 0xaeb4b2, 0.);
        if i < bays {
            let pane = |u0: f64, h0: f64, u1: f64, h1: f64| {
                both(b, TINTED, [point(u0, h0, line(i)), point(u0, h0, line(i + 1.)), point(u1, h1, line(i + 1.)), point(u1, h1, line(i))], 0x9fc9bd);
            };
            pane(-edge, 1.07, -edge, 2.62);
            pane(edge, 1.07, edge, 2.62);
            pane(-edge, 2.65, edge, 2.65);
        }
    }
    both(b, TINTED, [point(-edge, 0.97, back), point(edge, 0.97, back), point(edge, 2.62, back), point(-edge, 2.62, back)], 0x9fc9bd);
}

/// The end of the footbridge from the shops: pale blue-green sheets over white
/// hoops with broad shoulders (32085, 34400, 46919).
fn passage(b: &Batch, e: &Entrance, s: &Site) {
    const HOOP: u32 = 0xd3dcdc;
    const BAYS: usize = 6;
    let (front, back) = (-e.length / 2., e.length / 2.);
    let shell = arch(e.width / 2. - 0.13, 0., [1.05, 2.05, 0.85], 0.55);
    let line = |k: usize| front + 0.06 + (back - front - 0.12) * k as f64 / BAYS as f64;
    let at = |i: usize, v: f64| (s.point)(shell[i][0], shell[i][1], v);
    for i in 0..shell.len() - 1 {
        for k in 0..BAYS {
            both(b, TINTED, [at(i, line(k)), at(i, line(k + 1)), at(i + 1, line(k + 1)), at(i + 1, line(k))], 0x8fcfd0);
        }
        for k in 0..=BAYS {
            b.rod(Mat::PAINT, at(i, line(k)), at(i + 1, line(k)), 0.04, HOOP, 0.);
        }
    }
    for i in [1, 4, 6, 8, shell.len() - 2] {
        b.rod(Mat::PAINT, at(i, line(0)), at(i, line(BAYS)), 0.025, HOOP, 0.);
    }
    blue_board(b, e, s, [2.36, front + 0.3], e.width - 0.75);
}

/// 정부과천청사의 두 벽에서 개찰구 바로 안쪽에 하나씩 서는 승강기(23399, 46217, 46218, 32104)의 가운데. 개찰구에서
/// 재며, 거리는 추정이다. 승강장의 승강기도 이 바로 아래에 선다.
pub fn inner_lift(code: &str, id: &str) -> Option<f64> {
    (!WEB_LOOK && (code, id) == ("K4", "439")).then_some(-2.4)
}
/// Called when the common hall stands.
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if WEB_LOOK || !b.course.line.code.starts_with("K4") {
        return;
    }
    if id == "445" {
        pink(b, upper);
    }
    if upper.hall.windows.is_some() || !matches!(id, "438" | "439" | "440" | "441" | "442" | "444") {
        return;
    }
    let mut walls = Walls::new(b, upper);
    match id {
        "438" => {
            // 38678.
            walls.adjuster(Face::Left, 1.6);
            // 38679.
            if let Some(s) = walls.slot(Face::Right, 2.7, 1.2) {
                s.doorway(0xb4b9bb, "고객 지원실");
            }
            // 38680.
            walls.vending(Face::Left, 13.6, &[0xe6dc9c]);
            // 46351, 46356.
            if let Some(s) = walls.slot(Face::Left, 16.5, 3.4) {
                reading(b, &s);
            }
            // 35093.
            octagons(b, upper);
        }
        "439" => {
            // 38673.
            walls.adjuster(Face::Left, 1.6);
            // 46208, 35091.
            if let Some(s) = walls.slot(Face::Right, 2.7, 2.6) {
                s.shop(2.6, "#3a3e43", "편의점", 0xb9bfc0);
            }
            // 38671.
            if let Some(s) = walls.slot(Face::Right, -8., 1.2) {
                s.doorway(0xb4b9bb, "고객 지원실");
            }
            // 46213. 구멍 뒤의 두 벽에는 모형과 승강기가 서므로 진열장은 출구 쪽 끝 벽에 둔다. 자리는 추정이다.
            if let Some(s) = walls.slot(Face::End, 1., 1.9) {
                showcase(b, &s);
            }
            // 46211, 46212, 35090.
            if let Some(s) = walls.slot(Face::Left, 12.9, 1.8) {
                grey_lockers(&s);
            }
            walls.vending(Face::Left, 15.2, &[0xd3dc6a, 0xc9cdd0]);
            let top = walls.top - walls.y;
            if let Some(s) = walls.slot(Face::Left, 17.6, 1.7) {
                picnic(&s);
                meeting(b, &s, top);
            }
            // 46755, 53809.
            if let Some(s) = walls.slot(Face::Left, -9., 2.1) {
                model(b, &s);
            }
            // 38670.
            if let Some(s) = walls.slot(Face::End, 0., 0.9) {
                s.phone(-0.22, 0xa9afb1);
                s.phone(0.22, 0xa9afb1);
            }
            // 35089, 46210, 30026.
            octagons(b, upper);
            // 밝은 판을 두른 상자이고 문은 대합실 가운데를 본다(23399, 46217, 46218, 32104). 깊이는 추정이다.
            if let Some(at) = inner_lift(&b.course.line.code, id) {
                let hall = upper.hall;
                for (x, s) in [(hall.left, 1.), (hall.right, -1.)] {
                    clad_lift(b, hall.gate + at, x, s, hall.y, [1.4, js::min(top, 3.)], Some(0xd9d6cc));
                }
            }
        }
        "440" => {
            // 38668.
            walls.adjuster(Face::Left, 1.6);
            // 38663.
            if let Some(s) = walls.slot(Face::Right, 2.7, 3.9) {
                s.doorway(0xa9afb0, "고객 지원실");
                for (i, u) in [-1.29, 1.29].into_iter().enumerate() {
                    mural(b, &s, i, u, 1.26);
                }
            }
            // 38662.
            if let Some(s) = walls.hang(Face::Right, -9., 3.2) {
                mural(b, &s, 2, 0., 3.);
            }
            // 38661, 38666.
            walls.vending(Face::Left, 14.2, &[0x8b9095, 0xd3d7d9, 0xe3d98f]);
            if let Some(s) = walls.slot(Face::Left, 16.6, 0.84) {
                s.cabinet(0x2f6fc0, "#1d3f8a", "현금 인출기");
            }
            // 38667.
            if let Some(s) = walls.slot(Face::End, 0., 0.5) {
                s.phone(0., 0xa9afb1);
            }
        }
        "441" => {
            // 38659.
            walls.adjuster(Face::Left, 1.6);
            // 38655.
            if let Some(s) = walls.slot(Face::Right, 2.7, 1.2) {
                s.doorway(0xb4b9bb, "고객 지원실");
            }
            // 38657.
            if let Some(s) = walls.slot(Face::Left, 12.9, 1.6) {
                photo_booth(b, &s);
            }
            if let Some(s) = walls.slot(Face::Left, 14.3, 0.84) {
                s.cabinet(0xe3e6ea, "#22386e", "현금 인출기");
            }
            // 38656.
            walls.vending(Face::Left, 15.4, &[0xe6dc9c]);
            if let Some(s) = walls.slot(Face::End, 0., 0.5) {
                s.phone(0., 0xa9afb1);
            }
            lamps(b, upper);
        }
        "442" => {
            // 38650.
            walls.adjuster(Face::Left, 1.6);
            // 38645.
            if let Some(s) = walls.slot(Face::Right, 2.7, 1.2) {
                s.doorway(0x93a8a8, "고객 지원실");
            }
            // 38647.
            if let Some(s) = walls.hang(Face::Left, -9., 3.3) {
                notices(b, &s);
            }
            // 38644.
            walls.vending(Face::Left, 19.4, &[0xb9bdc0, 0xe3d98f, 0xc9cdd0]);
            // 38648.
            if let Some(s) = walls.slot(Face::Left, 21.4, 1.6) {
                photo_booth(b, &s);
            }
        }
        _ => {
            // 38631.
            walls.adjuster(Face::Left, 1.6);
            // 35083.
            if let Some(s) = walls.slot(Face::Right, 2.7, 3.4) {
                s.shop(3.4, "#23262a", "편의점", 0x2b2e32);
            }
            // 38626, 38627. The hall under the tracks is short, so they stand at its end.
            if let Some(s) = walls.slot(Face::End, -2., 1.8) {
                grey_lockers(&s);
            }
            // 38622: the blue one takes back books of the library.
            walls.vending(Face::Left, 13., &[0xc9cdd0, 0xe3d98f]);
            if let Some(s) = walls.slot(Face::Left, 15., 0.84) {
                s.cabinet(0x2456a8, "#2456a8", "도서 반납함");
            }
            // 38628.
            if let Some(s) = walls.slot(Face::End, 1., 0.5) {
                s.phone(0., 0xa9afb1);
            }
        }
    }
}

/// Gwacheon: shelves of books at both ends of a wooden settle, a second shelf
/// over its back (46351, 46356).
fn reading(b: &Batch, s: &Spot) {
    const WOOD: u32 = 0xa9622c;
    let books = print(b, "Gwacheon book shelf", 512., 256., 1., |p| {
        rect(p, "#5f3417", 0., 0., 512., 256.);
        for row in 0..2_usize {
            let mut x = 8.;
            let mut i = row * 7;
            while x < 490. {
                let wide = 9. + (i * 5 % 11) as f64;
                let high = 84. + (i * 7 % 24) as f64;
                rect(
                    p,
                    ["#d9d4c6", "#a9b7c4", "#c7826a", "#5f7f6a", "#e3d9a9", "#7a6a8c"][(i * 5 + row) % 6],
                    x,
                    122. + row as f64 * 126. - high,
                    wide,
                    high,
                );
                x += wide + 2.;
                i += 1;
            }
        }
    });
    for u in [-1.35, 1.35] {
        s.block(Mat::PAINT, [u, 0.55, 0.], [0.66, 1.1, 0.34], WOOD);
        s.face(books, [u, 0.57, 0.346], [0.58, 0.9]);
    }
    s.block(Mat::PAINT, [0., 0.4, 0.06], [2.04, 0.08, 0.5], WOOD);
    s.block(Mat::PAINT, [0., 0.19, 0.1], [1.96, 0.38, 0.4], 0x8a4d20);
    s.block(Mat::PAINT, [0., 0.76, 0.], [2.04, 0.68, 0.06], WOOD);
    s.block(Mat::PAINT, [0., 1.28, 0.], [2.04, 0.4, 0.22], WOOD);
    s.face(books, [0., 1.28, 0.226], [1.94, 0.32]);
}
/// Government Complex: a garden table with its benches (35090, 46211).
fn picnic(s: &Spot) {
    const WOOD: u32 = 0xc07a35;
    for i in 0..5 {
        s.block(Mat::PAINT, [0., 0.74, 0.48 + f64::from(i) * 0.145], [1.5, 0.045, 0.13], WOOD);
    }
    for out in [0.1, 1.3] {
        s.block(Mat::PAINT, [0., 0.44, out], [1.5, 0.045, 0.24], WOOD);
    }
    for u in [-0.52, 0.52] {
        s.block(Mat::PAINT, [u, 0.38, 0.14], [0.05, 0.09, 1.36], 0xa5662a);
        s.block(Mat::PAINT, [u, 0.68, 0.5], [0.05, 0.08, 0.64], 0xa5662a);
        for (from, to) in [(0.24, 0.62), (1.4, 1.02)] {
            s.b.rod(Mat::PAINT, s.point(u + 0.05, 0., from), s.point(u + 0.05, 0.7, to), 0.035, 0xa5662a, 0.08);
        }
    }
}
/// A blue drum under the ceiling that marks a place to meet (23398, 46211).
/// The two figures are our own.
fn meeting(b: &Batch, s: &Spot, top: f64) {
    const R: f64 = 0.5;
    let key = print(b, "Government Complex meeting place", 512., 256., 1.05, |p| {
        rect(p, "#24408f", 0., 0., 512., 256.);
        write(p, "만남의 장소", 256., 104., 76., 480., "#fff", 700);
        write(p, "Meeting Point", 256., 188., 44., 440., "#fff", 600);
    });
    let [d, x] = s.place(0., 0.8);
    b.pole(Mat::PAINT, d, x, s.y + top - 0.22, R, 0.42, 0x24408f);
    b.pole(Mat::PAINT, d, x, s.y + top - 0.435, R - 0.03, 0.012, 0xc9d0dc);
    s.face(key, [0., top - 0.22, 0.8 + R + 0.004], [0.66, 0.33]);
}
/// A relief of the hill behind the station under glass on a brown plinth
/// (46755, 53809).
fn model(b: &Batch, s: &Spot) {
    s.block(Mat::PAINT, [0., 0.33, 0.12], [1.9, 0.66, 1.1], 0x5a3a30);
    s.block(Mat::PAINT, [0., 0.69, 0.08], [1.98, 0.06, 1.18], 0x6b483c);
    s.block(Mat::PAINT, [0., 0.725, 0.14], [1.84, 0.012, 1.04], 0xb4b9a4);
    // Peaks over a shared ridge.
    for (i, (u, out, high, reach)) in
        [(-0.1, 0.62, 0.24, 0.42), (-0.5, 0.5, 0.15, 0.32), (0.32, 0.52, 0.17, 0.36), (0.1, 0.9, 0.11, 0.24), (-0.4, 0.86, 0.09, 0.24)]
            .into_iter()
            .enumerate()
    {
        let peak = s.point(u, 0.73 + high, out);
        let foot = |k: usize| {
            let (sin, cos) = js::sin_cos(PI * 2. * k as f64 / 9. + i as f64);
            let far = reach * (0.86 + 0.14 * ((k * 5 + i) % 3) as f64 / 2.);
            s.point(u + cos * far, 0.731, out + sin * far * 0.9)
        };
        for k in 0..9 {
            both(b, Mat::BASE, [peak, foot(k), foot(k + 1), peak], [0x4f6a34, 0x5d7a3c, 0x455e30][k % 3]);
        }
    }
    s.block(Mat::GLASS, [0., 0.9, 0.14], [1.84, 0.34, 1.04], 0xcfdcda);
}
/// Vases in a dark case with glass doors (46213).
fn showcase(b: &Batch, s: &Spot) {
    const DARK: u32 = 0x33241e;
    for u in [-0.87, 0.87] {
        s.block(Mat::PAINT, [u, 0.85, 0.], [0.06, 1.7, 0.42], DARK);
    }
    for h in [0.05, 0.6, 1.1, 1.68] {
        s.block(Mat::PAINT, [0., h, 0.], [1.8, 0.05, 0.42], DARK);
    }
    s.block(Mat::PAINT, [0., 0.85, 0.], [1.7, 1.6, 0.02], 0x8f8a80);
    for row in 0..2 {
        for i in 0..4 {
            let [d, x] = s.place((f64::from(i) - 1.5) * 0.4, 0.21);
            let foot = s.y + 0.625 + f64::from(row) * 0.5;
            let (r, high) = (0.07 + 0.02 * f64::from((i + row) % 3), 0.2 + 0.04 * f64::from((i * 2 + row) % 3));
            let color = [0xb98a4a, 0x8a5a34, 0xc9b08a, 0x5f6a5a][((i + row * 3) % 4) as usize];
            b.pole(Mat::BASE, d, x, foot + high / 2., r, high, color);
            b.pole(Mat::BASE, d, x, foot + high + 0.03, r * 0.55, 0.06, color);
        }
    }
    s.block(Mat::GLASS, [0., 0.86, 0.42], [1.68, 1.58, 0.01], 0xcfdadc);
}
/// Indeogwon: dark picture boards about places of the city (38662, 38663).
fn mural(b: &Batch, s: &Spot, i: usize, u: f64, wide: f64) {
    const HIGH: f64 = 1.;
    let key = print(b, &format!("Indeogwon picture board {i}"), js::round(400. * wide), 400., 0.95, |p| {
        let w = js::round(400. * wide);
        rect(p, ["#24382f", "#3a3328", "#2f2b2b"][i], 0., 0., w, 400.);
        let count = js::max(3., js::round(wide * 3.));
        let cell = (w - 30.) / count;
        for k in 0..count as usize {
            let tone = ["#c98a4a", "#6f9f6a", "#4f86a8", "#b9443a", "#d9cfb0", "#8a9a5a"][(k * 5 + i * 2) % 6];
            let (x, y) = (20. + k as f64 * cell, 60. + ((k * 3 + i) % 3) as f64 * 36.);
            rect(p, "#e6e3d8", x, y, cell - 10., 210.);
            rect(p, tone, x + 6., y + 6., cell - 22., 140.);
            for line in 0..2 {
                rect(p, "#8d8f8a", x + 10., y + 162. + f64::from(line) * 20., cell - 40. - f64::from(line) * 24., 7.);
            }
        }
    });
    s.block(Mat::PAINT, [u, 1.45, 0.], [wide, HIGH + 0.08, 0.05], 0x3a3230);
    s.face(key, [u, 1.45, 0.056], [wide - 0.08, HIGH]);
}
/// Pyeongchon: round lamps on short arms at both sides of the columns (24829,
/// 25748, 25857, 30021).
fn lamps(b: &Batch, upper: &Upper) {
    for &[d, x, r, h] in upper.posts {
        let y = upper.hall.y + js::min(2.4, h - 0.35);
        for k in [-1., 1.] {
            b.box_(Mat::STEEL, d + k * (r + 0.12), x, y - 0.16, 0.04, 0.04, 0.26, 0x7f878c);
            globe(b, d + k * (r + 0.24), x, y, 0.13);
        }
    }
}
/// Surisan: pink bands cross on the cream ceiling round the oval (44192, 44194,
/// 44195, 44196, 46874). How they are laid out is an estimate.
fn pink(b: &Batch, upper: &Upper) {
    const W: f64 = 0.3;
    const STEP: f64 = 0.5;
    let (hall, top) = (upper.hall, upper.top - 0.004);
    if hall.tall.is_some() {
        return;
    }
    let oval = crown_oval(Crown::Halo, hall.gate, hall.z, hall.left, hall.right);
    let strip = |u: f64, v: f64, l: f64, r: f64| {
        if !in_oval(&oval, (u + v) / 2., (l + r) / 2., 0.65) {
            b.sweep(Mat::PAINT, u, v, &[P(l, top), P(r, top)], 0xcf98a2, 1., 3.2);
        }
    };
    let mid = (hall.left + hall.right) / 2.;
    let reach = (hall.right - hall.left) / 2.;
    let rows: Vec<f64> = [-0.62, -0.2, 0.2, 0.62].map(|k| mid + k * reach).to_vec();
    let files = js::upto(hall.a + 2.4, hall.z - 1., 5.4);
    for &x in &rows {
        for d in js::upto(hall.a + 0.05, hall.z - STEP, STEP) {
            strip(d, d + STEP, x - W, x + W);
        }
    }
    for d in files {
        for x in js::upto(hall.left, hall.right - STEP, STEP) {
            // No two lie on each other.
            if rows.iter().all(|row| x + STEP <= row - W || x >= row + W) {
                strip(d - W, d + W, x, x + STEP);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::subway_entrances::entrances;

    #[test]
    fn exits_of_the_file() {
        let known = |station: &str, exit: &str| entrances().any(|e| e.station == station && e.exit == exit);
        for (station, exit) in
            [("과천", "6"), ("정부과천청사", "7"), ("정부과천청사", "1"), ("정부과천청사", "2"), ("정부과천청사", "9"), ("산본", "3")]
        {
            assert!(roof_of(station, exit).is_some() && known(station, exit), "{station} {exit}");
        }
        let count = |test: fn(&str, &str) -> bool| entrances().filter(|e| test(e.station, e.exit)).count();
        assert_eq!((count(posted), count(strutted)), (12, 5));
    }

    /// The far end of a sloping roof stays over the coping of the walls.
    #[test]
    fn slope_ends_over_the_wall() {
        assert!(slope(0.) == 2.9 && slope(1.) > 1.4 && slope(1.) < 1.6);
    }

    #[test]
    fn arches_are_even() {
        let line = arch(1.4, 0., [1.05, 2.1, 0.95], 1.);
        for (p, q) in line.iter().zip(line.iter().rev()) {
            assert!((p[0] + q[0]).abs() < 1e-9 && (p[1] - q[1]).abs() < 1e-9);
        }
    }
}
