//! Parts of the western stations of Line 5 that the shared plans lack: the
//! white boards over the platforms, the white beams over the gates, and what
//! sets single halls and columns apart. Banghwa to Hwagok so far.
//! What the parts are is read off the photographs named at each of them. Sizes
//! and where they stand are estimates.
use super::line2_halls::Upper;
use crate::canvas::{Align, Baseline, Font, Pen, canvas_map, css};
use crate::course::Platform;
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK, mat};
use crate::scene::concourse::{MOUTH_WIDTH, arrow, rect, write};
use crate::scene::geometry::*;
use crate::scene::korean_signs::station_font;
use std::sync::Arc;

const INK: &str = "#1d1c1f";
const PAPER: &str = "#f5f5f2";
const LONG: f64 = 1280.;
const DEEP: f64 = 208.;

/// What a board over the platform says.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Board {
    /// Korean and English names, nearest first.
    pub(super) names: &'static [(&'static str, &'static str)],
    /// The number stands in a disc on the white ground, not in a coloured panel.
    pub(super) disc: bool,
    /// Number of the platform at the other end.
    pub(super) number: Option<&'static str>,
}
pub(super) const GIMPO: (&str, &str) = ("김포공항", "Gimpo Int'l Airport");
pub(super) const KKACHISAN: (&str, &str) = ("까치산", "Kkachisan");
pub(super) const WANGSIMNI: (&str, &str) = ("왕십리", "Wangsimni");
pub(super) const GANGDONG: (&str, &str) = ("강동", "Gangdong");
pub(super) const HANAM: (&str, &str) = ("하남검단산", "Hanam Geomdansan");
pub(super) const MACHEON: (&str, &str) = ("마천", "Macheon");
pub(super) const BANGHWA: (&str, &str) = ("방화", "Banghwa");

