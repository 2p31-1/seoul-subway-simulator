//! What sets the stations of the Shinbundang Line from Jeongja to Sanghyeon
//! apart, after kn_survey.rs: the offices behind black portals and what stands
//! beside them in the halls, and the wall of notices and rescue gear on the
//! platforms. Colours and kinds of things are read off the photographs named at
//! each piece. Where a piece stands and how large it is are estimates. The words
//! and pictures are our own.
use super::hall_fittings::print;
use super::k1n_survey::Face::*;
use super::k1n_survey::{Room, Spot};
use super::k7_survey::both;
use super::k9_survey::stand;
use super::kn_survey::adjuster;
use super::line2_halls::Upper;
use crate::canvas::css;
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{rect, write};
use crate::scene::geometry::*;

fn ours(b: &Batch) -> bool {
    !WEB_LOOK && b.course.line.code == "Kg"
}

// ---- Ticket halls ----

/// Called when the common hall stands.
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if !ours(b) || upper.hall.windows.is_some() || !matches!(id, "D12" | "D13" | "D14" | "D15" | "D16" | "D17") {
        return;
    }
    let mut room = Room::new(b, upper);
    // The plan beside the ticket machines, see kn_survey.rs.
    room.reserve(Left, [5.8, 6.8]);
    // The panels at the stairs, and the wall beside the way down.
    for face in [Left, Right] {
        room.reserve(face, [-60., -6.4]);
    }
    if matches!(id, "D13" | "D15" | "D16") {
        // The large pieces of shinbundang_sites.rs.
        room.reserve(Left, [12., 17.4]);
        // 20525 and 43758, 44761, 44805.
        let s = Spot { b, y: room.y, face: Left, at: room.gate + 3.6, line: room.left };
        lit_map(&s);
    }
    if id == "D12" {
        // 18896.
        stand(&mut room, Left, -1.65, 0.82, adjuster);
        // A cash machine in 39105, the railway police in 39104.
        stand(&mut room, Left, 17., 0.84, |s| s.cabinet(0x2456a6, "#c4262e", "현금 인출기"));
        stand(&mut room, End, 0., 1.6, police);
        return;
    }
    // 43738, 40773, 40766 and 44763, 6787 and 40759, 40752.
    stand(&mut room, Left, -1.65, 0.82, adjuster);
    match id {
        // 43735, 43737.
        "D13" => stand(&mut room, Right, -1.4, 0.7, transfer),
        // 44763 and 44769, 44801.
        "D15" | "D16" => stand(&mut room, Right, -1.4, 0.7, bicycle),
        _ => {}
    }
    match id {
        // 40770, 44767 and 40763, 40757.
        "D14" | "D15" | "D16" => stand(&mut room, Right, 2.74, OFFICES, |s| offices(s, true)),
        // One sign names both rooms (40750).
        "D17" => stand(&mut room, Right, 2.74, OFFICES, |s| offices(s, false)),
        _ => {}
    }
    if id != "D13" {
        // 40769, 44766, 40755, 40748.
        stand(&mut room, End, 1.4, 1.3, flood_box);
    }
}

/// The lit map of the lines over the ticket machines.
fn lit_map(s: &Spot) {
    let key = print(s.b, "Shinbundang lit map", 1024., 440., 1.15, |p| {
        rect(p, "#f7f9fa", 0., 0., 1024., 440.);
        for i in 0..9 {
            let k = f64::from(i);
            let color = ["#3a6fb0", "#4aa05a", "#d9803a", "#59a8d8", "#8a5fb0", "#b5202c", "#d8b13c", "#c86a90", "#6f7a3a"][i as usize];
            p.set_stroke_style(css(color));
            p.set_line_width(5.);
            p.begin_path();
            p.move_to(40. + k * 14., 60. + k * 38.);
            p.line_to(300. + k * 40., 60. + k * 24.);
            p.line_to(460. + k * 40., 380. - k * 30.);
            p.line_to(980. - k * 10., 390. - k * 38.);
            p.stroke();
        }
        rect(p, "#b5202c", 0., 412., 150., 28.);
    });
    s.block(Mat::PAINT, [0., 2.4, 0.], [2.08, 0.93, 0.1], 0x1b1d20);
    s.face(key, [0., 2.4, 0.106], [2., 0.86]);
}

