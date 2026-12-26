//! Line 7 from Sindaebangsamgeori to Gwangmyeongsageori: parts found by
//! comparing the stations with their photographs. Numbers are photographs in the
//! ledger. Pieces along the walls of a hall are placed by `Room` in k7_survey.rs.
//! Places and sizes are estimates, words are our own.
use super::exit_form::{Site, TINTED};
use super::hall_fittings::print;
use super::k7_east::{bulletin, certificates, snack_machine};
use super::k7_river::{booth_pillar, white_lockers};
use super::k7_south::{board, over};
use super::k7_survey::{Face::*, Room, Spot, both};
use super::line2_halls::Upper;
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{rect, write};
use crate::scene::exit_shape::panes;
use crate::scene::geometry::*;
use crate::scene::subway_entrances::Entrance;

/// Called when the common hall stands.
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if WEB_LOOK || b.course.line.code != "K7" || upper.hall.windows.is_some() {
        return;
    }
    // 31334, 46059, 45883.
    if matches!(id, "742" | "743" | "744") {
        booth_pillar(b, upper.hall);
    }
    match id {
        "742" => boramae(&mut Room::new(b, upper)),
        "743" => {
            let mut room = Room::new(b, upper);
            // 46062.
            if let Some(s) = room.slot(Left, -8.5, 1.4) {
                certificates(&s);
            }
            // 46059.
            room.round_seat();
        }
        "744" => {
            // 52138, 52139.
            if let Some(s) = Room::new(b, upper).slot(Left, -9., 2.) {
                hooded_phones(&s);
            }
        }
        "747" => {
            // 42107.
            if let Some(s) = Room::new(b, upper).slot(Left, -9., 2.) {
                certificate_corner(&s);
            }
        }
        "748" => column_lamps(b, upper),
        _ => {}
    }
}

/// Boramae.
fn boramae(room: &mut Room) {
    // 36830.
    if let Some(s) = room.slot(End, 0., 0.5) {
        s.phone(0.);
    }
    // 36827.
    if let Some(s) = room.slot(Right, -8.5, 1.7) {
        s.photo_booth(0xe9ebec, "#2d3a63");
    }
    // 36829.
    if let Some(s) = room.slot(Right, -10.2, 1.4) {
        white_lockers(&s);
    }
    // 36828.
    if let Some(s) = room.slot(Left, -8.5, 1.5) {
        bulletin(&s);
    }
    // 36835.
    if let Some(s) = room.slot(Left, -10., 1.) {
        snack_machine(&s);
    }
}
/// Three telephones in steel shells with green tops (52138, 52139).
fn hooded_phones(s: &Spot) {
    for u in [-0.62, 0., 0.62] {
        s.block(Mat::STEEL, [u, 1.32, 0.], [0.56, 1.16, 0.03], 0x7e8385);
        for side in [-1., 1.] {
            s.block(Mat::STEEL, [u + side * 0.27, 1.32, 0.03], [0.03, 1.16, 0.33], 0xa9aeaf);
        }
        s.block(Mat::PAINT, [u, 1.93, 0.], [0.6, 0.07, 0.38], 0x7da23c);
        s.block(Mat::STEEL, [u, 0.86, 0.03], [0.51, 0.24, 0.27], 0xa9aeaf);
        s.block(Mat::PAINT, [u, 1.36, 0.03], [0.3, 0.44, 0.1], 0x4c5256);
        s.block(Mat::RUBBER, [u - 0.08, 1.38, 0.13], [0.07, 0.26, 0.05], 0x1c1f22);
    }
}
/// Two machines for certificates, one orange and one white, under a white
/// board between green walls (42107).
fn certificate_corner(s: &Spot) {
    const PALE: u32 = 0xe9ebe9;
    let title = print(s.b, "Cheolsan certificates", 768., 160., 1.1, |p| {
        rect(p, "#eceeec", 0., 0., 768., 160.);
        write(p, "무인민원 발급센터", 384., 82., 74., 700., "#2b2e33", 700);
    });
    for u in [-0.94, 0.94] {
        s.block(Mat::PAINT, [u, 1., 0.], [0.05, 2., 0.7], 0x6f9a45);
    }
    s.block(Mat::PAINT, [0., 2.18, 0.], [1.94, 0.4, 0.74], PALE);
    s.face(title, [0., 2.18, 0.746], [1.86, 0.36]);
    s.block(Mat::PAINT, [-0.44, 0.88, 0.04], [0.76, 1.76, 0.54], PALE);
    s.block(Mat::PAINT, [-0.5, 0.88, 0.58], [0.54, 1.68, 0.02], 0xe88a20);
    s.block(Mat::RUBBER, [-0.5, 1.46, 0.6], [0.36, 0.26, 0.008], 0x24282b);
    s.block(Mat::PAINT, [-0.5, 0.92, 0.6], [0.52, 0.06, 0.14], 0xe88a20);
    s.block(Mat::PAINT, [0.42, 0.76, 0.04], [0.74, 1.52, 0.54], PALE);
    s.block(Mat::RUBBER, [0.36, 1.2, 0.58], [0.5, 0.46, 0.012], 0x24282b);
    s.block(Mat::LIGHT, [0.36, 1.22, 0.592], [0.42, 0.32, 0.004], 0xcfdde2);
    s.block(Mat::PAINT, [0.36, 0.64, 0.58], [0.5, 0.42, 0.012], 0x3a3f46);
}
/// Gwangmyeongsageori: an upright lamp on both sides of every column (26821).
fn column_lamps(b: &Batch, upper: &Upper) {
    for &[d, x, r, h] in upper.posts {
        let at = upper.hall.y + js::min(2.12, h - 0.6);
        for side in [-1., 1.] {
            b.box_(Mat::PAINT, d, x + side * (r + 0.035), at, 0.26, 0.8, 0.07, 0xc9ccca);
            b.box_(Mat::LAMP, d, x + side * (r + 0.08), at, 0.22, 0.76, 0.05, 0xf4f6f2);
        }
    }
}