/// `east` is the way to Hanam and Macheon. Those boards were read at every
/// station here: 5666 and 4549, 4548, 4461 and 41313, 4547, 4545, 4544, 4543.
/// Towards Banghwa only 5658, 5661 (Banghwa) and 41310 (Gimpo Airport) could be
/// read, the others are taken to match. Magok has the dark board (4546).
fn board_of(id: &str, east: bool) -> Option<Board> {
    let names: &[(&str, &str)] = match (id, east) {
        ("510", true) => &[KKACHISAN, ("여의도", "Yeouido"), WANGSIMNI, HANAM, MACHEON],
        ("510", false) => &[("방화(종착역)", "Banghwa (Terminal)")],
        ("511", true) => &[GIMPO, KKACHISAN, WANGSIMNI, HANAM, MACHEON],
        ("511", false) => &[BANGHWA],
        ("512", true) => &[("광화문", "Gwanghwamun"), ("종로3가", "Jongno 3(sam)-ga"), WANGSIMNI, HANAM, MACHEON],
        ("512", false) => &[("개화산", "Gaehwasan"), BANGHWA],
        ("513" | "515" | "517", true) => &[KKACHISAN, WANGSIMNI, GANGDONG, HANAM, MACHEON],
        ("516", true) => &[KKACHISAN, WANGSIMNI, ("천호", "Cheonho"), HANAM, MACHEON],
        ("513" | "515" | "516" | "517", false) => &[GIMPO, BANGHWA],
        _ => return super::k5_west::board_of(id, east),
    };
    let number = (id == "510").then_some(if east { "1" } else { "4" });
    Some(Board { names, disc: matches!(id, "510" | "516" | "517"), number })
}
fn text(p: &Pen, t: &str, [x, y, size, wide]: [f64; 4], weight: u16, color: &str) {
    p.set_font(Font::new(station_font(false, t), weight, size));
    p.set_fill_style(css(color));
    p.set_text_align(Align::Center);
    p.set_text_baseline(Baseline::Middle);
    p.fill_text(t, x, y, wide);
}
/// `to` is the side of the train as the reader sees it, -1 for the left.
fn paint_board(p: &Pen, board: &Board, line: &str, to: f64) {
    const NEAR: f64 = 196.;
    let mid = DEEP / 2.;
    rect(p, PAPER, 0., 0., LONG, DEEP);
    let end = LONG / 2. + to * (LONG - NEAR) / 2.;
    if !board.disc {
        rect(p, line, end - NEAR / 2., 0., NEAR, DEEP);
    }
    p.set_fill_style(css(line));
    p.begin_path();
    p.arc(end, mid, 70., 0., PI * 2.);
    p.fill();
    if !board.disc {
        p.set_stroke_style(css("#ffffff"));
        p.set_line_width(7.);
        p.stroke();
    }
    text(p, "5", [end, mid + 5., 104., 90.], 700, "#ffffff");
    let far = if board.number.is_some() { 176. } else { 30. };
    if let Some(number) = board.number {
        let x = LONG / 2. - to * (LONG - far) / 2.;
        rect(p, line, x - far / 2., 140., far, DEEP - 140.);
        text(p, &format!("{number}번"), [x, 74., 92., far - 20.], 700, INK);
        text(p, "승강장", [x, 176., 42., far - 20.], 600, "#ffffff");
    }
    // The names stand in the same order on both faces.
    let from = if to < 0. { NEAR } else { far } + 14.;
    let room = LONG - NEAR - far - 28.;
    // Long names are printed narrower, none takes less than three letters.
    let share = |name: &str| js::max(3., js::min(4.2, name.chars().count() as f64)) + 0.6;
    let unit = room / board.names.iter().map(|n| share(n.0)).sum::<f64>();
    let mut left = from;
    for (i, &(name, en)) in board.names.iter().enumerate() {
        let wide = share(name) * unit;
        if i > 0 {
            text(p, "·", [left, 84., 60., 24.], 700, INK);
        }
        text(p, name, [left + wide / 2., 84., 68., wide - 26.], 700, INK);
        text(p, en, [left + wide / 2., 154., 31., wide - 14.], 500, INK);
        left += wide;
    }
}
/// White board across a platform on side `s` of its track, hung from
/// `ceiling` on two thin rods. `ahead` is the direction of the trains there and
/// `turn` counts the boards. False where the station has another one.
pub fn boarding(b: &Batch, st: &Platform, [d, x, h]: [f64; 3], ceiling: f64, s: f64, ahead: f64, turn: f64) -> bool {
    const WIDE: f64 = 2.6;
    let line = &b.course.line;
    let id = &*st.stop.code;
    // At Balsan they take turns with the boards to the exits (907), at Achasan,
    // Gil-dong, Myeongil and Godeok that is an estimate.
    if WEB_LOOK || !line.code.starts_with("K5") || matches!(id, "515" | "545" | "549" | "551" | "552") && turn % 2. != 0. {
        return false;
    }
    let east = ahead > 0.;
    let Some(board) = board_of(id, east) else { return false };
    let print = |to: f64| {
        let name = format!("Line 5 board {id} {} {}", if east { "east" } else { "west" }, if to < 0. { "left" } else { "right" });
        let key = mat(&name);
        if !b.kit.has(key) {
            b.kit.sign(&name, &Arc::new(canvas_map(LONG, DEEP, |p, _, _| paint_board(p, &board, &line.color, to))), 0.95);
        }
        b.own_sign(key);
        key
    };
    let high = WIDE * DEEP / LONG;
    b.box_(Mat::RUBBER, d, x, h, WIDE + 0.07, high + 0.07, 0.13, 0x25282b);
    // The train is on the left of the near face where the platform is on the right.
    let to = if s * b.layout_sign(d) > 0. { -1. } else { 1. };
    b.plate(print(to), d, x, h, WIDE, high, 0., 0.071 + b.print_gap(d), WHITE);
    b.plate(print(-to), d, x, h, WIDE, high, PI, 0.071 + b.print_gap(d), WHITE);
    let head = h + high / 2.;
    for off in [-0.8, 0.8] {
        b.box_(Mat::STEEL, d, x + off, (ceiling + head) / 2., 0.024, ceiling - head, 0.024, 0x2c2f32);
    }
    true
}

