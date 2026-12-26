//! Platforms of Line 5: boards, sheets and pictures on the walls that only some
//! stations have. What they are and their colours are read off the photographs
//! named at each of them. Sizes and places are estimates.
use super::line2_halls::Side;
use crate::canvas::{Pen, canvas_map, hex};
use crate::course::Platform;
use crate::js;
use crate::lines::Stop;
use crate::material::{Mat, WEB_LOOK, mat};
use crate::scene::geometry::*;
use crate::scene::korean_signs::same;
use crate::scene::platform_finish::{PAVING, PAVING_PITCH};
use crate::scene::sign_readings::readings;
use crate::scene::station_plaques::{INK, Panel, WHITE, arrow, pill, text};
use std::sync::Arc;

/// Middle of the framed boards above the rails, about 1.8 m over the floor
/// (813, 7145, 7147, 42908, 52974).
pub const BOARD: f64 = 2.93;

/// Names in brackets on the wall boards, Korean and English.
pub fn second_name(route: &str, code: &str) -> Option<(&'static str, &'static str)> {
    if WEB_LOOK || !route.starts_with("K5") {
        return None;
    }
    Some(match code {
        // 811, 875, 2589
        "519" => ("은행정", "Eunhaengjeong"),
        // 897, 3971, 33860
        "521" => ("목동운동장앞", "Mokdong Stadium"),
        // 823, 33944
        "552" => ("강동경희대병원", "Kyung Hee Univ. Hospital at Gangdong"),
        // 33937, 52972
        "P550" => ("한국체대", "Korea National Sport Univ."),
        _ => return None,
    })
}

/// Lit white board in a violet rim at Yeongdeungpo Market (898, 3347): the name
/// above a line, the next stop, an arrow and the stop before below it.
pub fn market_board(stop: &Stop) -> Panel {
    let stop = stop.clone();
    let paint = move |p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>| {
        let hue = hex(0x6a3fb0);
        p.set_fill_style(hue);
        p.fill_rect(0., 0., 960., 480.);
        p.set_fill_style(hex(0xf6f4fb));
        p.fill_rect(26., 26., 908., 428.);
        p.set_fill_style(hue);
        p.fill_rect(26., 272., 908., 6.);
        pill(p, 250., 75., 84., 84., 42., hue);
        text(p, &stop.code, 292., 119., 36., 70., WHITE, 600, false);
        text(p, &stop.name, 520., 117., 84., 380., INK, 600, false);
        text(p, &stop.en, 520., 180., 38., 420., INK, 500, false);
        text(p, readings(&stop.name).unwrap_or_default(), 520., 228., 30., 420., INK, 500, false);
        if next.is_some() {
            arrow(p, 480., 362., side, 76., INK);
        }
        for (near, o) in [(prev, -side), (next, side)] {
            let Some(near) = near else { continue };
            let c = if same(near, next) { INK } else { hex(0xa9a4b4) };
            let x = 480. + o * 255.;
            text(p, &near.name, x, 324., 56., 330., c, 600, false);
            text(p, &near.en, x, 377., 30., 330., c, 500, false);
            text(p, readings(&near.name).unwrap_or_default(), x, 418., 24., 330., c, 500, false);
        }
    };
    // In the middle of the dark sheet (5420, 25183).
    Panel { at: 3.35, edge: Some(0x241f2b), ..Panel::new(1.2, 0.6, 960., 480., paint) }
}
/// Lit violet board of Macheon, the end of the line (3898, 26470, 33929, 52974).
/// A yellow wedge points to the only neighbour.
pub fn terminal_board(stop: &Stop) -> Panel {
    let stop = stop.clone();
    let paint = move |p: &Pen, side: f64, prev: Option<&Stop>, next: Option<&Stop>| {
        p.set_fill_style(hex(0x5c2ba9));
        p.fill_rect(0., 0., 960., 480.);
        text(p, &stop.name, 470., 100., 104., 300., WHITE, 600, false);
        text(p, &stop.code, 640., 66., 42., 120., WHITE, 500, false);
        text(p, &stop.en, 480., 180., 54., 420., WHITE, 600, false);
        text(p, readings(&stop.name).unwrap_or_default(), 480., 232., 30., 420., WHITE, 500, false);
        let to = if next.is_some() { side } else { -side };
        if let Some(near) = next.or(prev) {
            // Not where the trains end (26470).
            if next.is_some() {
                p.set_fill_style(hex(0xf2c51d));
                p.begin_path();
                p.move_to(480. + to * 250., 120.);
                p.line_to(480. + to * 216., 98.);
                p.line_to(480. + to * 216., 142.);
                p.fill();
            }
            let x = 480. + to * 290.;
            text(p, &near.name, x, 350., 66., 260., WHITE, 600, false);
            text(p, &near.en, x, 402., 36., 260., WHITE, 500, false);
            text(p, readings(&near.name).unwrap_or_default(), x, 440., 22., 260., WHITE, 500, false);
        }
        let (x, c) = (480. - to * 170., hex(0xa58fd0));
        text(p, "종착역", x, 350., 66., 260., c, 600, false);
        text(p, "Terminal", x, 402., 36., 260., c, 500, false);
    };
    Panel { at: BOARD, edge: Some(0x1c1a20), ..Panel::new(1.2, 0.6, 960., 480., paint) }
}

