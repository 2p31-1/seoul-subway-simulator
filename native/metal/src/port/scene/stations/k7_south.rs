//! Line 7 from Banpo to Jangseungbaegi: parts found by comparing the stations
//! with their photographs. Numbers are photographs in the ledger. Pieces along
//! the walls of a hall are placed by `Room` in k7_survey.rs. Places and sizes
//! are estimates, words are our own.
use super::exit_form::{Glaze, Site, TINTED};
use super::hall_fittings::print;
use super::k7_east::{bulletin, cash_machine, certificates, snack_machine};
use super::k7_river::booth_pillar;
use super::k7_survey::{Face::*, Room, Spot, both};
use super::line2_halls::Upper;
use crate::geom::Vector3;
use crate::js;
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
    // 27410, 37708.
    if matches!(id, "733" | "735") {
        booth_pillar(b, upper.hall);
    }
    if id == "735" {
        naebang(&mut Room::new(b, upper));
    }
}

/// Naebang.
fn naebang(room: &mut Room) {
    // 37703.
    if let Some(s) = room.slot(End, 0., 0.5) {
        s.phone(0.);
    }
    // 37702, 37707.
    if let Some(s) = room.slot(Right, -8.5, 2.3) {
        library_house(&s);
    }
    if let Some(s) = room.slot(Right, -7.4, 1.) {
        snack_machine(&s);
    }
    // 37701.
    if let Some(s) = room.hang(Left, -8.5, 1.5) {
        bulletin(&s);
    }
    // 37700.
    if let Some(s) = room.slot(Left, -10., 0.9) {
        cash_machine(&s);
    }
    // 37699. 개찰구 안쪽의 벽은 계단이라 개찰구 곁에 둔다. 자리는 추정이다.
    if let Some(s) = room.slot(Left, -1.65, 1.4) {
        certificates(&s);
    }
}
/// A library without a keeper in the shape of a white house (37702, 37707).
fn library_house(s: &Spot) {
    const BODY: u32 = 0xf0f1ef;
    const DEEP: f64 = 0.84;
    let title = print(s.b, "Naebang library", 768., 96., 1., |p| {
        rect(p, "#f0f1ef", 0., 0., 768., 96.);
        write(p, "무인 도서관", 384., 50., 62., 700., "#2b2e33", 700);
    });
    s.block(Mat::PAINT, [0., 1.05, 0.02], [2.2, 2.1, DEEP - 0.02], BODY);
    // Two slopes and the gables at both ends of the wall side.
    let at = |u: f64, h: f64, out: f64| {
        let [d, x] = s.place(u, out);
        s.b.coord(d, x, s.y + h)
    };
    let (low, high, ridge) = (2.1, 2.5, DEEP / 2.);
    for out in [0.02, DEEP] {
        both(s.b, Mat::PAINT, [at(-1.1, low, out), at(1.1, low, out), at(1.1, high, ridge), at(-1.1, high, ridge)], BODY);
    }
    for u in [-1.1, 1.1] {
        both(s.b, Mat::PAINT, [at(u, low, 0.02), at(u, low, DEEP), at(u, high, ridge), at(u, high, ridge)], BODY);
    }
    s.block(Mat::RUBBER, [-0.1, 1., DEEP], [1.7, 1.7, 0.006], 0x24282b);
    s.block(Mat::LIGHT, [-0.62, 1.2, DEEP + 0.006], [0.44, 0.7, 0.006], 0x8fc4dc);
    for row in 0..4 {
        let h = 0.4 + f64::from(row) * 0.38;
        s.block(Mat::PAINT, [0.24, h, DEEP + 0.006], [0.74, 0.3, 0.006], 0xe6ece8);
    }
    s.block(Mat::PAINT, [0.68, 1., DEEP + 0.006], [0.08, 1.7, 0.01], 0x2fa45a);
    s.face(title, [0., 1.98, DEEP + 0.008], [1.7, 0.2]);
}

/// Tiles of the stairs: brown grey stone at Banpo (27432), white at Naebang
/// (31666), cream at Isu (43085, 43105, 43106), green at Namseong (1138), pale
/// pink at Sangdo (18569, 23807), white at Jangseungbaegi (18570).
pub fn lining(station: &str, exit: &str) -> Option<u32> {
    if WEB_LOOK {
        return None;
    }
    match (station, exit) {
        ("반포", "2") => Some(0xa0968a),
        ("내방", "4") => Some(0xd6dbd9),
        ("이수", "4" | "5") => Some(0xd6cdb4),
        ("남성", "2") => Some(0xa3b27c),
        ("상도", "1" | "3") => Some(0xcfbfb3),
        ("장승배기", "1" | "6") => Some(0xd3d5d1),
        _ => None,
    }
}

