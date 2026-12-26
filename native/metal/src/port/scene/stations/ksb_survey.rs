//! The Suin-Bundang Line from Seoul Forest to Guryong: what stands in the
//! ticket halls, and the exits of Hanti, Guryong and Apgujeong Rodeo. The walls
//! of k1n_survey.rs say where there is room. Colours and kinds of things are
//! read off the photographs named at each piece. Where a piece stands and how
//! large it is are estimates. The words and pictures are our own.
use super::canopies::vendors;
use super::exit_form::{Site, TINTED, stone_posts};
use super::hall_fittings::print;
use super::k1n_survey::Face::{self, *};
use super::k1n_survey::{Room, Spot};
use super::line2_halls::Upper;
use crate::canvas::{Pen, css};
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{rect, write};
use crate::scene::exit_shape::{panes, prism};
use crate::scene::geometry::Batch;
use crate::scene::subway_entrances::Entrance;

/// Called when the common hall stands.
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if WEB_LOOK || b.course.line.code != "Kd" || upper.hall.windows.is_some() || upper.hall.doors {
        return;
    }
    let build = match id {
        "K211" => seoul_forest,
        "K212" => apgujeong,
        "K213" => gangnam_office,
        "K215" => seolleung,
        "K216" => hanti,
        "K218" => guryong,
        _ => return,
    };
    let mut room = Room::new(b, upper);
    // Beside the way down nobody could reach them.
    for face in [Left, Right] {
        room.reserve(face, [-60., -7.2]);
    }
    if id == "K211" {
        potted_trees(b, upper);
    }
    build(&mut room);
}
fn seoul_forest(room: &mut Room) {
    // 37166.
    room.adjuster(Left, -1.65);
    // Snacks and two cases of drinks (37164, 46033).
    row(room, Left, 13., &[0xc9cdd0, 0xb4b7b9, 0xb4b7b9]);
    // 29601, 46030, 53941.
    stand(room, Right, 2.7, 2.5, |s| notices(s, "#2a5fa8", 0x2a5fa8));
    // 34859, 46030.
    shop(room, End, 0., 2.4, "#c0562e", 0xaeb3b5);
    // 33393, 37162.
    if let Some(s) = room.slot(End, -3., 0.9) {
        s.timetable("#7fa3b4");
    }
}
fn apgujeong(room: &mut Room) {
    // 40079.
    room.adjuster(Left, -1.65);
    // The cash corner, cards beside it and deposits paid back (40077).
    stand(room, Left, 12.4, 0.84, |s| s.cabinet(0xf0f0ee, "#3a4a6a", "교통카드 판매"));
    stand(room, Left, 13.4, 0.84, |s| s.cabinet(0x9a9d9f, "#24509a", "보증금 환급기"));
    if let Some(s) = room.slot(End, 0., 2.) {
        s.shop(2., "#22409a", "현금 지급기", 0x2a4aa0);
    }
    // 40076.
    stand(room, Right, 2.7, 1.2, |s| s.doorway(0x8f9698, "수유방"));
}
fn gangnam_office(room: &mut Room) {
    // 27953.
    row(room, Left, 13., &[0xb4b7b9]);
    if let Some(s) = room.slot(End, 0., 0.9) {
        s.timetable("#c9ccd2");
    }
}
fn seolleung(room: &mut Room) {
    // 2803.
    room.adjuster(Left, -1.65);
    // 53762.
    shop(room, End, 0., 2.6, "#1d1f22", 0x24262a);
}
fn hanti(room: &mut Room) {
    // 40070.
    room.adjuster(Left, -1.65);
    // 23454, 30482.
    stand(room, Right, 2.7, 3., wide_plan);
    // 40069.
    stand(room, Left, 13., 1.9, |s| notices(s, "#5c6164", 0xaeb3b5));
    // Household goods behind dark slats (23449, 23450, 26763).
    if let Some(s) = room.slot(End, 0., 2.6) {
        s.shop(2.6, "#24262a", "생활 잡화", 0x2c2e33);
    }
    // 40068.
    stand(room, End, 3., 0.5, |s| s.phone(0., 0xb9bfc2));
}
fn guryong(room: &mut Room) {
    // 40047.
    room.adjuster(Left, -1.65);
    // 40048.
    stand(room, Right, 2.7, 2.5, |s| notices(s, "#5c6164", 0xaeb3b5));
    // The chairs and the telephone hang on one wall (40044).
    stand(room, Left, 13., 1.55, chairs);
    stand(room, End, 1.2, 0.5, |s| s.phone(0., 0xb9bfc2));
    // 40046.
    if let Some(s) = room.slot(End, -0.6, 0.9) {
        s.timetable("#e4e8ea");
    }
}