/// Tiles of the stairs: white at Sindaebangsamgeori (19003) and Daerim (45876,
/// 45879, 45880, 52154), pink cream at Boramae (31333), cream at Sinpung (46069),
/// green at Namguro (20761), pale green at Gwangmyeongsageori (20762).
pub fn lining(station: &str, exit: &str) -> Option<u32> {
    if WEB_LOOK {
        return None;
    }
    match (station, exit) {
        ("신대방삼거리", "4") => Some(0xcfcdc8),
        ("보라매", "5" | "6") => Some(0xd3c2b2),
        ("신풍", "6") => Some(0xd6d1c2),
        ("대림", "9" | "10" | "11" | "12") => Some(0xd8d7d2),
        ("남구로", "1") => Some(0x8fa88c),
        ("광명사거리", "8") => Some(0xb3bfb0),
        _ => None,
    }
}

/// Exits with a roof of this file.
pub fn own_roof(station: &str, exit: &str) -> bool {
    !WEB_LOOK && matches!((station, exit), ("신풍", "3") | ("대림", "10") | ("남구로", "2") | ("철산", "2"))
}
pub fn roof(b: &Batch, e: &Entrance, s: &Site) {
    if e.station == "철산" { steel_bow(b, e, s) } else { side_hoops(b, e, s) }
}