/// Exits with a roof of this file.
pub fn own_roof(station: &str, exit: &str) -> bool {
    !WEB_LOOK && matches!((station, exit), ("반포", "6") | ("이수", "6" | "12") | ("총신대입구", "3") | ("상도", "4" | "5") | ("숭실대입구", "4"))
}
pub fn roof(b: &Batch, e: &Entrance, s: &Site) {
    if e.station == "숭실대입구" { white_roof(b, e, s) } else { bent_steel(b, e, s) }
}
/// How far a roof runs out on a side where `apron` leaves room.
pub(super) fn over(e: &Entrance, side: usize, most: f64) -> f64 {
    js::max(0.02, js::min(most, e.apron[side] - 0.1))
}
/// Dark name board under the front edge. The pillar of the photographs does not
/// find room on every street.
pub(super) fn board(b: &Batch, e: &Entrance, s: &Site, h: f64, v: f64) {
    let yellow = e.station == "상도" && e.exit == "4";
    let (ground, ink, number) = if yellow { ("#f2d21f", "#1d1d1b", "#1d1d1b") } else { ("#2b2c2f", "#f8f7ee", "#ffca34") };
    let sign = print(b, &format!("Line 7 roof board {}", e.node), 512., 96., 0.95, |p| {
        rect(p, ground, 0., 0., 512., 96.);
        write(p, e.station, 190., 50., 62., 300., ink, 700);
        write(p, e.exit, 430., 50., 74., 90., number, 700);
    });
    (s.block)(sign, 0., h, v, 1.6, 0.3, 0.03, 0xffffff);
}

/// Steel roof that runs level over the mouth and bends down along the stairs,
/// on leaning posts between tall panes. Isu (43082, 43088, 43095), exit 3
/// of Chongsin (43103) and Sangdo (20766, 28437) have a strip of turquoise panes in the middle, Banpo rows of
/// lamps (18951, 20802).
fn bent_steel(b: &Batch, e: &Entrance, s: &Site) {
    const ROWS: usize = 10;
    const THICK: f64 = 0.14;
    const LOWER: u32 = 0x858983;
    const UPPER: u32 = 0x9d978d;
    const POST: u32 = 0x7d7a74;
    const STRIP: f64 = 0.46;
    let point = s.point;
    let (w, l) = (e.width, e.length);
    let (front, back) = (-l / 2., l / 2.);
    let edge = w / 2. - 0.13;
    let (lo, hi) = (-w / 2. - over(e, 0, 0.3), w / 2. + over(e, 1, 0.3));
    let tip = front - js::max(0.2, js::min(1.1, e.apron[2] - 0.3));
    let end = back + js::max(0.02, js::min(0.2, e.apron[3] - 0.1));
    let lit = e.station == "반포";
    let height = |v: f64| {
        let t = js::max(0., (v - front) / (end - front));
        1.3 + 1.6 * js::sqrt(js::max(0., 1. - js::pow(0.94 * t, 2.2))) + 0.1 * js::max(0., front - v)
    };
    let line = |i: usize| if i == 0 { tip } else { front + (end - front) * (i - 1) as f64 / (ROWS - 1) as f64 };
    for i in 0..ROWS {
        let (near, far) = (line(i), line(i + 1));
        let strip = |mat: Mat, [u, v]: [f64; 2], up: f64, color: u32| {
            let (h, k) = (height(near) + up, height(far) + up);
            both(b, mat, [point(u, h, near), point(v, h, near), point(v, k, far), point(u, k, far)], color);
        };
        let open = !lit && (2..8).contains(&i);
        let parts = if open { vec![[lo, -STRIP], [STRIP, hi]] } else { vec![[lo, hi]] };
        for part in parts {
            strip(Mat::STEEL, part, 0., LOWER);
            strip(Mat::STEEL, part, THICK, UPPER);
        }
        // Edges along both sides, and round the panes.
        let sides = if open { vec![lo, -STRIP, STRIP, hi] } else { vec![lo, hi] };
        for u in sides {
            let (h, k) = (height(near), height(far));
            both(b, Mat::STEEL, [point(u, h, near), point(u, k, far), point(u, k + THICK, far), point(u, h + THICK, near)], UPPER);
        }
        if open {
            strip(TINTED, [-STRIP, STRIP], THICK / 2., 0x4cbfb4);
            let h = height(far) + THICK / 2.;
            b.rod(Mat::STEEL, point(-STRIP, h, far), point(STRIP, h, far), 0.03, POST, 0.);
        }
    }
    for v in [tip, end] {
        let h = height(v);
        both(b, Mat::STEEL, [point(lo, h, v), point(hi, h, v), point(hi, h + THICK, v), point(lo, h + THICK, v)], UPPER);
    }
    let teal = if lit { None } else { Some(Glaze { roof: 0x8fc4be, side: Some(0x8fc4be) }) };
    let glazed = Site { glaze: teal, ..*s };
    for u in [-edge, edge] {
        panes(b, &glazed, u, front + 0.3, back - 0.1, &|v| height(v) - 0.01, POST);
        let v = tip + 0.25;
        b.rod(Mat::STEEL, point(u, 1.04, front + 0.55), point(u, height(v), v), 0.07, POST, 0.15);
    }
    // The far end closes with glass.
    let v = back - 0.1;
    let (pane, tone) = glazed.pane(glazed.glaze.map(|g| g.roof), 0xa9c4c4);
    both(b, pane, [point(-edge, 1.05, v), point(edge, 1.05, v), point(edge, height(v), v), point(-edge, height(v), v)], tone);
    if lit {
        for i in 0..6 {
            let v = front + 0.4 + f64::from(i) * 0.75;
            (s.block)(Mat::LAMP, 0., height(v) - 0.06, v, w * 0.62, 0.03, 0.08, 0xf3f4e6);
        }
    } else {
        for v in [front - 0.1, front + 1.5, front + 3.1] {
            for u in [-0.95, 0.95] {
                (s.block)(Mat::LAMP, u, height(v) - 0.05, v, 0.2, 0.03, 0.2, 0xf3f4e6);
            }
        }
    }
    if e.station == "상도" && e.exit == "4" {
        board(b, e, s, height(tip) + 0.1, tip - 0.03);
    } else {
        board(b, e, s, height(front) - 0.22, front + 0.12);
    }
}