fn stand(room: &mut Room, face: Face, near: f64, wide: f64, draw: impl Fn(&Spot)) {
    if let Some(s) = room.slot(face, near, wide) {
        draw(&s);
    }
}
fn shop(room: &mut Room, face: Face, near: f64, wide: f64, board: &str, frame: u32) {
    let Some(s) = room.slot(face, near, wide) else { return };
    s.shop(wide, board, "편의점", frame);
}
/// Vending machines side by side, as many of them as find room.
fn row(room: &mut Room, face: Face, near: f64, colors: &[u32]) {
    for n in (1..=colors.len()).rev() {
        let Some(s) = room.slot(face, near, 1.24 * n as f64) else { continue };
        let side = if face == Left { 1. } else { -1. };
        // One alone or a pair stands off the place it is given, see `vendors`.
        let shift = if n == 1 { 0.62 } else { 0. };
        vendors(s.b, s.at + shift, s.line + side * 0.41, s.y, side, &colors[..n], false);
        return;
    }
}
/// Trees in white and black pots before the wall of coloured lines (46034).
fn potted_trees(b: &Batch, upper: &Upper) {
    let hall = upper.hall;
    let half = (hall.right - hall.left) / 2.;
    // They need the floor behind the stairs, as the picture does.
    if hall.rear.is_some() || hall.moving.is_some() || half < 4. || hall.well[0] - hall.a < 1.8 {
        return;
    }
    for k in [-0.62, -0.38, 0.3, 0.52, 0.72] {
        Spot { b, y: hall.y, face: Start, at: (hall.left + hall.right) / 2. + k * half, line: hall.a }.plant();
    }
}
/// Five posters behind glass under a coloured head.
fn notices(s: &Spot, head: &str, frame: u32) {
    let key = print(s.b, &format!("Bundang notices {head}"), 1024., 480., 1., |p| {
        rect(p, "#50555a", 0., 0., 1024., 480.);
        rect(p, head, 0., 0., 1024., 84.);
        write(p, "알림판", 512., 44., 50., 400., "#fff", 700);
        for i in 0..5 {
            let x = 22. + f64::from(i) * 198.;
            rect(p, ["#e8eef0", "#4fa3a0", "#7a4a78", "#d98a3c", "#f3f3ee"][i as usize], x, 104., 188., 354.);
            rect(p, "#f7f8f7", x + 16., 210., 156., 150.);
            for j in 0..5 {
                rect(p, "#7d868c", x + 28., 226. + f64::from(j) * 24., 130. - f64::from((i + j) % 3) * 26., 8.);
            }
            rect(p, "#3b4a5c", x + 24., 128., 120. + f64::from(i % 2) * 20., 26.);
            rect(p, "#3b4a5c", x + 24., 168., 96., 12.);
        }
    });
    s.block(Mat::PAINT, [0., 1.52, 0.], [1.86, 0.92, 0.06], frame);
    s.face(key, [0., 1.52, 0.066], [1.8, 0.844]);
}
/// Yellow sheets with the station, the streets around and the exits under one
/// dark head. Black strips lead down from it to the skirting.
fn wide_plan(s: &Spot) {
    let key = print(s.b, "Hanti wide plan", 1200., 560., 1., |p| {
        rect(p, "#c3c7c8", 0., 0., 1200., 560.);
        rect(p, "#4a4d50", 8., 8., 1184., 92.);
        write(p, "종합안내도", 330., 56., 52., 340., "#e6b23c", 700);
        let yellow = "#dfa83a";
        for [x, w] in [[8., 170.], [186., 220.], [414., 130.], [552., 390.], [950., 242.]] {
            rect(p, yellow, x, 108., w, 444.);
        }
        // The levels of the station.
        for i in 0..4 {
            rect(p, "#7d6a45", 220. + f64::from(i) * 12., 190. + f64::from(i) * 62., 130., 22.);
        }
        // Streets.
        for i in 0..4 {
            rect(p, "#a8712a", 552., 150. + f64::from(i) * 104., 390., if i == 1 { 14. } else { 6. });
            rect(p, "#a8712a", 600. + f64::from(i) * 92., 108., if i == 2 { 14. } else { 6. }, 444.);
        }
        rect(p, "#7f9a45", 830., 440., 90., 96.);
        for i in 0..4 {
            let y = 170. + f64::from(i) * 98.;
            write(p, ["5", "6", "7", "8"][i as usize], 978., y, 40., 40., "#3a2f1c", 700);
            for j in 0..3 {
                rect(p, "#6b5426", 1010., y - 18. + f64::from(j) * 16., 150. - f64::from((i + j) % 3) * 34., 6.);
            }
        }
        for i in 0..16 {
            rect(p, "#6b5426", 430., 150. + f64::from(i) * 24., 96. - f64::from(i % 3) * 18., 6.);
        }
    });
    s.block(Mat::STEEL, [0., 1.52, 0.], [2.92, 1.4, 0.05], 0xc3c7c8);
    s.face(key, [0., 1.52, 0.056], [2.88, 1.344]);
    for u in [-1.1, 0., 1.1] {
        s.block(Mat::PAINT, [u, 0.48, 0.], [0.07, 0.7, 0.012], 0x26272a);
    }
}
/// Three shells of reddish wood on a beam.
fn chairs(s: &Spot) {
    s.block(Mat::STEEL, [0., 0.32, 0.32], [1.46, 0.06, 0.06], 0x6f7578);
    for k in [-0.5, 0.5] {
        s.block(Mat::STEEL, [k, 0.16, 0.2], [0.06, 0.32, 0.3], 0x6f7578);
    }
    for k in [-0.5, 0., 0.5] {
        s.block(Mat::PAINT, [k, 0.42, 0.14], [0.44, 0.04, 0.42], 0xa9502c);
        s.block(Mat::PAINT, [k, 0.66, 0.1], [0.42, 0.44, 0.04], 0xb0552f);
    }
}