/// Halls whose beams are white, with the line in panels of its colour: 31858,
/// 41928 (Banghwa), 29847, 35018 (Gaehwasan), 41307, 41308 (Gimpo Airport),
/// 35014 (Songjeong), 38097 (Ujangsan), 31832 (Hwagok). Magok has dark ones
/// (28766, 29839, 31844).
pub fn white_beams(route: &str, id: &str) -> bool {
    !WEB_LOOK && route.starts_with("K5") && (matches!(id, "510" | "511" | "512" | "513" | "516" | "517") || super::k5_west::white_beam(id))
}
/// 1536 × 96, over the gates: a coloured middle between white ends (31857,
/// 31832, 41307). The departures hang before the middle.
pub fn gate_beam(p: &Pen, ends: [&str; 2], number: &str, line: &str) {
    rect(p, PAPER, 0., 0., 1536., 96.);
    rect(p, line, 548., 0., 440., 96.);
    for (end, s) in ends.into_iter().zip([-1., 1.]) {
        let at = |u: f64| 768. + s * u;
        p.set_fill_style(css(line));
        p.begin_path();
        p.arc(at(716.), 48., 37., 0., PI * 2.);
        p.fill();
        write(p, number, at(716.), 50., 54., 58., "#fff", 700);
        write(p, end, at(565.), 48., 48., 200., INK, 700);
        write(p, "타는 곳", at(383.), 36., 36., 140., INK, 700);
        write(p, "Tracks", at(383.), 71., 22., 120., INK, 500);
        arrow(p, at(272.), 48., 28., PI, INK);
    }
}

/// Columns of the platform at Banghwa: brushed steel up to a polished
/// neck, paler sheets above it, upright seams (808, 4549, 5657, 5666, 28399,
/// 33584). The name sheets lie 5 mm off the shaft, so all this stays within.
/// `beside` is false next to the stairs.
pub fn neck(b: &Batch, id: &str, i: f64, [d, x, f]: [f64; 3], radius: f64, top: f64, beside: bool) {
    const LOW: f64 = 1.84;
    const HIGH: f64 = 2.1;
    if WEB_LOOK || id != "510" || !b.course.line.code.starts_with("K5") || top < HIGH + 0.3 {
        return;
    }
    let sheet = |key: Mat, from: f64, to: f64, color: u32| b.hoop(key, d, x, f + (from + to) / 2., radius + 0.002, to - from, color);
    sheet(Mat::STEEL, 0.12, LOW, 0x9a9c9b);
    sheet(Mat::CHROME, LOW, HIGH, 0xe6e8e8);
    sheet(Mat::STEEL, HIGH, top - 0.1, 0xb9bbbb);
    for h in [LOW, HIGH] {
        b.hoop(Mat::STEEL, d, x, f + h, radius + 0.004, 0.014, 0x55585a);
    }
    let across = (radius + 0.0035) * 2.;
    for [w, l] in [[across, 0.008], [0.008, across]] {
        b.box_(Mat::STEEL, d, x, f + (0.12 + LOW) / 2., w, LOW - 0.12, l, 0x4d5052);
    }
    // White air cleaners stand by some of them (5658, 5660, 5661, 5664).
    if beside && i % 6. == 2. {
        let at = d - radius - 0.3;
        b.box_(Mat::PAINT, at, x, f + 0.82, 0.62, 1.56, 0.42, 0xeceeed);
        b.box_(Mat::RUBBER, at, x, f + 0.03, 0.56, 0.06, 0.36, 0x3b3f42);
        for h in js::range(0., 7.) {
            b.box_(Mat::PAINT, at, x, f + 0.34 + h * 0.07, 0.626, 0.02, 0.3, 0x9aa0a2);
        }
        b.box_(Mat::RUBBER, at, x, f + 1.42, 0.626, 0.1, 0.2, 0x23282c);
    }
}