/// Grey double doors under a lit blue sign.
fn police(s: &Spot) {
    let key = print(s.b, "Shinbundang railway police", 512., 176., 1.15, |p| {
        rect(p, "#1f8fd6", 0., 0., 512., 176.);
        write(p, "철도경찰", 256., 92., 92., 460., "#fff", 700);
    });
    s.block(Mat::PAINT, [0., 1.05, 0.], [1.44, 2.1, 0.05], 0x8f979c);
    s.block(Mat::RUBBER, [0., 1.05, 0.05], [0.012, 2.06, 0.003], 0x4f5559);
    for u in [-0.08, 0.08] {
        s.block(Mat::STEEL, [u, 1.02, 0.05], [0.05, 0.05, 0.05], 0xc9cdcf);
    }
    s.block(Mat::PAINT, [0., 2.42, 0.], [1.3, 0.46, 0.14], 0x176fae);
    s.face(key, [0., 2.42, 0.146], [1.24, 0.42]);
}

const OFFICES: f64 = 3.9;
/// The office of the staff behind glass and black portals, the case with the
/// machine for the heart beside it, and the nursery.
fn offices(s: &Spot, nursery: bool) {
    let steel = 0xb4b9bb;
    // The bright room behind the panes.
    let (at, wide) = (-0.78, 2.3);
    s.block(Mat::PAINT, [at, 1.1, 0.], [wide, 2.2, 0.02], 0xdfe3df);
    s.block(Mat::GLASS, [at, 1.08, 0.08], [wide - 0.06, 2.16, 0.012], 0xcfdcd6);
    for u in [-1.89, -1.35, 0.] {
        s.block(Mat::STEEL, [u, 1.08, 0.06], [0.05, 2.16, 0.06], steel);
    }
    s.block(Mat::STEEL, [at, 0.04, 0.06], [wide, 0.08, 0.06], steel);
    // Frosted lines across the doors.
    for i in 0..9 {
        s.block(Mat::PAINT, [-0.68, 0.82 + f64::from(i) * 0.09, 0.094], [1.2, 0.03, 0.002], 0xf4f6f4);
    }
    s.block(Mat::RUBBER, [-0.68, 1.06, 0.094], [0.01, 2.1, 0.003], 0x5b6164);
    for u in [-0.77, -0.59] {
        s.block(Mat::STEEL, [u, 1.1, 0.12], [0.03, 0.8, 0.04], 0xd3d7d8);
    }
    let name = if nursery { "고객안내센터" } else { "고객안내센터 · 수유실" };
    portal(s, [-1.38, 0.14], name, "Information");
    if nursery {
        s.block(Mat::PAINT, [1.24, 1.06, 0.03], [0.96, 2.12, 0.05], 0x7fa594);
        s.block(Mat::STEEL, [0.76, 1.06, 0.03], [0.06, 2.12, 0.08], steel);
        s.block(Mat::STEEL, [0.86, 1.08, 0.08], [0.03, 0.8, 0.05], 0xd3d7d8);
        portal(s, [0.72, 1.9], "수유실", "Infant Nursery");
    }
    // White and green, with a red picture (40770, 44767, 40757, 40750, 40745).
    let key = print(s.b, "Shinbundang heart stand", 160., 620., 1., |p| {
        rect(p, "#f4f6f4", 0., 0., 160., 620.);
        rect(p, "#6d1f24", 22., 26., 116., 124.);
        write(p, "AED", 80., 90., 44., 104., "#fff", 700);
        rect(p, "#35a548", 14., 176., 132., 52.);
        write(p, "심장충격기", 80., 203., 25., 122., "#fff", 700);
        for i in 0..9 {
            rect(p, "#9cc7a2", 26., 256. + f64::from(i) * 34., if i % 3 == 0 { 70. } else { 106. }, 12.);
        }
    });
    s.block(Mat::PAINT, [0.43, 0.83, 0.04], [0.36, 1.58, 0.28], 0x35a548);
    s.block(Mat::PAINT, [0.43, 0.02, 0.], [0.44, 0.04, 0.42], 0x35a548);
    s.face(key, [0.43, 0.83, 0.326], [0.34, 1.56]);
}
/// A black board over a door that turns down along its right side with a cut
/// corner. `ends` are its sides on the wall.
fn portal(s: &Spot, [from, to]: [f64; 2], name: &str, latin: &str) {
    const DARK: u32 = 0x26282b;
    const DEEP: f64 = 0.2;
    const LOW: f64 = 2.14;
    const HIGH: f64 = 2.52;
    const LEG: f64 = 0.24;
    let key = print(s.b, &format!("Shinbundang portal {name}"), 640., 176., 1.05, |p| {
        rect(p, "#26282b", 0., 0., 640., 176.);
        write(p, name, 320., 70., 60., 600., "#fff", 700);
        write(p, latin, 320., 132., 32., 480., "#d9dcdc", 500);
    });
    let (cut, neck) = (to - LEG, HIGH - LEG);
    s.block(Mat::PAINT, [(from + cut) / 2., (LOW + HIGH) / 2., 0.], [cut - from, HIGH - LOW, DEEP], DARK);
    s.block(Mat::PAINT, [to - LEG / 2., neck / 2., 0.], [LEG, neck, DEEP], DARK);
    let p = |u: f64, h: f64, out: f64| s.point(u, h, out);
    let [a, b, c] = [(cut, neck), (to, neck), (cut, HIGH)];
    both(s.b, Mat::PAINT, [p(a.0, a.1, DEEP), p(b.0, b.1, DEEP), p(c.0, c.1, DEEP), p(a.0, a.1, DEEP)], DARK);
    both(s.b, Mat::PAINT, [p(b.0, b.1, 0.), p(b.0, b.1, DEEP), p(c.0, c.1, DEEP), p(c.0, c.1, 0.)], DARK);
    // A thin red line where the board ends.
    s.block(Mat::PAINT, [cut, (LOW + HIGH) / 2., DEEP], [0.012, HIGH - LOW, 0.003], 0xb5202c);
    let long = js::min(cut - from - 0.08, 1.2);
    s.face(key, [(from + cut) / 2., (LOW + HIGH) / 2., DEEP + 0.005], [long, js::min(long * 0.275, 0.34)]);
}