/// Ribs that spring from the wall on the left of somebody who walks in, bend
/// over the stairs and rest on posts at the right: Sinpung (1173, 2189, 46083),
/// Daerim (45874), Namguro (28414).
fn side_hoops(b: &Batch, e: &Entrance, s: &Site) {
    const ROWS: f64 = 8.;
    const PARTS: usize = 9;
    const BEND: usize = 5;
    const FOOT: f64 = 1.05;
    let (rib, glass, thick) = match e.station {
        "대림" => (0x56636a, 0x9ccabf, 0.045),
        "남구로" => (0x7fa796, 0xa9cdbd, 0.06),
        _ => (0x59615c, 0xb9d3c8, 0.045),
    };
    let point = s.point;
    let (w, l) = (e.width, e.length);
    let (front, back) = (-l / 2., l / 2.);
    let edge = w / 2. - 0.13;
    let free = -w / 2. - over(e, 0, 0.5);
    // From the foot on the left over the crown to the free rim.
    const CROWN: f64 = 0.15;
    let line: Vec<[f64; 2]> = (0..=PARTS)
        .map(|i| {
            if i <= BEND {
                let turn = i as f64 / BEND as f64 * PI / 2.;
                [CROWN + (edge - CROWN) * js::cos(turn), FOOT + 1.95 * js::sin(turn)]
            } else {
                let k = (i - BEND) as f64 / (PARTS - BEND) as f64;
                [CROWN + (free - CROWN) * k, FOOT + 1.95 - 0.3 * k * k]
            }
        })
        .collect();
    let tip = front - js::max(0.1, js::min(0.5, e.apron[2] - 0.3));
    let row = |i: f64| tip + (back - 0.05 - tip) * i / ROWS;
    let at = |k: usize, v: f64| point(line[k][0], line[k][1], v);
    for i in js::range(0., ROWS + 1.) {
        let v = row(i);
        for k in 0..PARTS {
            b.rod(Mat::PAINT, at(k, v), at(k + 1, v), thick, rib, 0.);
            if i < ROWS {
                let z = row(i + 1.);
                both(b, TINTED, [at(k, v), at(k + 1, v), at(k + 1, z), at(k, z)], glass);
            }
        }
    }
    for k in [0, 3, BEND, PARTS] {
        b.rod(Mat::PAINT, at(k, tip), at(k, back - 0.05), thick, rib, 0.);
    }
    // The rim falls a little to the right, so a post ends where the roof is.
    let height = |u: f64| {
        let k = js::max(0., (CROWN - u) / (CROWN - free));
        FOOT + 1.95 - 0.3 * k * k
    };
    let top = height(-edge) - 0.03;
    if e.station == "신풍" {
        panes(b, s, -edge, front + 0.1, back - 0.1, &|_| top, rib);
    } else {
        for v in [front + 0.3, 0., back - 0.3] {
            (s.block)(Mat::PAINT, -edge, (FOOT + top) / 2., v, 0.12, top - FOOT, 0.12, rib);
        }
    }
    // Glass closes the far end.
    let v = back - 0.08;
    for k in 0..PARTS {
        let (p, q) = (line[k], line[k + 1]);
        let [u0, u1] = [p[0], q[0]].map(|u| js::max(u, -edge));
        if u0 - u1 < 0.01 {
            continue;
        }
        both(b, Mat::GLASS, [point(u0, FOOT, v), point(u1, FOOT, v), point(u1, q[1], v), point(u0, p[1], v)], 0xa9c4c4);
    }
    board(b, e, s, 2.55, front + 0.12);
}

/// Exit 2 of Cheolsan: a low bow of steel and glass that stands out over both
/// sides, on posts whose struts spread below it (42118, by night).
fn steel_bow(b: &Batch, e: &Entrance, s: &Site) {
    const PARTS: usize = 8;
    const BAYS: f64 = 5.;
    const SKIN: u32 = 0xa7abaa;
    let point = s.point;
    let (w, l) = (e.width, e.length);
    let (front, back) = (-l / 2., l / 2.);
    let edge = w / 2. - 0.13;
    let wide = w / 2. + js::min(over(e, 0, 0.8), over(e, 1, 0.8));
    let tip = front - js::max(0.2, js::min(0.9, e.apron[2] - 0.3));
    let end = back + js::max(0.02, js::min(0.3, e.apron[3] - 0.1));
    let height = |u: f64| 2.72 + 0.62 * (1. - (u / wide) * (u / wide));
    let across = |k: usize| wide * (2. * k as f64 / PARTS as f64 - 1.);
    let row = |i: f64| tip + (end - tip) * i / BAYS;
    let at = |u: f64, v: f64| point(u, height(u), v);
    for i in js::range(0., BAYS + 1.) {
        let v = row(i);
        for k in 0..PARTS {
            let (p, q) = (across(k), across(k + 1));
            b.rod(Mat::STEEL, at(p, v), at(q, v), if i == 0. { 0.09 } else { 0.055 }, SKIN, 0.);
            if i < BAYS {
                let z = row(i + 1.);
                both(b, Mat::GLASS, [at(p, v), at(q, v), at(q, z), at(p, z)], 0xa3b1b0);
            }
        }
    }
    for k in 0..=PARTS {
        b.rod(Mat::STEEL, at(across(k), tip), at(across(k), end), 0.03, SKIN, 0.);
    }
    for side in [-1., 1.] {
        let u = side * edge;
        for v in [front + 0.15, -l / 6., l / 6., back - 0.15] {
            let head = point(u, 2.2, v);
            b.rod(Mat::STEEL, point(u, 1.04, v), head, 0.07, SKIN, 0.);
            for reach in [side * (wide - 0.15), u, side * edge * 0.45] {
                let foot = at(reach, v);
                b.rod(Mat::STEEL, head, foot, 0.025, SKIN, 0.);
            }
        }
        panes(b, s, u, front + 0.15, back - 0.15, &|_| 2.2, SKIN);
    }
    for u in [-0.6, 0.6] {
        (s.block)(Mat::LAMP, u, height(u) - 0.1, front + 1.2, 0.14, 0.05, 1.3, 0xf3f4e6);
    }
    board(b, e, s, 2.45, front + 0.12);
}