/// Called when the common hall stands.
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if WEB_LOOK || !b.course.line.code.starts_with("K5") || upper.hall.windows.is_some() || upper.hall.doors {
        return;
    }
    super::k5_rooms::hall(b, id, upper);
    match id {
        "510" => {
            // 31858, 38148, 41930, 41931 and the door 41930.
            belt(b, upper, [0.78, 1.12], 0xc98a68);
            door_posts(b, upper, 0xc98a68);
        }
        // 36886. The band at the foot of the walls is in concourse.rs.
        "512" => door_posts(b, upper, 0xbf7a50),
        "515" => lamp_lattice(b, upper),
        // 35008, 35009.
        "517" => planks(b, upper),
        _ => super::k5_west::hall(b, id, upper),
    }
}
/// Band of tiles round the hall, `low` to `high` above the floor.
pub(super) fn belt(b: &Batch, upper: &Upper, [low, high]: [f64; 2], color: u32) {
    let hall = upper.hall;
    let y = hall.y;
    for (x, s) in [(hall.left, 1.), (hall.right, -1.)] {
        b.sweep(Mat::PAINT, hall.a, hall.z, &[P(x + s * 0.01, y + low), P(x + s * 0.01, y + high)], color, 1., 3.2);
    }
    let sheet = |d: f64, l: f64, r: f64| {
        if r > l + 0.02 {
            b.box_(Mat::PAINT, d, (l + r) / 2., y + (low + high) / 2., r - l, high - low, 0.02, color);
        }
    };
    sheet(hall.a, hall.left, hall.right);
    let mut from = hall.left;
    for x in hall.mouths.into_iter().chain([hall.right + MOUTH_WIDTH / 2.]) {
        sheet(hall.z, from, x - MOUTH_WIDTH / 2.);
        from = x + MOUTH_WIDTH / 2.;
    }
}
/// Tiles on both sides of the door of the staff room.
pub(super) fn door_posts(b: &Batch, upper: &Upper, color: u32) {
    let hall = upper.hall;
    for o in [-1.13, 1.13] {
        b.box_(Mat::PAINT, hall.z - 2.6 + o, hall.right - 0.025, hall.y + 1.32, 0.05, 2.64, 0.38, color);
    }
}
/// Around the gates of Balsan the ceiling is open and dark, with short tubes
/// set at angles between its beams (31840, 33578, 38107).
fn lamp_lattice(b: &Batch, upper: &Upper) {
    let hall = upper.hall;
    if hall.tall.is_some() || hall.high.is_some() {
        return;
    }
    let (left, right) = (hall.left, hall.right);
    let (u, v) = (js::max(hall.a + 0.3, hall.gate - 5.), js::min(hall.z - 3., hall.gate + 5.6));
    if v - u < 4. {
        return;
    }
    // Below the trays of the common lamps, which it hides.
    let lid = upper.top - 0.075;
    b.sweep(Mat::BASE, u, v, &[P(left, lid), P(right, lid)], 0x262b2e, 1., 3.2);
    for d in [u, v] {
        b.box_(Mat::PAINT, d, (left + right) / 2., upper.top - 0.08, right - left, 0.16, 0.06, 0xd8d8d3);
    }
    let rows = js::max(2., js::round((right - left) / 1.7));
    let steps = js::max(2., js::round((v - u) / 1.35));
    let (wide, long) = ((right - left) / rows, (v - u) / steps);
    for i in js::range(1., rows) {
        b.box_(Mat::PAINT, (u + v) / 2., left + i * wide, lid - 0.04, 0.05, 0.07, v - u, 0x5b6266);
    }
    for k in js::range(0., steps) {
        for i in js::range(0., rows) {
            let turn = if (k + i) % 2. == 0. { 0.6 } else { -0.6 };
            b.box_r(Mat::LAMP, u + (k + 0.5) * long, left + (i + 0.5) * wide, lid - 0.09, 0.055, 0.04, 1.2, 0xeef3ff, turn, 0., 0.);
        }
    }
}
/// Plain wooden benches along the left wall inside the gates.
fn planks(b: &Batch, upper: &Upper) {
    let hall = upper.hall;
    let (x, y) = (hall.left + 0.36, hall.y);
    for d in [hall.gate - 3.4, hall.gate - 5.5] {
        if d - 1. < hall.a || !(upper.bare)(d, 1., 0) {
            continue;
        }
        b.box_(Mat::PAINT, d, x, y + 0.43, 0.42, 0.06, 1.8, 0x9a6a42);
        for o in [-0.68, 0.68] {
            b.box_(Mat::STEEL, d + o, x, y + 0.2, 0.34, 0.4, 0.06, 0x8d9294);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boards_name_the_ways_apart() {
        for id in ["510", "511", "512", "513", "515", "516", "517"] {
            assert_ne!(board_of(id, true), board_of(id, false), "{id}");
            assert_eq!(board_of(id, true).unwrap().names.last(), Some(&MACHEON));
        }
        assert_eq!(board_of("514", true), None);
    }
    #[test]
    fn boards_can_be_painted() {
        for to in [-1., 1.] {
            paint_board(&Pen::new(LONG, DEEP), &board_of("510", true).unwrap(), "#8b50a4", to);
        }
        gate_beam(&Pen::new(1536., 96.), ["방화", "하남검단산"], "5", "#8b50a4");
    }
}