/// Whether the exit brings a roof from here, see `own_hood` in line2_mouths.rs.
pub fn own(e: &Entrance) -> bool {
    !WEB_LOOK && matches!((e.station, e.exit), ("한티", "3" | "4" | "7" | "8") | ("구룡", "4" | "5") | ("압구정로데오", "7"))
}
pub fn hood(b: &Batch, e: &Entrance, s: &Site) {
    match e.station {
        "한티" => louvres(b, e, s),
        "구룡" => rounded(b, e, s),
        _ => scrolls(b, e, s),
    }
}
/// Hanti: a frame of pale metal with slats above the glass, panes between
/// close beams and a solid lip that rises over the steps on two struts (20789,
/// 20790, 23336, 23443, 27078, 30481).
fn louvres(b: &Batch, e: &Entrance, s: &Site) {
    const TOP: f64 = 2.86;
    const GLASS: f64 = 1.9;
    const METAL: u32 = 0xc0c1be;
    let (point, block) = (s.point, s.block);
    let (front, back) = (-e.length / 2., e.length / 2.);
    let line = e.width / 2. - 0.13;
    let from = front + 0.7;
    let (long, mid) = (back - from, (from + back) / 2.);
    stone_posts(b, e, s);
    let parts = js::max(1., js::round(long / 1.5));
    for side in [-1., 1.] {
        let x = side * line;
        block(Mat::PAINT, x, (1.03 + TOP) / 2., from, 0.26, TOP - 1.03, 0.36, METAL);
        panes(b, s, x, from + 0.18, back, &|_| GLASS, METAL);
        for i in js::range_to(1., parts) {
            let v = js::min(back - 0.05, from + long * i / parts);
            block(Mat::PAINT, x, (GLASS + TOP) / 2., v, 0.08, TOP - GLASS, 0.1, METAL);
        }
        for h in js::upto(GLASS + 0.06, TOP - 0.1, 0.115) {
            block(Mat::PAINT, x, h, mid, 0.1, 0.022, long, METAL);
        }
        block(Mat::PAINT, x, TOP, mid, 0.18, 0.14, long, METAL);
    }
    let rows = js::max(2., js::round(long / 0.8));
    for i in js::range_to(1., rows) {
        block(Mat::PAINT, 0., TOP, js::min(back - 0.05, from + long * i / rows), 2. * line, 0.1, 0.09, METAL);
    }
    // One dark duct runs down the middle.
    block(Mat::PAINT, 0., TOP - 0.02, mid, 0.2, 0.12, long, 0x606367);
    let sky = |u: f64, v: f64| point(u, TOP + 0.075, v);
    b.quad(Mat::GLASS, sky(-line, from), sky(-line, back), sky(line, back), sky(line, from), 0xd3dcdc, 1.);
    // The lip.
    let u = e.width / 2. + js::max(0., js::min(0.2, js::min(e.apron[0], e.apron[1])));
    let tip = front - js::max(0., js::min(0.9, e.apron[2] - 0.3));
    let ring = |v: f64, low: f64, high: f64| [[-u, low, v], [u, low, v], [u, high, v], [-u, high, v]];
    prism(b, s, Mat::PAINT, ring(tip, 3.26, 3.4), ring(from + 0.2, TOP - 0.06, TOP + 0.16), 0xc9cac7);
    let hold = front - 0.4 * (front - tip);
    let under = 3.26 - (3.26 - TOP + 0.06) * (hold - tip) / (from + 0.2 - tip);
    for side in [-1., 1.] {
        b.rod(Mat::PAINT, point(side * line, 1.5, front + 0.3), point(side * line, under, hold), 0.045, METAL, 0.);
    }
}
/// Guryong: a broad pale frame with round shoulders, green panes on ribs that
/// follow the stairs down and a dark strip along the crown (3741, 20851).
fn rounded(b: &Batch, e: &Entrance, s: &Site) {
    const BASE: f64 = 1.03;
    const SHOULDER: f64 = 2.15;
    const BEND: f64 = 0.75;
    const WIDE: f64 = 0.2;
    const PARTS: i32 = 5;
    let point = s.point;
    let (front, back) = (-e.length / 2., e.length / 2.);
    let line = e.width / 2. - 0.13;
    // Corners from the left foot over the crown to the right one, `out` farther out.
    let outline = |out: f64| {
        let r = BEND + out;
        let left = (0..=PARTS).map(|i| {
            let t = PI / 2. * f64::from(i) / f64::from(PARTS);
            [-(line - BEND) - r * js::cos(t), SHOULDER + r * js::sin(t)]
        });
        let mut all = vec![[-line - out, BASE]];
        all.extend(left);
        let right: Vec<[f64; 2]> = all.iter().rev().map(|&[u, h]| [-u, h]).collect();
        all.extend(right);
        all
    };
    stone_posts(b, e, s);
    let (inner, outer) = (outline(0.), outline(js::min(WIDE, 0.13 + js::min(e.apron[0], e.apron[1]))));
    let (near, far) = (front - 0.04, front + 0.5);
    for i in 0..inner.len() - 1 {
        let ring = |v: f64| [inner[i], outer[i], outer[i + 1], inner[i + 1]].map(|[u, h]| [u, h, v]);
        prism(b, s, Mat::PAINT, ring(near), ring(far), 0xc8cbca);
    }
    let rows = js::max(2., js::round((back - far) / 0.8));
    // The crown comes down with the stairs, the feet stay on the wall.
    let at = |i: f64, [u, h]: [f64; 2]| {
        let k = 1. - 0.42 * js::pow(i / rows, 1.6);
        point(u, BASE + (h - BASE) * k, far + (back - far) * i / rows)
    };
    let crown = inner.len() / 2 - 1;
    for i in js::range(0., rows) {
        for j in 0..inner.len() - 1 {
            let (p, q) = (inner[j], inner[j + 1]);
            let (key, color) = if j == crown { (Mat::PAINT, 0x69716f) } else { (TINTED, 0x86ada2) };
            super::k7_survey::both(b, key, [at(i, p), at(i + 1., p), at(i + 1., q), at(i, q)], color);
        }
    }
    for i in js::range_to(0., rows) {
        for j in 0..inner.len() - 1 {
            b.rod(Mat::PAINT, at(i, inner[j]), at(i, inner[j + 1]), 0.03, 0x606a67, 0.);
        }
    }
}
/// Apgujeong Rodeo, exit 7: panes on white beams, black scrolls on the white
/// frame round the mouth (20848). The scrolls are our own.
fn scrolls(b: &Batch, e: &Entrance, s: &Site) {
    const TOP: f64 = 2.94;
    const HIGH: f64 = 0.36;
    const WHITE: u32 = 0xe9ebea;
    let (point, block) = (s.point, s.block);
    let (front, back) = (-e.length / 2., e.length / 2.);
    let line = e.width / 2. - 0.13;
    let from = front + 0.24;
    let (long, mid) = (back - from, (from + back) / 2.);
    let across = print(b, "Rodeo scrolls across", 1024., 128., 0.92, |p| curls(p, 8, false));
    let up = print(b, "Rodeo scrolls up", 128., 768., 0.92, |p| curls(p, 6, true));
    block(Mat::PAINT, 0., TOP - HIGH / 2. + 0.1, front + 0.12, e.width, HIGH, 0.24, WHITE);
    block(across, 0., TOP - HIGH / 2. + 0.1, front - 0.005, e.width - 0.04, HIGH - 0.03, 0.008, 0xffffff);
    let (low, high) = (1.03, TOP - HIGH + 0.1);
    for side in [-1., 1.] {
        let x = side * (e.width / 2. - 0.16);
        block(Mat::BASE, x, 0.515, front + 0.12, 0.36, 1.03, 0.3, 0xc4c1ba);
        block(Mat::PAINT, x, (low + high) / 2., front + 0.12, 0.3, high - low, 0.24, WHITE);
        block(up, x, (low + high) / 2., front - 0.005, 0.27, high - low - 0.02, 0.008, 0xffffff);
        panes(b, s, side * line, from, back, &|_| TOP - 0.1, WHITE);
        block(Mat::PAINT, side * line, TOP - 0.05, mid, 0.1, 0.12, long, WHITE);
    }
    let rows = js::max(2., js::round(long / 0.9));
    for i in js::range_to(1., rows) {
        block(Mat::PAINT, 0., TOP - 0.05, js::min(back - 0.05, from + long * i / rows), 2. * line, 0.1, 0.07, WHITE);
    }
    let sky = |u: f64, v: f64| point(u, TOP + 0.02, v);
    b.quad(Mat::GLASS, sky(-line, from), sky(-line, back), sky(line, back), sky(line, from), 0xd6e2e4, 1.);
}
/// Black rings and hooks on white, `n` cells of 128 pixels in a row.
fn curls(p: &Pen, n: u32, up: bool) {
    let long = f64::from(n) * 128.;
    let (w, h) = if up { (128., long) } else { (long, 128.) };
    rect(p, "#f1f2f0", 0., 0., w, h);
    p.set_stroke_style(css("#1c1d1f"));
    for i in 0..n {
        let c = f64::from(i) * 128. + 64.;
        let (x, y) = if up { (64., c) } else { (c, 64.) };
        let turn = PI * 0.5 * f64::from(i % 4);
        for (r, wide, sweep) in [(50., 11., 1.45), (31., 8., 1.6), (13., 9., 2.)] {
            p.set_line_width(wide);
            p.begin_path();
            p.arc(x, y, r, turn, turn + PI * sweep);
            p.stroke();
        }
    }
}