fn sheet(s: &Spot, key: Mat) {
    s.block(Mat::PAINT, [0., 0.93, 0.32], [0.62, 1.6, 0.02], 0xe6e8e7);
    s.face(key, [0., 0.93, 0.346], [0.6, 1.56]);
    for k in [-0.22, 0.22] {
        s.block(Mat::STEEL, [k, 0.03, 0.14], [0.04, 0.06, 0.4], 0x9da3a5);
        s.block(Mat::STEEL, [k, 0.1, 0.32], [0.03, 0.12, 0.02], 0x9da3a5);
    }
}
/// No bicycles beyond the gates.
fn bicycle(s: &Spot) {
    let key = print(s.b, "Shinbundang bicycles", 300., 780., 1., |p| {
        rect(p, "#f6f7f6", 0., 0., 300., 780.);
        rect(p, "#b5202c", 0., 0., 300., 46.);
        write(p, "자전거", 150., 130., 84., 260., "#22262a", 700);
        write(p, "휴대금지", 150., 226., 66., 270., "#22262a", 700);
        p.set_line_width(12.);
        p.set_stroke_style(css("#22262a"));
        for x in [104., 196.] {
            p.begin_path();
            p.arc(x, 450., 34., 0., PI * 2.);
            p.stroke();
        }
        p.begin_path();
        p.move_to(104., 450.);
        p.line_to(136., 396.);
        p.line_to(180., 396.);
        p.line_to(196., 450.);
        p.stroke();
        p.set_line_width(16.);
        p.set_stroke_style(css("#2f4f9a"));
        p.begin_path();
        p.arc(150., 430., 104., 0., PI * 2.);
        p.stroke();
        p.begin_path();
        p.move_to(78., 356.);
        p.line_to(222., 504.);
        p.stroke();
        rect(p, "#b5202c", 0., 730., 300., 50.);
    });
    sheet(s, key);
}
/// The way to the other line at Migeum.
fn transfer(s: &Spot) {
    let key = print(s.b, "Shinbundang to Bundang", 300., 780., 1., |p| {
        rect(p, "#f6f7f6", 0., 0., 300., 780.);
        rect(p, "#b5202c", 0., 0., 300., 40.);
        p.set_fill_style(css("#f2b72a"));
        p.begin_path();
        p.arc(150., 210., 106., 0., PI * 2.);
        p.fill();
        write(p, "분당선", 150., 214., 62., 190., "#22262a", 700);
        write(p, "환승", 150., 390., 84., 240., "#22262a", 700);
        p.set_line_width(26.);
        p.set_stroke_style(css("#22262a"));
        p.begin_path();
        p.move_to(232., 560.);
        p.line_to(76., 560.);
        p.stroke();
        p.begin_path();
        p.move_to(136., 494.);
        p.line_to(72., 560.);
        p.line_to(136., 626.);
        p.stroke();
    });
    sheet(s, key);
}
/// The yellow box on castors with sandbags and salt.
pub(super) fn flood_box(s: &Spot) {
    let yellow = 0xf0b41e;
    let name = print(s.b, "Shinbundang flood box", 448., 160., 0.95, |p| {
        rect(p, "#f0b41e", 0., 0., 448., 160.);
        write(p, "수방자재보관함", 224., 54., 54., 420., "#3a2c14", 700);
        write(p, "[제설용품포함]", 224., 116., 44., 380., "#3a2c14", 700);
    });
    // It widens upwards.
    for (h, wide, deep) in [(0.24, 0.9, 0.5), (0.4, 0.96, 0.54), (0.56, 1.02, 0.58), (0.72, 1.08, 0.62)] {
        s.block(Mat::PAINT, [0., h, 0.36 - deep / 2.], [wide, 0.16, deep], yellow);
    }
    s.block(Mat::PAINT, [0., 0.83, 0.02], [1.2, 0.06, 0.68], yellow);
    for (h, deep) in [(0.89, 0.6), (0.95, 0.46), (1., 0.28)] {
        s.block(Mat::PAINT, [0., h, 0.36 - deep / 2.], [1.14, 0.06, deep], yellow);
    }
    s.face(name, [0., 0.56, 0.68], [0.78, 0.28]);
    for u in [-0.36, 0.36] {
        for out in [0.16, 0.5] {
            s.block(Mat::RUBBER, [u, 0.08, out], [0.05, 0.16, 0.12], 0x7a2a24);
        }
    }
}