/// Exit 4 of Soongsil University: a white roof with rounded edges on a lattice
/// of thin tubes, over tall panes (20765).
fn white_roof(b: &Batch, e: &Entrance, s: &Site) {
    const LOW: f64 = 2.62;
    const EAVE: f64 = 2.92;
    const TOP: f64 = 3.14;
    const SHEET: u32 = 0xe9eae6;
    const TUBE: u32 = 0xb9bdbb;
    let point = s.point;
    let (w, l) = (e.width, e.length);
    let (front, back) = (-l / 2., l / 2.);
    let edge = w / 2. - 0.13;
    let (lo, hi) = (-w / 2. - over(e, 0, 0.35), w / 2. + over(e, 1, 0.35));
    let tip = front - js::max(0.2, js::min(0.8, e.apron[2] - 0.3));
    let end = back + js::max(0.02, js::min(0.3, e.apron[3] - 0.1));
    let line = [(lo, EAVE), (lo + 0.08, EAVE + 0.13), (lo + 0.3, TOP), (hi - 0.3, TOP), (hi - 0.08, EAVE + 0.13), (hi, EAVE)];
    for pair in line.windows(2) {
        let [(u, h), (v, k)] = [pair[0], pair[1]];
        both(b, Mat::PAINT, [point(u, h, tip), point(v, k, tip), point(v, k, end), point(u, h, end)], SHEET);
        for at in [tip, end] {
            both(b, Mat::PAINT, [point(u, EAVE, at), point(v, EAVE, at), point(v, k, at), point(u, h, at)], SHEET);
        }
    }
    both(b, Mat::PAINT, [point(lo, EAVE, tip), point(hi, EAVE, tip), point(hi, EAVE, end), point(lo, EAVE, end)], 0xb4bab6);
    let bar = |p: Vector3, q: Vector3| b.rod(Mat::PAINT, p, q, 0.022, TUBE, 0.);
    let (rows, columns) = (7., 3.);
    let (long, wide) = ((end - tip - 0.2) / rows, 2. * edge / columns);
    let foot = |i: f64, j: f64| point(-edge + j * wide, LOW, tip + 0.1 + i * long);
    for i in js::range(0., rows + 1.) {
        for j in js::range(0., columns + 1.) {
            if i < rows {
                bar(foot(i, j), foot(i + 1., j));
            }
            if j < columns {
                bar(foot(i, j), foot(i, j + 1.));
            }
            if i < rows && j < columns {
                let head = point(-edge + (j + 0.5) * wide, EAVE - 0.02, tip + 0.1 + (i + 0.5) * long);
                for (p, q) in [(i, j), (i + 1., j), (i, j + 1.), (i + 1., j + 1.)] {
                    bar(foot(p, q), head);
                }
            }
        }
    }
    for u in [-edge, edge] {
        panes(b, s, u, front + 0.1, back - 0.1, &|_| LOW, 0x9a9d9b);
        // Cross bars of the panes.
        for h in [1.55, 2.08] {
            b.rod(Mat::STEEL, point(u, h, front + 0.1), point(u, h, back - 0.1), 0.02, 0x9a9d9b, 0.);
        }
    }
    let v = back - 0.1;
    both(b, Mat::GLASS, [point(-edge, 1.05, v), point(edge, 1.05, v), point(edge, LOW, v), point(-edge, LOW, v)], 0xa9c4c4);
    board(b, e, s, LOW - 0.2, front + 0.12);
}