/// Called for the wall behind each side platform.
pub fn platform(b: &Batch, id: &str, side: &Side) {
    if WEB_LOOK || !b.course.line.code.starts_with("K5") {
        return;
    }
    match id {
        // Grey stone along the foot of the wall (35011 and 18779, 35239).
        "516" => {
            foot_stone(b, side, 0x706d66);
            piers(b, side, 0.3, 0x90897f);
        }
        "519" => piers(b, side, 0.89, 0x818287),
        "520" => foot_stone(b, side, 0x8b8a85),
        "524" => dark_sheets(b, side),
        "547" => teal_beams(b, side),
        "558" => {
            wall_cove(b, side);
            relief(b, side);
        }
        _ => {}
    }
}
/// Called at each pair of columns of an island, at its middle. `count` is the
/// number of the pair at the middle of the platform.
pub fn island(b: &Batch, id: &str, [i, count]: [f64; 2], at: [f64; 3]) {
    if WEB_LOOK || !b.course.line.code.starts_with("K5") || id != "534" {
        return;
    }
    // Machines, seats and maps stand after other columns than these.
    let free = |i: &f64| i % 3. != 1. && i % 5. != 0. && i % 4. != 2.;
    if js::range(5., 11.).map(|k| count + k).find(free) == Some(i) {
        lit_tower(b, at);
    }
}
/// Black case with a bright screen on both faces between the columns of Jongno
/// 3-ga (29422, 41386, 47010). How many there are is not known. The screen shows
/// plain fields of colour.
fn lit_tower(b: &Batch, [d, x, f]: [f64; 3]) {
    b.box_(Mat::PAINT, d, x, f + 1.17, 1., 2.26, 0.3, 0x15161a);
    b.box_(Mat::RUBBER, d, x, f + 0.02, 1.04, 0.04, 0.34, 0x2a2b2e);
    for s in [-1., 1.] {
        for (h, tall, color) in [(1.72, 0.7, 0xc9dcea), (1.18, 0.38, 0x9cc3da), (0.79, 0.4, 0x4a7fa6)] {
            b.box_(Mat::STRIP, d + s * 0.152, x, f + h, 0.84, tall, 0.006, color);
        }
    }
}
/// Dark board across the middle of the island of Cheonggu, with the stops of both
/// ways and an arrow to either side (41223). `clear` is the width between the
/// columns. False where the station has none. The other black boards of the
/// station (41221, 41224) are not drawn.
pub fn both_ways(b: &Batch, st: &Platform, [d, x, h]: [f64; 3], ceiling: f64, clear: f64) -> bool {
    const SIZE: [f64; 2] = [1600., 128.];
    const EAST: [(&str, &str); 5] =
        [("하남검단산", "Hanam Geomdansan"), ("마천", "Macheon"), ("천호", "Cheonho"), ("군자", "Gunja"), ("왕십리", "Wangsimni")];
    const WEST: [(&str, &str); 5] =
        [("을지로4가", "Euljiro 4(sa)-ga"), ("여의도", "Yeouido"), ("신길", "Singil"), ("김포공항", "Gimpo Int'l Airport"), ("방화", "Banghwa")];
    if WEB_LOOK || !b.course.line.code.starts_with("K5") || st.stop.code != "537" || clear < 2.4 {
        return false;
    }
    // Trains keep to the right, so the way east is on the left when looking west.
    let print = |east_left: bool| {
        let name = format!("Cheonggu both ways {}", if east_left { "west" } else { "east" });
        let key = mat(&name);
        if !b.kit.has(key) {
            let picture = canvas_map(SIZE[0], SIZE[1], |p, _, _| {
                p.set_fill_style(hex(0x2b2b2f));
                p.fill_rect(0., 0., SIZE[0], SIZE[1]);
                pill(p, 762., 26., 76., 76., 38., hex(0x7b3f9d));
                text(p, "5", 800., 66., 58., 60., WHITE, 700, false);
                for (names, s) in [(if east_left { EAST } else { WEST }, -1.), (if east_left { WEST } else { EAST }, 1.)] {
                    arrow(p, 800. + s * 735., 64., s, 70., WHITE);
                    // The last stop of each way is next to its arrow. The other face,
                    // which no photograph shows, is taken to be the same.
                    let outward = (names == WEST) == (s > 0.);
                    for i in 0..5 {
                        let (ko, en) = names[if outward { i } else { 4 - i }];
                        let u = if s < 0. { 170. } else { 910. } + 130. * i as f64;
                        text(p, ko, u, 48., 38., 122., WHITE, 600, false);
                        text(p, en, u, 90., 20., 122., WHITE, 500, false);
                    }
                }
            });
            b.kit.sign(&name, &Arc::new(picture), 0.95);
        }
        b.own_sign(key);
        key
    };
    let wide = js::min(clear, 4.6);
    let high = wide * SIZE[1] / SIZE[0];
    b.box_(Mat::RUBBER, d, x, h, wide + 0.06, high + 0.06, 0.12, 0x25282b);
    // This train is on the left of the near face where the platform is on its right.
    let left = b.layout_sign(d) > 0.;
    let east = b.course.dir > 0.;
    b.plate(print(left == east), d, x, h, wide, high, 0., 0.066, 0xffffff);
    b.plate(print(left != east), d, x, h, wide, high, PI, 0.066, 0xffffff);
    for off in [-0.42, 0., 0.42] {
        b.box_(Mat::STEEL, d, x + off * wide, (ceiling + h + high / 2.) / 2., 0.035, ceiling - h - high / 2., 0.035, 0x232528);
    }
    true
}
/// Before the stairs of Cheonho the ceiling is open: teal steel beams across the
/// platform with tubes between them (5493, 24636, 41446, 41447). How far it
/// goes is an estimate.
fn teal_beams(b: &Batch, side: &Side) {
    const STEP: f64 = 1.2;
    // The stairs start 9.5 m before the middle, behind their two piers.
    let (u, v) = (js::max(side.a + 1., side.centre - 9.5 - 8.), side.centre - 9.5 - 0.7);
    if v - u < 2. * STEP {
        return;
    }
    // The strip of sheets along the doors stays.
    let (p, q) = (side.x + side.sign * 0.06, side.x + side.sign * 4.7);
    let (mid, wide) = ((p + q) / 2., js::abs(q - p));
    let top = side.floor + side.ceiling - 0.06;
    b.sweep(Mat::BASE, u, v, &[P(js::min(p, q), top), P(js::max(p, q), top)], 0x1d2430, 1., 3.2);
    for d in [u, v] {
        b.box_(Mat::PAINT, d, mid, top - 0.1, wide, 0.32, 0.06, 0x2a5c62);
    }
    for d in js::upto(u + STEP / 2., v - 0.3, STEP) {
        b.box_(Mat::PAINT, d, mid, top - 0.1, wide, 0.2, 0.1, 0x2a5c62);
        b.box_(Mat::PAINT, d, mid, top - 0.21, wide, 0.03, 0.4, 0x2f6a70);
        if d + STEP / 2. < v - 0.2 {
            for o in [-0.25, 0.25] {
                b.box_(Mat::LAMP, d + STEP / 2., mid + o * wide, top - 0.05, 1.3, 0.04, 0.1, 0xf4f3ea);
            }
        }
    }
}
/// Tall map of the line round the columns of Gwanghwamun, read along the
/// platform (860, 19151, 30065). The names of the stops, too small to read
/// there, are short strokes. Which columns have one is an estimate.
pub fn column_map(b: &Batch, id: &str, i: f64, [d, x, f]: [f64; 3], radius: f64) {
    const SIZE: [f64; 2] = [640., 1024.];
    if WEB_LOOK || !b.course.line.code.starts_with("K5") || id != "533" || i % 4. != 0. {
        return;
    }
    let print = |east_left: bool| {
        let name = format!("Gwanghwamun column map {}", if east_left { "west" } else { "east" });
        let key = mat(&name);
        if !b.kit.has(key) {
            b.kit.sign(&name, &Arc::new(canvas_map(SIZE[0], SIZE[1], |p, _, _| paint_map(p, east_left))), 0.9);
        }
        b.own_sign(key);
        key
    };
    let r = radius + 0.012;
    let tall = js::min(1.95, r * WRAP_ANGLE * SIZE[1] / SIZE[0]);
    // The way east is on the right when looking east. The face read looking west
    // is on no photograph.
    let near = (b.layout_sign(d) > 0.) == (b.course.dir > 0.);
    for (yaw, east_left) in [(0., near), (PI, !near)] {
        b.wrap(Mat::STEEL, d, x, f + 0.45 + tall / 2., r - 0.003, tall + 0.03, yaw, 0xe6e6e3);
        b.wrap(print(east_left), d, x, f + 0.45 + tall / 2., r, tall, yaw, 0xffffff);
    }
}
fn paint_map(p: &Pen, east_left: bool) {
    let fill = |color: u32, x: f64, y: f64, w: f64, h: f64| {
        p.set_fill_style(hex(color));
        p.fill_rect(x, y, w, h);
    };
    const LINE: u32 = 0x5a3aa0;
    // White like the shaft, so that the sheet looks narrower than the wrap.
    fill(0xf4f4f1, 0., 0., 640., 1024.);
    p.save();
    p.translate(64., 0.);
    fill(0x1d1d20, 0., 0., 512., 84.);
    let east = if east_left { -1. } else { 1. };
    for (s, name) in [(-east, "방화"), (east, "하남검단산·마천")] {
        let x = 256. + s * 128.;
        arrow(p, x + s * 104., 42., s, 34., WHITE);
        pill(p, x + s * 66. - 17., 25., 34., 34., 17., hex(LINE));
        text(p, "5", x + s * 66., 43., 25., 28., WHITE, 700, false);
        text(p, name, x - s * 36., 42., 28., 150., WHITE, 600, false);
    }
    let tip = |x: f64, y: f64, way: f64| {
        p.set_fill_style(hex(LINE));
        p.begin_path();
        p.move_to(x - 16., y);
        p.line_to(x + 16., y);
        p.line_to(x, y + way * 26.);
        p.fill();
    };
    // One road to the west. To the east it parts in two.
    let (w, e) = (256. - east * 128., 256. + east * 122.);
    fill(LINE, w - 6., 130., 12., 820.);
    tip(w, 950., 1.);
    fill(LINE, e - 6., 520., 12., 460.);
    fill(LINE, e - 56., 508., 112., 12.);
    for x in [e - 50., e + 50.] {
        fill(LINE, x - 6., 140., 12., 380.);
        tip(x, 140., -1.);
    }
    let stops = |x: f64, from: f64, to: f64, side: f64| {
        for y in js::upto(from, to, 34.) {
            fill(0xffffff, x - 5., y - 5., 10., 10.);
            fill(0x8b8b90, if side < 0. { x - 74. } else { x + 16. }, y - 4., 58., 8.);
        }
    };
    stops(w, 150., 940., 1.);
    stops(e, 560., 970., 1.);
    stops(e - 50., 160., 490., -1.);
    stops(e + 50., 160., 490., 1.);
    p.restore();
}
/// The stone piers of data/wall-patterns.json once more, before the violet strip, which
/// they cut (810, 811, 2589).
fn piers(b: &Batch, side: &Side, wide: f64, color: u32) {
    for i in js::range(-12., 13.) {
        let d = side.centre + (i * 9.4 + 2.35) * b.course.dir;
        if d - wide > side.a && d + wide < side.z {
            b.box_(Mat::BASE, d, side.x + side.sign * 0.015, side.floor + side.ceiling / 2., 0.03, side.ceiling, wide, color);
        }
    }
}
fn foot_stone(b: &Batch, side: &Side, color: u32) {
    let (p, q) = (side.x + side.sign * 0.02, side.x + side.sign * 0.32);
    let y = side.floor + 0.005;
    b.sweep(PAVING, side.a, side.z, &[P(js::min(p, q), y), P(js::max(p, q), y)], color, PAVING_PITCH, 1.55);
}
/// A brown metal sheet from the stone foot to the ceiling behind every name
/// board of Yeongdeungpo Market (813, 898, 3347, 5422).
fn dark_sheets(b: &Batch, side: &Side) {
    const FOOT: f64 = 1.14;
    let tall = side.ceiling - FOOT;
    for &d in side.boards.iter().filter(|&&d| d > side.a + 0.7 && d < side.z - 0.7) {
        b.box_(Mat::STEEL, d, side.x + side.sign * 0.014, side.floor + FOOT + tall / 2., 0.028, tall, 1.3, 0x4f4843);
    }
}
/// At Hanam Geomdansan light also runs along the foot of the ceiling at the
/// wall (7144, 7146, 7147).
fn wall_cove(b: &Batch, side: &Side) {
    let (x, s) = (side.x, side.sign);
    let y = side.floor + side.ceiling - 0.02;
    b.sweep(Mat::LAMP, side.a, side.z, &[P(x + s * 0.05, y), P(x + s * 0.14, y)], 0xf4f7ff, 1., 4.2);
}
/// Blocks of blue, violet and cream that stand out of a pale blue sheet on one
/// wall of Hanam Geomdansan (7144, 7145, 7146). Which blocks lie where follows
/// the kind of picture, not each single one.
fn relief(b: &Batch, side: &Side) {
    const LONG: f64 = 7.5;
    const CELL: f64 = 0.24;
    const TONES: [u32; 6] = [0x4b8fae, 0x3f6fa8, 0x4b8fae, 0x7d78b8, 0xe6e0cc, 0x5a9cc4];
    let dir = b.course.dir;
    if side.sign * dir < 0. {
        return;
    }
    // The bay between two name boards nearest to this place.
    let aim = side.centre + dir * 50.;
    let mut boards = side.boards.to_vec();
    boards.sort_by(f64::total_cmp);
    let bays = boards.windows(2).filter(|w| w[1] - w[0] > LONG + 1.6).map(|w| (w[0] + w[1]) / 2.);
    let Some(mid) = bays.min_by(|p, q| js::abs(p - aim).total_cmp(&js::abs(q - aim))) else { return };
    if mid - LONG / 2. < side.a || mid + LONG / 2. > side.z {
        return;
    }
    let (x, s, low) = (side.x, side.sign, side.floor + 0.72);
    b.box_(Mat::PAINT, mid, x + s * 0.02, low + 0.88, 0.04, 1.76, LONG, 0x7ba3d6);
    for i in 0..26u32 {
        for j in 0..6u32 {
            // Any mixing of the two counts will do.
            let roll = (i * 7919 + j * 104_729 + i * j * 31) % 97;
            if roll < 9 {
                continue;
            }
            let deep = 0.03 + 0.012 * f64::from(roll % 6);
            let wide = CELL * if roll % 5 == 0 { 1.7 } else { 1.02 };
            let (d, y) = (mid + (f64::from(i) - 12.5) * CELL, low + 0.27 + f64::from(j) * CELL);
            b.box_(Mat::PAINT, d, x + s * (0.04 + deep / 2.), y, deep, CELL * 1.02, wide, TONES[roll as usize % 6]);
        }
    }
}