// ---- Platforms ----

/// The wall of a side platform, in the place that shinbundang_sites.rs leaves
/// free. `s` points from the wall into the room.
pub fn platform(b: &Batch, id: &str, [centre, x]: [f64; 2], s: f64, f: f64) {
    if !ours(b) {
        return;
    }
    match id {
        "D13" => notices(b, centre + 35.6, [x, s, f]),
        "D14" | "D15" | "D16" | "D17" => rescue_wall(b, centre + 35.6, [x, s, f]),
        _ => {}
    }
    // A grey bin beside the name board (20534). Those of D15 and D16 are in under_c.rs.
    if id == "D13" {
        let (d, at) = (centre - 5.45, x + s * 0.27);
        b.box_(Mat::PAINT, d, at, f + 0.44, 0.42, 0.88, 0.42, tint(0x9b9c9a, 1.3));
        b.box_(Mat::PAINT, d, at, f + 0.93, 0.44, 0.1, 0.44, tint(0xc3c4c1, 1.3));
        b.box_(Mat::RUBBER, d, at, f + 0.983, 0.3, 0.008, 0.3, 0x24282b);
        b.box_(Mat::PAINT, d, x + s * 0.484, f + 0.56, 0.006, 0.4, 0.34, tint(0xb9bab7, 1.3));
        b.face(Mat::SHADOW, d, at, f + 0.026, 0.8, 0.8, 0., WHITE, -HALF);
        // The red extinguisher on wheels between the bin and the board (20534).
        let d = d - 0.52;
        b.pole(Mat::RED, d, at, f + 0.45, 0.13, 0.7, 0x9c2020);
        b.pole(Mat::STEEL, d, at, f + 0.83, 0.045, 0.08, 0x474949);
        b.box_(Mat::PAINT, d, at, f + 0.98, 0.03, 0.03, 0.3, 0x9c2020);
        for o in [-0.15, 0.15] {
            b.box_(Mat::PAINT, d + o, at, f + 0.55, 0.03, 0.86, 0.02, 0x9c2020);
        }
        b.box_(Mat::RUBBER, d, at + s * 0.1, f + 0.11, 0.05, 0.22, 0.32, 0x232425);
    }
}
/// Heads of the notices, ours.
const HEADS: [(&str, &str); 4] = [("첫차 · 막차", "#3f7fb8"), ("운임 안내", "#7a93a8"), ("안전 수칙", "#c8553f"), ("이용 안내", "#4d9a88")];

/// Four notices under a red bar (53907).
fn notices(b: &Batch, d: f64, [x, s, f]: [f64; 3]) {
    let key = print(b, "Shinbundang four notices", 1120., 420., 0.95, |p| {
        rect(p, "#b9bbb9", 0., 0., 1120., 420.);
        for (i, (head, color)) in HEADS.into_iter().enumerate() {
            let x = 14. + i as f64 * 277.;
            rect(p, "#f4f5f2", x, 14., 261., 392.);
            rect(p, color, x + 12., 28., 237., 50.);
            write(p, head, x + 130., 54., 30., 220., "#fff", 700);
            for k in 0..9 {
                rect(p, "#aeb3b5", x + 18., 104. + f64::from(k) * 32., 226. - f64::from(k * 5 % 7) * 18., 11.);
            }
        }
    });
    b.box_(Mat::PAINT, d, x + s * 0.03, f + 1.68, 0.06, 1.42, 2.9, tint(0xb9bbb9, 1.3));
    b.box_(Mat::PAINT, d, x + s * 0.045, f + 2.16, 0.07, 0.05, 2.9, tint(0xb5202c, 1.3));
    b.face(key, d, x + s * (0.066 + b.print_gap(d)), f + 1.54, 2.8, 1.05, s * HALF, WHITE, 0.);
}

/// Grey panel with notices over the hydrant and the case with rescue gear, and
/// two maps beside them (40776, 6780 and 40768, 40761, 40754).
fn rescue_wall(b: &Batch, d: f64, [x, s, f]: [f64; 3]) {
    const WIDE: f64 = 4.1;
    const HIGH: f64 = 2.36;
    const FOOT: f64 = 0.16;
    let key = print(b, "Shinbundang rescue wall", 1640., 944., 0.95, |p| {
        rect(p, "#bdbab6", 0., 0., 1640., 944.);
        rect(p, "#b5202c", 0., 96., 1640., 20.);
        for (i, (head, color)) in HEADS.into_iter().enumerate() {
            let x = 110. + i as f64 * 206.;
            rect(p, "#f4f5f2", x, 160., 190., 262.);
            rect(p, color, x + 10., 170., 170., 36.);
            write(p, head, x + 95., 189., 24., 160., "#fff", 700);
            for k in 0..7 {
                rect(p, "#aeb3b5", x + 14., 226. + f64::from(k) * 26., 160. - f64::from(k * 5 % 7) * 13., 9.);
            }
        }
        // The levels of the station and the streets around it.
        for x in [950., 1292.] {
            rect(p, "#f6f7f5", x, 160., 326., 470.);
            rect(p, "#d6dadb", x + 14., 500., 298., 112.);
        }
        for (y, color) in [(210., "#c3c8cb"), (290., "#d9b9b4"), (370., "#b9cfd9")] {
            p.set_fill_style(css(color));
            p.begin_path();
            p.move_to(980., y + 60.);
            p.line_to(1180., y);
            p.line_to(1250., y + 30.);
            p.line_to(1050., y + 92.);
            p.fill();
        }
        rect(p, "#e4e8df", 1306., 174., 298., 312.);
        for i in 0..5 {
            rect(p, "#fff", 1306., 200. + f64::from(i) * 60., 298., 10.);
            rect(p, "#fff", 1330. + f64::from(i) * 58., 174., 10., 312.);
        }
        rect(p, "#c4262e", 1440., 318., 20., 20.);
        // The hydrant.
        rect(p, "#8f8a78", 120., 470., 390., 440.);
        rect(p, "#c0b99f", 128., 478., 374., 80.);
        rect(p, "#b9b29a", 128., 566., 244., 336.);
        rect(p, "#b9b29a", 380., 566., 122., 336.);
        for (i, letter) in ["소", "화", "전"].into_iter().enumerate() {
            write(p, letter, 256., 630. + i as f64 * 76., 52., 60., "#6b5a22", 700);
        }
        for (i, letter) in ["소", "화", "기"].into_iter().enumerate() {
            write(p, letter, 444., 640. + i as f64 * 64., 40., 50., "#6b5a22", 700);
        }
        // Silver bags behind glass, and a breathing set.
        rect(p, "#8f8f8b", 550., 480., 370., 430.);
        rect(p, "#d8d6d1", 556., 486., 358., 418.);
        rect(p, "#b5202c", 574., 500., 222., 46.);
        write(p, "승객구호장비함", 685., 525., 28., 210., "#fff", 700);
        rect(p, "#b5202c", 814., 500., 84., 46.);
        rect(p, "#4a4f52", 574., 562., 222., 328.);
        rect(p, "#2f3437", 814., 562., 84., 328.);
        for i in 0..15 {
            let (col, row) = (f64::from(i % 5), f64::from(i / 5));
            rect(p, ["#c9cdd0", "#a4aaae", "#e3e6e7"][(i % 3) as usize], 580. + col * 43., 590. + row * 102. + f64::from(i * 7 % 13), 38., 76.);
        }
        rect(p, "#9aa1a5", 838., 640., 36., 210.);
    });
    let y = f + FOOT + HIGH / 2.;
    b.box_(Mat::PAINT, d, x + s * 0.02, y, 0.04, HIGH, WIDE, tint(0xbdbab6, 1.3));
    b.face(key, d, x + s * (0.046 + b.print_gap(d)), y, WIDE - 0.02, HIGH - 0.02, s * HALF, WHITE, 0.);
    // The red lamp of the hydrant, to the left of a person who faces the wall.
    b.box_(Mat::RED, d - s * 1.5, x + s * 0.06, f + FOOT + HIGH - 1.295, 0.04, 0.11, 0.11, 0xffffff);
}