/// Columns of upright tiles with a steel strip behind the name sheets: 2465 and
/// 18780 (Seodaemun), 2478, 5952 and 41383 (Jongno 3-ga), 28452 (Euljiro 4-ga),
/// 2479 and 41225 (Cheonggu). It runs over the coloured bands.
pub fn ribbed_shaft(route: &str, id: &str) -> bool {
    !WEB_LOOK && route.starts_with("K5") && matches!(id, "532" | "534" | "535" | "537")
}
/// Wooden benches without a back rail on the wall: 26172 and 41007 (Yeouido), 816
/// and 35116 (Aeogae), 915, 26406 and 35375 (Wangsimni), 35303 and 52972
/// (Olympic Park).
pub fn backless(route: &str, id: &str) -> bool {
    !WEB_LOOK && route.starts_with("K5") && matches!(id, "526" | "530" | "540" | "P550")
}
/// Seats against the wall. `from` is the distance past the middle of the
/// platform, `at` the place along the track, across it and the floor, and `s`
/// points to the wall. False where another seat is still to be drawn.
pub fn bench(b: &Batch, (route, id): (&str, &str), from: f64, at: [f64; 3], s: f64) -> bool {
    if WEB_LOOK || !route.starts_with("K5") {
        return false;
    }
    let [d, x, f] = at;
    match id {
        // Black cubes (5423, 41106) and wavy steel (813, 5422, 53786). Which of them
        // stands where is an estimate.
        "524" if js::abs(from) > 30. => super::k5_east::cubes(b, at),
        "524" => wavy_bench(b, at, s),
        "P553" => {
            // The steel back on the wall (35298). The seat is in k5_macheon.rs.
            b.box_(Mat::STEEL, d, x + s * 0.44, f + 0.8, 0.04, 0.15, 1.7, 0x9b9891);
            return false;
        }
        _ => return false,
    }
    true
}
/// Two wavy seats in pale green with a rail behind them (41101, 53786).
fn wavy_bench(b: &Batch, [d, x, f]: [f64; 3], s: f64) {
    const STEEL: u32 = 0x9a9d9c;
    for i in js::range(0., 24.) {
        // Each seat dips twice.
        let dip = 0.05 * js::abs(js::sin((i + 0.5) / 6. * js::PI));
        b.box_(Mat::PAINT, d + (i - 11.5) * 0.1, x, f + 0.45 - dip, 0.4, 0.025, 0.104, 0x9db39a);
    }
    b.box_(Mat::PAINT, d, x + s * 0.22, f + 0.84, 0.04, 0.06, 2.4, 0x9db39a);
    for o in [-1.18, 0., 1.18] {
        b.box_(Mat::STEEL, d + o, x + s * 0.22, f + 0.41, 0.05, 0.82, 0.05, STEEL);
        b.box_(Mat::STEEL, d + o, x - s * 0.12, f + 0.19, 0.05, 0.38, 0.05, STEEL);
        b.box_(Mat::STEEL, d + o, x + s * 0.03, f + 0.37, 0.36, 0.04, 0.05, STEEL);
    }
    b.face(Mat::SHADOW, d, x, f + 0.03, 1., 2.8, 0., 0xffffff, -js::PI / 2.);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boards_can_be_painted_for_both_ways() {
        let stop = |code: &str, name: &str, en: &str| Stop { code: code.into(), name: name.into(), en: en.into(), ..Stop::default() };
        let (a, z) = (stop("523", "영등포구청", "Yeongdeungpo-gu Office"), stop("525", "신길", "Singil"));
        for side in [-1., 1.] {
            (market_board(&stop("524", "영등포시장", "Yeongdeungpo Market")).paint)(&Pen::new(960., 480.), side, Some(&a), Some(&z));
            paint_map(&Pen::new(640., 1024.), side > 0.);
            for (prev, next) in [(Some(&a), None), (None, Some(&a))] {
                (terminal_board(&stop("P555", "마천", "Macheon")).paint)(&Pen::new(960., 480.), side, prev, next);
            }
        }
    }
}
