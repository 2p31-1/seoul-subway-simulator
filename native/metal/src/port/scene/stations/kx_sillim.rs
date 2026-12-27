//! The Sillim Line from Saetgang to Gwanaksan: benches, the band of panels and
//! the cabinets on the walls of the platforms, machines and other fittings of
//! the ticket halls with the works of art of Boramae, Sillim, Seowon and
//! Gwanaksan, and the white portals over the exits. Colours and kinds of things
//! are read off the photographs named at each piece. Where a piece stands and
//! how large it is are estimates. The words and pictures are our own.
use super::exit_form::{Site, Totem};
use super::hall_fittings::print;
use super::k1n_survey::Face::{self, *};
use super::k1n_survey::{Room, Spot};
use super::k7_survey::both;
use super::line2_halls::{Side, Upper};
use crate::canvas::{Pen, css};
use crate::course::Platform;
use crate::js::{self, PI};
use crate::lines::Stop;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{arrow, rect, write};
use crate::scene::korean_signs::read_board;
use crate::scene::way::gap_at;
use crate::scene::exit_shape::{panes, prism};
use crate::scene::geometry::*;
use crate::scene::subway_entrances::Entrance;

const RED: u32 = 0xb01f2e;
const SLATE: u32 = 0x2f343a;
const STEEL: u32 = 0xb4b9bb;

pub fn ours(b: &Batch) -> bool {
    !WEB_LOOK && b.course.line.code == "Kn"
}

// ---- Platforms ----

/// Brown slats between dark loops, with two loops for the arms (35063, 35059,
/// 35053, 6946, 6924, 28456). Along the walls they stand in pairs, on the
/// island of Sillim alone (20191, 6926).
pub fn bench(b: &Batch, id: &str, [d, x, f]: [f64; 3]) -> bool {
    if !ours(b) {
        return false;
    }
    let row: &[f64] = if id == "S408" { &[0.] } else { &[-0.95, 0.95] };
    for o in row {
        one_bench(b, d + o, x, f);
    }
    true
}
fn one_bench(b: &Batch, d: f64, x: f64, f: f64) {
    const DARK: u32 = 0x3b3e42;
    for i in 0..5 {
        b.box_(Mat::PAINT, d, x + (f64::from(i) - 2.) * 0.086, f + 0.43, 0.074, 0.035, 1.62, 0x8f4f30);
    }
    b.box_(Mat::PAINT, d, x, f + 0.395, 0.05, 0.035, 1.62, DARK);
    for k in [-1., 1.] {
        let u = d + k * 0.835;
        for q in [-0.21, 0.21] {
            b.box_(Mat::PAINT, u, x + q, f + 0.3, 0.035, 0.6, 0.05, DARK);
        }
        for h in [0.4, 0.6] {
            b.box_(Mat::PAINT, u, x, f + h, 0.455, 0.035, 0.05, DARK);
        }
        let u = d + k * 0.28;
        for q in [-0.15, 0.15] {
            b.box_(Mat::PAINT, u, x + q, f + 0.5, 0.03, 0.12, 0.05, DARK);
        }
        b.box_(Mat::PAINT, u, x, f + 0.57, 0.33, 0.03, 0.05, DARK);
    }
    b.face(Mat::SHADOW, d, x, f + 0.03, 1., 2.3, 0., WHITE, -HALF);
}

/// Middles of the pairs of benches, as station.rs sets them out.
fn benches(half: f64) -> impl Iterator<Item = f64> {
    let bays: &'static [f64] = if half <= 20.8 { &[-14.1, 14.1] } else { &[-37.6, -18.8, 18.8, 37.6] };
    bays.iter().copied().filter(move |off| js::abs(*off) + 2. < half)
}

/// The wall of a side platform. Red and slate panels in one band with the name
/// board (41278, 5634, 5638, 7574, 6935, 6911, 6919), notices on its other side
/// (41278, 5634), a screen and a small flag by the benches (28456, 28813, 6946,
/// 6924), white cases let into the wall (38526, 41284, 5635, 6961).
pub fn platform(b: &Batch, id: &str, side: &Side) {
    if !ours(b) {
        return;
    }
    let &Side { a, z, x, sign, floor: f, ceiling, centre, half, boards } = side;
    let spot = |at: f64| Spot { b, y: f, face: if sign > 0. { Left } else { Right }, at, line: x };
    let inside = |d: f64, long: f64| d - long > a + 0.3 && d + long < z - 0.3;
    // The stairs climb along the wall between these two.
    let stairs = |d: f64, long: f64| d + long > centre - 11.5 && d - long < centre + 1.6;
    // On either platform it points the same way along the line.
    let k = -b.course.dir;
    let along = |u: f64| u * js::sign(sign) * b.layout_sign(centre);
    for &at in boards {
        let s = spot(at);
        // As high as the name board, whose middle is 2.49 above the rails.
        let h = 2.49 - f;
        if inside(at + along(k * 1.38), 0.67) && !stairs(at + along(k * 1.38), 0.67) {
            s.block(Mat::PAINT, [k * 1.38, h, 0.], [1.33, 0.77, 0.05], 0x3d3638);
            s.face(safe_zone(b, k), [k * 1.38, h, 0.054], [1.33, 0.77]);
        }
        if inside(at - along(k * 1.4), 0.62) && !stairs(at - along(k * 1.4), 0.62) {
            for (i, u) in [1.08, 1.72].into_iter().enumerate() {
                s.block(Mat::STEEL, [-k * u, h, 0.], [0.58, 0.78, 0.03], 0xc3c7c9);
                s.face(notice(b, i), [-k * u, h, 0.034], [0.53, 0.73]);
            }
        }
    }
    for off in benches(half) {
        let d = centre + off;
        let towards = -js::sign(off);
        let at = d + towards * 2.2;
        if inside(at, 0.4) && ceiling > 2.7 {
            wall_screen(&spot(at), ceiling);
        }
    }
    // The free stretch nearest to the middle.
    let taken = |d: f64, long: f64| {
        stairs(d, long)
            || boards.iter().any(|at| js::abs(d - at) < long + 2.12)
            || benches(half).any(|off| js::abs(d - centre - off) < long + 1.95)
    };
    let mut best: Option<f64> = None;
    for d in js::upto(a + CASES / 2. + 0.4, z - CASES / 2. - 0.4, 0.1) {
        if !taken(d, CASES / 2.) && best.is_none_or(|o| js::abs(d - centre) < js::abs(o - centre)) {
            best = Some(d);
        }
    }
    if let Some(d) = best.filter(|_| has_cases(id)) {
        cases(&spot(d));
    }
}
/// Names with the addition in brackets, as printed on the boards (5047, 23988, 5314, 6943).
pub fn full_name(stop: &Stop) -> String {
    match &*stop.name {
        "대방" => "대방(성애병원)".into(),
        "보라매병원" => "보라매병원(전문건설회관)".into(),
        "관악산" => "관악산(서울대)".into(),
        name => name.into(),
    }
}
fn full_english(stop: &Stop) -> String {
    if &*stop.name == "관악산" { "Gwanaksan(Seoul National Univ.)".into() } else { stop.en.to_string() }
}
/// Diagram of the line itself: on the Ui-Sinseol Line with a green head, green stops on a grey line
/// and slanting names (1057, 34099, 32), on the Sillim Line low, with this station in red
/// (28803, 20191). Some boards of the Sillim Line are higher and have a dark head (6974).
fn line_map(b: &Batch, here: &str) -> Mat {
    let line = &b.course.line;
    let ui = line.code == "Kl";
    let [w, h] = if ui { [768., 516.] } else { [1024., 360.] };
    let stops = line.stops.clone();
    let here = here.to_string();
    print(b, &if ui { "Ui line map".to_string() } else { format!("Sillim line map {here}") }, w, h, 1., move |p| {
        rect(p, "#f5f5f2", 0., 0., w, h);
        let (tone, dot, y, size) = if ui { ("#8f9396", "#a3c62f", 330., 24.) } else { ("#3a3f55", "#7f93c8", 262., 30.) };
        if ui {
            rect(p, "#a3c62f", 0., 0., w, 84.);
            write(p, "우이신설선 노선도", 210., 36., 38., 360., "#26282b", 700);
            write(p, "Ui-Sinseol Line", 210., 68., 18., 360., "#26282b", 500);
        }
        let (left, right) = (50., 150.);
        let step = (w - left - right) / (stops.len() as f64 - 1.);
        rect(p, tone, left, y - 5., w - left - right, 10.);
        for (i, stop) in stops.iter().enumerate() {
            let x = left + step * i as f64;
            let red = !ui && stop.code == here;
            p.set_fill_style(css(if red { "#c03a40" } else { dot }));
            p.begin_path();
            p.arc(x, y, 12., 0., PI * 2.);
            p.fill();
            let ink = if red { "#c03a40" } else { "#26282b" };
            p.save();
            p.translate(x + 4., y - 20.);
            p.rotate(-PI / 4.);
            let wide = stop.name.chars().count() as f64 * size;
            write(p, &stop.name, wide / 2., 0., size, wide, ink, 700);
            write(p, &stop.en, wide / 2., size * 0.8, size * 0.42, wide, ink, 500);
            p.restore();
        }
    })
}
/// Maps on the fixed panes. On the Ui-Sinseol Line one hangs at the top of the pane on the right
/// of each door, that of the network and that of the line in turn (7193, 3127, 26643, 408). On the
/// Sillim Line both are between two doors, the line on the left (28803, 29982), at Boramae Park and
/// Sillim on the right (6946, 20191, 28577). Bays without any are seen as well (29500), so every
/// second one has them. `right` says whether `d` grows to the right for someone facing the doors.
#[allow(clippy::too_many_arguments)]
pub fn window_map(b: &Batch, st: &Platform, network: Option<Mat>, [d, x, f]: [f64; 3], s: f64, l: f64, right: bool, doors: &[f64], width: f64) {
    let after = doors.iter().position(|door| js::abs(d - l / 2. - door - width / 2.) < 0.05);
    let before = doors.iter().position(|door| js::abs(d + l / 2. - door + width / 2.) < 0.05);
    // The door on the left of this pane, and the one on its right.
    let (left, other) = if right { (after, before) } else { (before, after) };
    let hang = |key: Mat, h: f64, w: f64, tall: f64| b.face(key, d, x, h, w, tall, s * HALF, WHITE, 0.);
    if b.course.line.code == "Kl" {
        let Some(door) = left else { return };
        let w = js::min(1.1, l - 0.2);
        hang(network.filter(|_| door % 2 == 0).unwrap_or_else(|| line_map(b, "")), f + 1.81, w, w * 0.672);
        return;
    }
    // Bays count from the lower end, and those at the ends of the platform have no map.
    let bay = doors.iter().filter(|door| **door < d).count();
    if bay % 2 == 0 || bay == doors.len() || left.is_some() == other.is_some() {
        return;
    }
    if left.is_some() != matches!(&*st.stop.code, "S405" | "S408") {
        let w = js::min(1.15, l - 0.3);
        hang(line_map(b, &st.stop.code), f + 1.62, w, w * 0.3516);
    } else if let Some(map) = network {
        let w = js::min(1.2, l - 0.3);
        hang(map, f + 1.62, w, w * 0.75);
    }
}
/// Charcoal board over the platform. The arrow and the badge are on the side of the
/// track, the nearer name next to them (41910, 4575, 6972). False on other lines.
pub fn boarding(b: &Batch, st: &Platform, near: bool, [d, x, h]: [f64; 3], roof: f64) -> bool {
    if !ours(b) {
        return false;
    }
    let c = &b.course;
    let stops = &c.line.stops;
    let up = (c.dir > 0.) == near;
    let Some(at) = stops.iter().position(|s| s.code == st.stop.code) else { return false };
    let ahead: Vec<&Stop> = if up { stops[at + 1..].iter().collect() } else { stops[..at].iter().rev().collect() };
    let mut names: Vec<&Stop> = read_board(&c.line.code, &st.stop.code, up)
        .into_iter()
        .flatten()
        .filter_map(|name| ahead.iter().find(|s| name.split('(').next() == Some(&*s.name)).copied())
        .collect();
    if let (true, Some(first), Some(last)) = (names.is_empty(), ahead.first(), ahead.last()) {
        names.push(first);
        if first.code != last.code {
            names.push(last);
        }
    }
    let track = if near { 0. } else { gap_at(c, st.d) };
    let right = (track - x) * b.layout_sign(d) > 0.;
    b.box_(Mat::RUBBER, d, x, h, 2.54, 0.46, 0.14, 0x2b2e31);
    for (yaw, right) in [(0., right), (PI, !right)] {
        let key = print(b, &format!("Sillim way {} {up} {right}", st.stop.code), 1280., 220., 1.05, |p| {
            rect(p, "#34363b", 0., 0., 1280., 220.);
            // Beyond the last stop (41282).
            if names.is_empty() {
                write(p, "종착역", 640., 84., 66., 400., "#ffffff", 700);
                write(p, "Last Station", 640., 158., 38., 400., "#ffffff", 500);
                return;
            }
            let at = |x: f64| if right { 1280. - x } else { x };
            arrow(p, at(96.), 110., 74., if right { PI / 2. } else { -PI / 2. }, "#ffffff");
            p.set_fill_style(css("#3558c8"));
            p.begin_path();
            p.arc(at(250.), 110., 74., 0., PI * 2.);
            p.fill();
            write(p, "신림선", at(250.), 112., 48., 132., "#ffffff", 700);
            // The names follow the badge closely (41910, 4574, 6943).
            let mut from = 352.;
            for stop in &names {
                // Only the last stop has its addition here (4575, 41279, 104).
                let name = if &*stop.name == "관악산" { full_name(stop) } else { stop.name.to_string() };
                let en = full_english(stop);
                let wide = js::max(name.chars().count() as f64 * 50., en.chars().count() as f64 * 15.5);
                write(p, &name, at(from + wide / 2.), 86., 56., wide, "#ffffff", 700);
                write(p, &en, at(from + wide / 2.), 158., 30., wide, "#ffffff", 500);
                from += wide + 36.;
            }
        });
        b.plate(key, d, x, h, 2.46, 0.42, yaw, 0.076, WHITE);
    }
    for off in [-0.76, 0.76] {
        b.box_(Mat::STEEL, d, x + off, (roof + h) / 2., 0.035, roof - h, 0.035, 0x2f3236);
    }
    true
}
/// White lozenge with the name on each leaf of the screens (5636, 5466, 41281, 23988).
/// It came some time after May 2022 (6959, 6965).
pub fn leaf_name(leaf: &Batch, st: &Platform, [d, x, f]: [f64; 3], s: f64) {
    let key = print(leaf, &format!("Sillim leaf {}", st.stop.code), 480., 150., 0.95, |p| {
        // The corners show the dark glass.
        rect(p, "#3d474b", 0., 0., 480., 150.);
        let round = |p: &Pen, color: &str, r: f64| {
            rect(p, color, 75., 75. - r, 330., 2. * r);
            for x in [75., 405.] {
                p.set_fill_style(css(color));
                p.begin_path();
                p.arc(x, 75., r, 0., PI * 2.);
                p.fill();
            }
        };
        round(p, "#7f93c8", 74.);
        round(p, "#f4f5f4", 68.);
        p.set_fill_style(css("#3558c8"));
        p.begin_path();
        p.arc(78., 75., 54., 0., PI * 2.);
        p.fill();
        write(p, &st.stop.code, 78., 77., 34., 96., "#ffffff", 600);
        write(p, &if st.stop.code == "S402" { full_name(&st.stop) } else { st.stop.name.to_string() }, 280., 62., 60., 270., "#26282b", 700);
        write(p, &st.stop.en, 280., 116., 24., 260., "#26282b", 500);
    });
    leaf.face(key, d, x + s * 0.021, f + 1.75, 0.68, 0.2125, s * HALF, WHITE, 0.);
}
/// Glass door in a pale frame at the end of a platform, beside the screens.
pub fn end_door(b: &Batch, [d, x, f]: [f64; 3], dir: f64) {
    b.box_(Mat::PAINT, d + dir * 0.15, x, f + 1.09, 1.16, 2.18, 0.05, 0xe4e5e1);
    b.box_(Mat::PAINT, d + dir * 0.18, x, f + 1.06, 1., 2.02, 0.03, 0x1b2023);
    // Red on the left for someone in front of it, at either end (41281, 41282).
    let left = dir * b.layout_sign(d);
    for (o, color) in [(0.15, 0xb5262c), (-0.15, 0x1f9a58)] {
        b.box_(Mat::PAINT, d + dir * 0.198, x + left * o, f + 1.75, 0.17, 0.17, 0.008, color);
    }
}
/// Pictures were found at these stations (2169, 38477 for S403 and S407). The
/// hydrant of the common hall stays at the others.
fn has_cases(id: &str) -> bool {
    matches!(id, "S401" | "S402" | "S403" | "S404" | "S405" | "S406" | "S407" | "S408" | "S410")
}
fn receiver(p: &Pen, x: f64, y: f64, k: f64) {
    p.set_stroke_style(css("#fff"));
    p.set_line_width(13. * k);
    p.begin_path();
    p.arc(x + 30. * k, y, 40. * k, PI * 0.72, PI * 1.28);
    p.stroke();
    rect(p, "#fff", x - 8. * k, y - 42. * k, 26. * k, 20. * k);
    rect(p, "#fff", x - 8. * k, y + 22. * k, 26. * k, 20. * k);
}
/// The arrow leads away from the red half, which lies on the side of `k`.
fn safe_zone(b: &Batch, k: f64) -> Mat {
    let name = if k < 0. { "Sillim safe zone right" } else { "Sillim safe zone left" };
    print(b, name, 640., 370., 1., |p| {
        let (red, dark) = if k < 0. { (0., 300.) } else { (340., 0.) };
        rect(p, "#3d3638", 0., 0., 640., 370.);
        rect(p, "#b01f2e", red, 0., 300., 370.);
        rect(p, "#fff", red + 82., 46., 136., 136.);
        rect(p, "#b01f2e", red + 88., 52., 124., 124.);
        receiver(p, red + 132., 98., 0.75);
        write(p, "SOS", red + 150., 156., 34., 110., "#fff", 700);
        write(p, "안전구역", dark + 170., 260., 58., 260., "#f3f1ee", 600);
        write(p, "Safe Zone", dark + 170., 316., 32., 240., "#d9d5d1", 500);
        let (from, to) = (dark + 170. + k * 50., dark + 170. - k * 60.);
        p.set_stroke_style(css("#f3f1ee"));
        p.set_line_width(7.);
        p.begin_path();
        p.move_to(from, 96.);
        p.line_to(to, 96.);
        p.move_to(to + k * 40., 56.);
        p.line_to(to, 96.);
        p.line_to(to + k * 40., 136.);
        p.stroke();
    })
}
fn notice(b: &Batch, i: usize) -> Mat {
    let (name, tone, head) = [("Sillim notice sky", "#7fb6c8", "이용 안내"), ("Sillim notice blue", "#2f5f9e", "열차 시각")][i];
    print(b, name, 300., 414., 0.95, |p| {
        rect(p, "#eef2f1", 0., 0., 300., 414.);
        rect(p, tone, 0., 0., 300., 96.);
        write(p, head, 150., 50., 42., 260., "#fff", 700);
        for k in 0..9 {
            rect(p, "#93a2aa", 28., 126. + f64::from(k) * 30., 244. - f64::from((k * 7) % 4) * 26., 10.);
        }
    })
}
fn wall_screen(s: &Spot, ceiling: f64) {
    let h = js::min(2.42, ceiling - 0.45);
    s.block(Mat::STEEL, [0., h, 0.], [0.08, 0.08, 0.2], 0x8d9396);
    s.block(Mat::RUBBER, [0., h, 0.2], [0.86, 0.5, 0.06], 0x15181b);
    s.block(Mat::LIGHT, [0., h, 0.26], [0.78, 0.42, 0.004], 0x4f7fa8);
    // The flag stands out from the wall and is read from both sides.
    let flag = print(s.b, "Sillim safe zone flag", 160., 160., 1., |p| {
        rect(p, "#3d3638", 0., 0., 160., 160.);
        rect(p, "#b01f2e", 0., 0., 160., 96.);
        receiver(p, 66., 50., 0.7);
        write(p, "안전구역", 80., 128., 30., 140., "#fff", 600);
    });
    let [d, x] = s.place(0.62, 0.2);
    s.b.box_(Mat::PAINT, d, x, s.y + h + 0.05, 0.3, 0.3, 0.02, RED);
    for (o, yaw) in [(-0.012, 0.), (0.012, PI)] {
        s.b.face(flag, d + o, x, s.y + h + 0.05, 0.29, 0.29, yaw, WHITE, 0.);
    }
}

// ---- Ticket halls ----

const CASES: f64 = 1.9;
/// Hydrant and relief goods behind white doors flush with the wall, a red bar
/// over each (38513, 38489, 38481, 38474, 38526).
fn cases(s: &Spot) {
    let front = print(s.b, "Sillim wall cases", 1024., 992., 0.95, |p| {
        rect(p, "#e9e9e5", 0., 0., 1024., 992.);
        for (x, name) in [(8., "소화전"), (516., "구호용품보관함")] {
            rect(p, "#a9aaa6", x, 6., 500., 980.);
            rect(p, "#f0f0ec", x + 4., 10., 492., 972.);
            rect(p, "#a8242c", x + 4., 180., 492., 92.);
            write(p, name, x + 250., 228., 50., 420., "#fff", 700);
            rect(p, "#a9aaa6", x + 4., 300., 492., 4.);
        }
        // The hydrant: call point, lamp and mesh, two panes with bottles.
        for (x, r, color) in [(90., 34., "#b8242b"), (180., 18., "#e0322f"), (280., 30., "#c9cac6")] {
            p.set_fill_style(css(color));
            p.begin_path();
            p.arc(x, 370., r, 0., PI * 2.);
            p.fill();
        }
        for (i, c) in ["소", "화", "전"].into_iter().enumerate() {
            write(p, c, 180., 560. + i as f64 * 100., 62., 80., "#b9a14a", 700);
        }
        for (y, h) in [(340., 230.), (640., 300.)] {
            rect(p, "#a9aaa6", 350., y - 14., 4., h + 28.);
            rect(p, "#26292b", 384., y, 90., h);
            rect(p, "#b8242b", 404., y + 60., 50., h - 80.);
        }
        // White bags, a lamp and masks behind the other panes.
        rect(p, "#26292b", 566., 340., 400., 170.);
        for i in 0..5 {
            let x = 584. + f64::from(i) * 76.;
            rect(p, "#dfe1de", x, 420., 60., 80.);
            rect(p, "#b8242b", x + 12., 396., 36., 26.);
        }
        rect(p, "#a9aaa6", 520., 560., 492., 4.);
        rect(p, "#26292b", 566., 610., 200., 300.);
        rect(p, "#b9bdbd", 610., 690., 110., 190.);
        rect(p, "#26292b", 830., 640., 140., 100.);
        rect(p, "#dfe1de", 856., 670., 88., 58.);
    });
    s.block(Mat::PAINT, [0., 0.98, 0.], [CASES, 1.84, 0.03], 0xe9e9e5);
    s.face(front, [0., 0.98, 0.034], [CASES, 1.84]);
    s.block(Mat::RED, [-0.62, 1.2, 0.034], [0.05, 0.05, 0.03], 0xffffff);
}
/// The white cabinet on feet with two glass doors (6938, 45295, 6913, 45248).
fn relief(s: &Spot) {
    let head = print(s.b, "Sillim relief head", 640., 84., 1., |p| {
        rect(p, "#a8242c", 0., 0., 640., 84.);
        write(p, "구호용품보관함", 320., 44., 50., 600., "#fff", 700);
    });
    s.block(Mat::PAINT, [0., 1.36, 0.], [0.9, 0.118, 0.02], 0xa8242c);
    s.face(head, [0., 1.36, 0.024], [0.9, 0.118]);
    s.block(Mat::PAINT, [0., 0.62, 0.02], [1.3, 0.94, 0.42], 0xeceded);
    for k in [-1., 1.] {
        s.block(Mat::RUBBER, [k * 0.32, 0.64, 0.44], [0.46, 0.68, 0.004], 0x4a4f50);
        for (h, color) in [(0.42, 0xb8242b), (0.62, 0xdfe1de), (0.82, 0xc9b27a)] {
            s.block(Mat::PAINT, [k * 0.32, h, 0.444], [0.34, 0.1, 0.004], color);
        }
        for out in [0.06, 0.38] {
            s.block(Mat::PAINT, [k * 0.6, 0.075, out], [0.05, 0.15, 0.05], 0xeceded);
        }
    }
}

/// A narrow machine that pays deposits back and two that sell tickets: steel
/// fronts under blue heads, blue cheeks (38491, 38485, 38477, 38448, 38455,
/// 38443, 38499, 23539). They start at `from` along the left wall. Tells whether
/// this line has machines of its own.
pub fn tickets(b: &Batch, [left, y, from]: [f64; 3], fits: impl Fn(f64, f64) -> bool) -> bool {
    if !ours(b) {
        return false;
    }
    const DEEP: f64 = 0.7;
    const BLUE: u32 = 0x2f52a4;
    let refund = print(b, "Sillim deposit refund", 256., 832., 1., |p| {
        rect(p, "#b2b0ab", 0., 0., 256., 832.);
        rect(p, "#2f52a4", 14., 40., 190., 58.);
        write(p, "보증금 환급기", 109., 70., 30., 176., "#fff", 700);
        rect(p, "#1d2023", 122., 176., 100., 66.);
        rect(p, "#9fb4c2", 132., 186., 80., 42.);
        rect(p, "#1d2023", 146., 290., 62., 60.);
        rect(p, "#2f52a4", 158., 372., 58., 420.);
        rect(p, "#1d2023", 50., 436., 72., 60.);
    });
    let sale = print(b, "Sillim ticket machine", 384., 832., 1., |p| {
        rect(p, "#b2b0ab", 0., 0., 384., 832.);
        rect(p, "#2f52a4", 20., 36., 344., 62.);
        write(p, "1회용 발매 · 교통카드 충전기", 192., 68., 29., 326., "#fff", 700);
        rect(p, "#17191b", 14., 126., 356., 220.);
        rect(p, "#7cc3dc", 56., 158., 272., 150.);
        for (i, color) in ["#e58a3a", "#8d5fa8", "#5aa84a", "#3a8fc0"].into_iter().enumerate() {
            rect(p, color, 72. + i as f64 * 62., 204., 52., 48.);
        }
        rect(p, "#1d2023", 20., 366., 204., 150.);
        rect(p, "#e8bf2e", 20., 452., 136., 56.);
        rect(p, "#24407f", 244., 372., 100., 430.);
        rect(p, "#c22f35", 284., 392., 20., 20.);
        for k in 0..12 {
            rect(p, "#b9c6e2", 256., 436. + f64::from(k) * 28., 74. - f64::from(k % 3) * 12., 8.);
        }
        rect(p, "#1d2023", 118., 600., 106., 86.);
        rect(p, "#8d9396", 130., 616., 82., 50.);
    });
    let mut ends: Option<[f64; 2]> = None;
    let mut d = from;
    for (long, key) in [(0.56, refund), (0.84, sale), (0.84, sale)] {
        let mid = d + long / 2.;
        d += long;
        if !fits(mid, long / 2.) {
            continue;
        }
        b.box_(Mat::STEEL, mid, left + DEEP / 2., y + 0.96, DEEP, 1.88, long - 0.012, 0xb2b0ab);
        b.face(key, mid, left + DEEP + 0.005, y + 0.96, long - 0.03, 1.82, HALF, WHITE, 0.);
        ends = Some([ends.map_or(mid - long / 2., |e| e[0]), mid + long / 2.]);
    }
    if let Some(ends) = ends {
        for d in ends {
            b.box_(Mat::PAINT, d, left + DEEP / 2., y + 0.96, DEEP - 0.02, 1.86, 0.03, BLUE);
        }
        b.box_(Mat::STEEL, (ends[0] + ends[1]) / 2., left + DEEP / 2., y + 0.012, DEEP + 0.06, 0.024, ends[1] - ends[0] + 0.06, 0x9da3a5);
    }
    true
}

/// Called when the common hall stands. Its map and advertisements stay away on
/// this line, see concourse.rs, so that their places are free.
pub fn hall(b: &Batch, id: &str, upper: &Upper) {
    if !ours(b) || upper.hall.windows.is_some() {
        return;
    }
    let hall = upper.hall;
    // Metres from the gates to the middle of a piece, and its width.
    let at = |face: Face, near: f64, wide: f64| {
        let (d, half) = (hall.gate + near, wide / 2.);
        // The staff room takes the far end of the right wall.
        let (i, end, line) = if face == Left { (0, hall.z - 0.3, hall.left) } else { (1, hall.z - 4.95, hall.right) };
        let free = d - half > hall.a + 0.1 && d + half < end && (upper.bare)(d, half, i);
        free.then_some(Spot { b, y: hall.y, face, at: d, line })
    };
    let put = |face: Face, near: f64, wide: f64, draw: &dyn Fn(&Spot)| {
        if let Some(s) = at(face, near, wide) {
            draw(&s);
        }
    };
    // 38500, 36837, 38492, 38486, 38478, 38457, 38450, 38444.
    if !matches!(id, "S401" | "S402" | "S408") {
        put(Left, -1.65, 0.7, &adjuster);
    }
    // 38525, 38498, 53917, 32023, 38483, 38476, 38456, 38449, 38442.
    if !matches!(id, "S402" | "S408") {
        put(Left, 5.4, 0.7, &braille);
    }
    // 41907, 45354, 45241, 25465, 45294, 45290, 45347.
    put(Left, 9.85, BOARD, &info_board);
    // 32026, 41276, 41908, 29966, 45346, 32017, 45296, 38449, 32001.
    if !matches!(id, "S402" | "S405" | "S408") {
        put(Left, 12.6, 0.62, &banner);
    }
    if has_cases(id) {
        put(Right, 2., CASES, &cases);
    } else if matches!(id, "S409" | "S410" | "S411") {
        put(Right, 2., 1.34, &relief);
    }
    match id {
        // 38496; 29968, 38490; 38475.
        "S403" | "S405" | "S407" => put(Right, 4.8, TOILET, &|s| toilet(s, 0x9896b4)),
        // 45295; 38447; 38441, 45262.
        "S409" | "S410" | "S411" => put(Right, 4.8, TOILET, &|s| toilet(s, 0xe6e6e2)),
        // 36838.
        "S404" => {
            put(Right, 3.7, 0.9, &advert_screen);
            put(Right, 5.3, 1.8, &drinks);
        }
        _ => {}
    }
    // 38512, 38497, 36839, 38493, 38482, 38475, 38454, 38447, 38441.
    if !matches!(id, "S401" | "S408") {
        put(Right, 7.7, NURSING, &nursing);
    }
    let mut room = Room::new(b, upper);
    let mut art = |wide: f64, draw: fn(&Spot)| {
        if let Some(s) = room.slot(End, 0., wide) {
            draw(&s);
        }
    };
    match id {
        "S404" => art(2.9, blue_flowers),
        "S408" => art(2.7, striped_animals),
        "S409" => art(3.2, relief_wall),
        "S411" => art(2.9, wire_tree),
        _ => {}
    }
}

/// Grey with a blue edge, a screen in a head with round corners (38486, 38500, 38492).
fn adjuster(s: &Spot) {
    let key = print(s.b, "Sillim fare adjuster", 320., 384., 1., |p| {
        rect(p, "#8b9093", 0., 0., 320., 384.);
        rect(p, "#2f52a4", 40., 24., 240., 54.);
        write(p, "교통카드 정산 · 충전기", 160., 52., 24., 228., "#fff", 700);
        rect(p, "#17191b", 36., 104., 180., 226.);
        rect(p, "#c9c7a2", 52., 126., 148., 180.);
        rect(p, "#6f9a5a", 66., 150., 120., 96.);
        rect(p, "#1d2023", 238., 110., 44., 40.);
        rect(p, "#1d2023", 238., 176., 44., 90.);
    });
    s.block(Mat::PAINT, [0., 0.52, 0.], [0.62, 1.04, 0.4], 0x858a8d);
    s.block(Mat::PAINT, [0., 1.06, 0.], [0.66, 0.05, 0.56], 0x2f52a4);
    s.block(Mat::PAINT, [0., 1.46, 0.], [0.66, 0.78, 0.4], 0x2f52a4);
    s.block(Mat::PAINT, [0., 1.46, 0.4], [0.6, 0.72, 0.02], 0x8b9093);
    s.face(key, [0., 1.46, 0.425], [0.58, 0.696]);
    s.block(Mat::PAINT, [-0.3, 0.52, 0.02], [0.03, 1.02, 0.39], 0x2f52a4);
    s.block(Mat::RUBBER, [0., 0.86, 0.4], [0.46, 0.18, 0.02], 0x1d2023);
    s.block(Mat::PAINT, [-0.1, 0.8, 0.42], [0.14, 0.05, 0.004], 0xe8bf2e);
}
/// A slate desk with a sloping plan for the fingers (53917, 38483, 38525).
fn braille(s: &Spot) {
    s.block(Mat::PAINT, [0., 0.44, 0.14], [0.6, 0.88, 0.3], SLATE);
    let sheet = |[l, r]: [f64; 2], [near, far]: [f64; 2], up: f64, color: u32| {
        let at = |u: f64, out: f64| s.point(u, 1.3 - out * 0.78 + up, out);
        both(s.b, Mat::PAINT, [at(l, far), at(r, far), at(r, near), at(l, near)], color);
    };
    sheet([-0.33, 0.33], [0.06, 0.56], 0., SLATE);
    sheet([-0.29, 0.05], [0.1, 0.5], 0.006, 0x16191c);
    sheet([0.07, 0.29], [0.1, 0.5], 0.006, 0x16191c);
    for (l, r, out) in [(-0.2, -0.02, 0.17), (-0.25, -0.08, 0.26), (-0.18, 0., 0.35), (-0.22, -0.1, 0.43), (0.1, 0.26, 0.16), (0.1, 0.22, 0.24)] {
        sheet([l, r], [out, out + 0.012], 0.011, 0xc6cbcd);
    }
    sheet([0.22, 0.26], [0.42, 0.46], 0.011, 0x3a6fd0);
    // Its cheeks close the wedge below the sheet.
    for k in [-1., 1.] {
        let p = |h: f64, out: f64| s.point(k * 0.31, h, out);
        both(s.b, Mat::PAINT, [p(0.86, 0.14), p(0.86, 0.52), p(0.89, 0.52), p(1.18, 0.14)], SLATE);
    }
}
const BOARD: f64 = 2.9;
/// The dark board with lit maps and the amber column with the exits beside it
/// (45354, 45241, 41907, 25465, 45294).
fn info_board(s: &Spot) {
    let maps = print(s.b, "Sillim area maps", 1024., 560., 1.15, |p| {
        rect(p, "#24272b", 0., 0., 1024., 560.);
        write(p, "종합안내도", 190., 46., 46., 260., "#f3f1ec", 700);
        for i in 0..2 {
            let x = 28. + f64::from(i) * 340.;
            rect(p, "#e9e7df", x, 92., 316., 440.);
            for k in 0..20 {
                let (col, row) = (f64::from(k % 4), f64::from(k / 4));
                let color = ["#d9e3d2", "#e6d9d2", "#d3dde6", "#efe9d0"][((k * 7 + i * 3) % 4) as usize];
                rect(p, color, x + 10. + col * 76., 102. + row * 86., 60. + f64::from(k % 3) * 5., 70.);
            }
            rect(p, "#5f86c8", x, 300. + f64::from(i) * 60., 316., 9.);
            rect(p, "#c8322b", x + 146., 288. + f64::from(i) * 60., 26., 30.);
        }
        rect(p, "#34383d", 716., 92., 280., 440.);
        rect(p, "#e0922a", 716., 92., 280., 60.);
        write(p, "주변 안내", 856., 124., 38., 250., "#26221c", 700);
        for k in 0..12 {
            rect(p, if k % 4 == 0 { "#e0922a" } else { "#aab0b4" }, 740., 176. + f64::from(k) * 28., 220. - f64::from(k % 5) * 24., 9.);
        }
    });
    let column = print(s.b, "Sillim way out column", 200., 750., 1., |p| {
        rect(p, "#d98a1e", 0., 0., 200., 750.);
        p.set_stroke_style(css("#2a2520"));
        p.set_line_width(12.);
        p.begin_path();
        p.move_to(64., 160.);
        p.line_to(136., 84.);
        p.move_to(84., 82.);
        p.line_to(138., 82.);
        p.line_to(138., 136.);
        p.stroke();
        write(p, "나가는 곳", 100., 226., 38., 170., "#2a2520", 700);
        write(p, "Exit", 100., 268., 26., 120., "#2a2520", 500);
    });
    // The column is on the left of the maps (45241, 45354).
    s.block(Mat::PAINT, [0.35, 1.1, 0.], [2.2, 2.2, 0.1], 0x24272b);
    s.face(maps, [0.35, 1.5, 0.104], [2.16, 1.181]);
    s.block(Mat::PAINT, [-1.13, 1.2, 0.], [0.62, 2.4, 0.03], 0xd98a1e);
    s.face(column, [-1.13, 1.2, 0.034], [0.62, 2.325]);
}
/// A banner on a black foot (32026, 41276, 45296).
fn banner(s: &Spot) {
    let key = print(s.b, "Sillim banner", 260., 760., 0.98, |p| {
        rect(p, "#eef2f3", 0., 0., 260., 760.);
        rect(p, "#4f8fb0", 0., 0., 260., 64.);
        rect(p, "#7fb27a", 0., 64., 260., 20.);
        for (i, line) in ["자전거", "전동킥보드", "휴대금지"].into_iter().enumerate() {
            write(p, line, 130., 170. + i as f64 * 70., 52., 230., "#2a3f5c", 700);
        }
        p.set_stroke_style(css("#c8322b"));
        p.set_line_width(16.);
        p.begin_path();
        p.arc(130., 520., 82., 0., PI * 2.);
        p.move_to(72., 462.);
        p.line_to(188., 578.);
        p.stroke();
        rect(p, "#7fa9bd", 0., 700., 260., 60.);
    });
    s.block(Mat::PAINT, [0., 1.02, 0.3], [0.58, 1.72, 0.012], 0xe6e9ea);
    s.face(key, [0., 1.02, 0.316], [0.57, 1.666]);
    s.block(Mat::RUBBER, [0., 0.07, 0.16], [0.5, 0.14, 0.32], 0x1d2023);
}
const TOILET: f64 = 2.7;
/// Two dark tiled openings, at some stations between panels of lavender
/// (38496, 38490, 38475), at the others in the white wall (45262, 45295).
fn toilet(s: &Spot, wall: u32) {
    let words = print(s.b, "Sillim toilet", 512., 120., 1.05, |p| {
        rect(p, "#24272b", 0., 0., 512., 120.);
        for (x, dress) in [(60., false), (120., true)] {
            p.set_fill_style(css("#fff"));
            p.begin_path();
            p.arc(x, 28., 11., 0., PI * 2.);
            p.fill();
            rect(p, "#fff", x - if dress { 17. } else { 11. }, 42., if dress { 34. } else { 22. }, 32.);
            rect(p, "#fff", x - 8., 72., 16., 30.);
        }
        write(p, "화장실", 260., 52., 56., 200., "#fff", 700);
        write(p, "Toilet", 420., 60., 32., 120., "#dfe2e4", 500);
    });
    let tiles = print(s.b, "Sillim toilet tiles", 512., 1024., 0.7, |p| {
        rect(p, "#33343a", 0., 0., 512., 1024.);
        for row in 0..16 {
            for col in 0..4 {
                let color = ["#4b4c53", "#45464d", "#515259"][((row * 5 + col * 7) % 3) as usize];
                rect(p, color, f64::from(col) * 128. + 2., f64::from(row) * 64. + 2., 124., 60.);
            }
        }
    });
    s.block(Mat::PAINT, [0., 1.25, 0.], [TOILET, 2.5, 0.02], wall);
    for k in [-1., 1.] {
        s.face(tiles, [k * 0.56, 1.1, 0.026], [0.96, 2.2]);
        s.block(Mat::PAINT, [k * 0.56, 1.02, 0.026], [0.62, 2.04, 0.01], 0x6f7378);
        s.block(Mat::PAINT, [k * 0.56, 1.02, 0.036], [0.54, 1.96, 0.006], 0x7f9d96);
        for o in [-0.5, 0.5] {
            s.block(Mat::STEEL, [k * 0.56 + o, 1.1, 0.02], [0.05, 2.2, 0.05], STEEL);
        }
        s.block(Mat::STEEL, [k * 0.56, 2.22, 0.02], [1.05, 0.05, 0.05], STEEL);
    }
    s.block(Mat::PAINT, [0., 2.4, 0.02], [1.1, 0.27, 0.1], 0x24272b);
    s.face(words, [0., 2.4, 0.124], [1.06, 0.248]);
}
const NURSING: f64 = 1.9;
/// Teal glass in steel frames from floor to ceiling, a glass door with a long
/// handle (38512, 38497, 38475, 38482).
fn nursing(s: &Spot) {
    let plate = print(s.b, "Sillim nursing room", 160., 208., 1., |p| {
        rect(p, "#24272b", 0., 0., 160., 208.);
        p.set_fill_style(css("#fff"));
        for (x, y, r) in [(80., 42., 20.), (96., 96., 12.)] {
            p.begin_path();
            p.arc(x, y, r, 0., PI * 2.);
            p.fill();
        }
        rect(p, "#fff", 50., 68., 34., 58.);
        write(p, "수유실", 80., 164., 38., 140., "#fff", 700);
    });
    let paper = print(s.b, "Sillim nursing notice", 128., 180., 0.95, |p| {
        rect(p, "#f3f4f1", 0., 0., 128., 180.);
        for k in 0..9 {
            rect(p, if k == 3 { "#c8322b" } else { "#8d9396" }, 14., 18. + f64::from(k) * 17., 98. - f64::from(k % 3) * 16., 6.);
        }
    });
    s.block(Mat::PAINT, [0., 1.27, 0.], [NURSING, 2.54, 0.03], 0x86ab9c);
    s.block(Mat::GLASS, [0., 1.27, 0.09], [NURSING - 0.06, 2.5, 0.012], 0xa9d2c0);
    for u in [-0.92, 0.06, 0.92] {
        s.block(Mat::STEEL, [u, 1.27, 0.03], [0.06, 2.54, 0.09], STEEL);
    }
    for (h, high) in [(0.05, 0.1), (2.1, 0.07), (2.5, 0.06)] {
        s.block(Mat::STEEL, [0., h, 0.03], [NURSING, high, 0.09], STEEL);
    }
    s.block(Mat::STEEL, [-0.12, 1.1, 0.13], [0.03, 0.8, 0.04], 0xd3d7d8);
    s.face(paper, [-0.26, 1.62, 0.105], [0.17, 0.239]);
    s.face(plate, [0.34, 1.6, 0.105], [0.22, 0.286]);
}
/// A black case with a tall lit picture (36838).
fn advert_screen(s: &Spot) {
    let key = print(s.b, "Sillim advert screen", 360., 640., 1.2, |p| {
        rect(p, "#3fa7b0", 0., 0., 360., 640.);
        rect(p, "#8fd0d0", 0., 0., 360., 260.);
        rect(p, "#e8f3ee", 60., 330., 240., 60.);
        rect(p, "#e8f3ee", 90., 420., 180., 40.);
        write(p, "광고 문의", 180., 560., 54., 280., "#fff", 700);
    });
    s.block(Mat::PAINT, [0., 1.1, 0.], [0.88, 2.2, 0.16], 0x202327);
    s.face(key, [0., 1.26, 0.166], [0.7, 1.244]);
}
/// Drinks behind glass and a grey locker beside them (36838).
fn drinks(s: &Spot) {
    let goods = print(s.b, "Sillim drinks", 512., 1024., 1., |p| {
        rect(p, "#8d949b", 0., 0., 512., 1024.);
        rect(p, "#e9eef0", 24., 40., 340., 660.);
        for row in 0..6 {
            let base = 138. + f64::from(row) * 108.;
            for i in 0..8 {
                let color = ["#c8322b", "#3f7f4a", "#e2b13c", "#3a6fa8", "#f3f1e8", "#8a5a3a"][((i * 5 + row * 7) % 6) as usize];
                rect(p, color, 36. + f64::from(i) * 40., base - 74., 30., 74.);
            }
            rect(p, "#33373b", 24., base, 340., 10.);
        }
        rect(p, "#1d2023", 388., 200., 100., 200.);
        rect(p, "#d9532c", 400., 216., 76., 44.);
        rect(p, "#1d2023", 60., 780., 270., 130.);
    });
    s.block(Mat::PAINT, [-0.45, 0.95, 0.], [0.88, 1.9, 0.72], 0x8d949b);
    s.face(goods, [-0.45, 0.95, 0.726], [0.86, 1.86]);
    s.block(Mat::PAINT, [0.46, 0.96, 0.], [0.88, 1.92, 0.7], 0x7f8893);
    s.block(Mat::PAINT, [0.46, 0.96, 0.7], [0.82, 1.84, 0.012], 0x878f99);
    s.block(Mat::RUBBER, [0.14, 1., 0.712], [0.04, 0.12, 0.02], 0x1d2023);
}

// ---- Works of art. All are our own drawings in the colours of the photographs. ----

/// Pale flowers on deep blue in a thin frame (29499).
fn blue_flowers(s: &Spot) {
    let key = print(s.b, "Sillim blue flowers", 1024., 560., 1.05, |p| {
        rect(p, "#1c2f9c", 0., 0., 1024., 560.);
        for (x, y, r) in [(210., 330., 120.), (430., 250., 150.), (690., 300., 135.), (880., 210., 90.), (560., 440., 80.)] {
            for (i, color) in ["#3450b8", "#4c69c6", "#6782d2", "#8ba1de"].into_iter().enumerate() {
                p.set_fill_style(css(color));
                for k in 0..7 {
                    let t = f64::from(k) * PI * 2. / 7. + i as f64 * 0.4;
                    let q = r * (0.62 - i as f64 * 0.14);
                    p.begin_path();
                    p.arc(x + js::cos(t) * q, y + js::sin(t) * q, r * (0.38 - i as f64 * 0.07), 0., PI * 2.);
                    p.fill();
                }
            }
        }
    });
    s.block(Mat::STEEL, [0., 1.45, 0.], [2.8, 1.55, 0.05], 0x9da3a5);
    s.face(key, [0., 1.45, 0.054], [2.74, 1.498]);
}
/// Black and white squares over animals in coloured stripes (45273).
fn striped_animals(s: &Spot) {
    let key = print(s.b, "Sillim striped animals", 1024., 540., 1., |p| {
        rect(p, "#17191b", 0., 0., 1024., 540.);
        for row in 0..7 {
            for col in 0..13 {
                if (row + col) % 2 == 0 && (row * 5 + col * 3) % 7 < 4 {
                    rect(p, "#b9bcbc", f64::from(col) * 78., f64::from(row) * 78., 78., 78.);
                    rect(p, "#e6e8e7", f64::from(col) * 78. + 6., f64::from(row) * 78. + 6., 66., 66.);
                }
            }
        }
        let inks = ["#c8322b", "#e2a93c", "#4f8f4a", "#f0ead8", "#8a5a3a", "#3f7f94"];
        // Body, legs, neck and head of each beast in upright stripes.
        let mut turn = 0;
        for (x, y, k) in [(90., 380., 1.1), (330., 400., 0.9), (600., 360., 1.35), (850., 420., 0.8)] {
            for (l, t, w, h) in [(0., 0., 130., 56.), (6., 50., 18., 66.), (100., 50., 18., 66.), (112., -58., 22., 66.), (120., -66., 48., 24.)] {
                for i in 0..(w / 6.) as i32 {
                    turn += 1;
                    rect(p, inks[turn % 6], x + (l + f64::from(i) * 6.) * k, y + t * k, 6. * k + 0.5, h * k);
                }
            }
        }
    });
    s.block(Mat::PAINT, [0., 1.45, 0.], [2.6, 1.4, 0.05], 0x8d9396);
    s.face(key, [0., 1.45, 0.054], [2.54, 1.34]);
}
/// Grey blocks with simple shapes on a long slab (45298).
fn relief_wall(s: &Spot) {
    const GREY: u32 = 0xa9a8ac;
    s.block(Mat::BASE, [0., 1.45, 0.], [3.1, 0.92, 0.08], 0x99989c);
    s.block(Mat::BASE, [0.05, 1.1, 0.08], [1.3, 0.2, 0.04], 0xa19fa4);
    let lay = |u: f64, h: f64, wide: f64, high: f64, out: f64| s.block(Mat::BASE, [u, h, 0.08], [wide, high, out], GREY);
    // Squares in three rows on the left, with a bar, a step or a cross on each.
    for row in 0..3 {
        for col in 0..3 {
            let (u, h) = (-1.38 + f64::from(col) * 0.3, 1.16 + f64::from(row) * 0.29);
            match (row * 2 + col) % 4 {
                0 => {
                    lay(u, h, 0.2, 0.06, 0.06);
                    lay(u, h, 0.06, 0.2, 0.06);
                }
                1 => {
                    lay(u - 0.05, h, 0.08, 0.2, 0.06);
                    lay(u + 0.05, h - 0.05, 0.08, 0.1, 0.06);
                }
                2 => lay(u, h, 0.2, 0.2, 0.05),
                _ => {
                    lay(u, h + 0.07, 0.22, 0.05, 0.06);
                    lay(u, h - 0.07, 0.22, 0.05, 0.06);
                }
            }
        }
    }
    for (u, h, wide) in [(-0.2, 1.72, 0.26), (-0.18, 1.42, 0.24), (0.14, 1.5, 0.3), (0.5, 1.75, 0.24), (0.52, 1.42, 0.2)] {
        lay(u, h, wide, 0.2, 0.05);
        lay(u, h - 0.02, wide * 0.5, 0.1, 0.09);
    }
    // A ball half out of the slab, a cross on its right.
    let [d, x] = s.place(1.02, 0.09);
    s.b.place(&super::globe_lamp::BALL, Mat::BASE, d, x, s.y + 1.48, 0.42, 0.42, 0.42, GREY);
    lay(1.38, 1.48, 0.24, 0.1, 0.1);
    lay(1.38, 1.48, 0.1, 0.36, 0.1);
}
/// A tree of wire that turns from black to blue, a ring behind it and a low
/// guard of glass before it (38440, 41418, 45260).
fn wire_tree(s: &Spot) {
    let (u0, h0) = (-0.35, 1.35);
    const PARTS: f64 = 28.;
    let ring = |i: f64| {
        let t = i / PARTS * PI * 2.;
        s.point(u0 + js::cos(t) * 0.72, h0 + js::sin(t) * 0.72, 0.05)
    };
    for i in js::range(0., PARTS) {
        s.b.rod(Mat::STEEL, ring(i), ring(i + 1.), 0.02, 0x8b8d8e, 0.);
    }
    let rng = random(38440.);
    // Start, heading, length, steps so far and the last step of each limb.
    let mut open = vec![
        ([-0.45, 1.15], 0.95, 0.34, 0, 5),
        ([-0.4, 1.2], -0.5, 0.33, 0, 5),
        ([-0.45, 1.2], 2.2, 0.34, 0, 3),
        ([-0.5, 1.1], 0.2, 0.26, 1, 5),
    ];
    let inks: [u32; 6] = [0x26272b, 0x2a2b36, 0x2b3166, 0x2c4aa6, 0x2f62b8, 0x3f82c0];
    while let Some(([u, h], turn, long, step, last)) = open.pop() {
        let to = [u + js::cos(turn) * long, h + js::sin(turn) * long];
        // The limb to the left stays black.
        let ink = if last == 3 { inks[0] } else { inks[step] };
        let out = 0.1 + rng.next() * 0.12;
        s.b.rod(Mat::PAINT, s.point(u, h, 0.14), s.point(to[0], to[1], out), 0.018 - step as f64 * 0.0022, ink, 0.);
        if step >= last || to[1] < 0.35 || to[1] > 2.45 || js::abs(to[0]) > 1.32 {
            continue;
        }
        let forks = if step < 2 { 2 } else { 2 + usize::from(rng.next() > 0.6) };
        for k in 0..forks {
            let spread = (k as f64 - (forks as f64 - 1.) / 2.) * 0.62 + (rng.next() - 0.5) * 0.4;
            open.push((to, turn + spread, long * (0.78 + rng.next() * 0.16), step + 1, last));
        }
    }
    s.block(Mat::GLASS, [0., 0.5, 0.5], [2.7, 0.94, 0.012], 0xc3d6d2);
    s.block(Mat::STEEL, [0., 0.98, 0.48], [2.74, 0.03, 0.05], STEEL);
    for k in [-1., 1.] {
        s.block(Mat::GLASS, [k * 1.35, 0.5, 0.02], [0.012, 0.94, 0.48], 0xc3d6d2);
        s.block(Mat::STEEL, [k * 1.35, 0.98, 0.02], [0.04, 0.03, 0.48], STEEL);
    }
}

// ---- Street exits ----

const PANEL: u32 = 0xe3e4e2;
const GRANITE: u32 = 0xb9b7b2;

/// Exits under a roof of this file, see `own_hood` in line2_mouths.rs. All that
/// the map knows are alike in the photographs named at `hood`.
pub fn own(e: &Entrance) -> bool {
    !WEB_LOOK && matches!(e.station, "서울지방병무청" | "보라매공원" | "보라매병원" | "당곡" | "서원" | "서울대벤처타운" | "관악산")
}
/// A dark pillar with an amber head stands by every exit (45325, 45327, 45342,
/// 29963, 45284, 45303, 45232, 45271, 23713, 24795).
pub fn totem(e: &Entrance) -> Option<Totem> {
    own(e).then_some(Totem::Black)
}
/// White panels line the stairs (32022, 45301, 45343, 45258).
pub fn lining(e: &Entrance) -> Option<u32> {
    own(e).then_some(0xe2e2de)
}
/// White piers on granite feet, a roof of white panels that rises to a thin
/// edge over the approach and falls along the stairs, tall clear panes, a dark
/// box with the number (45324, 45310, 29965, 45339, 45281, 45303, 45236,
/// 45267, 23657).
pub fn hood(b: &Batch, e: &Entrance, s: &Site) {
    let block = s.block;
    let (front, back) = (-e.length / 2., e.length / 2.);
    let edge = e.width / 2. - 0.13;
    let v0 = front - js::max(0.1, js::min(1., e.apron[2] - 0.3));
    let knee = front + 0.56;
    let v1 = back + js::max(0., js::min(0.12, e.apron[3] - 0.1));
    let out = |room: f64| e.width / 2. + js::max(0., js::min(0.14, room - 0.05));
    let (u0, u1) = (-out(e.apron[0]), out(e.apron[1]));
    let under = |v: f64| if v < knee { 2.72 + 0.3 * (knee - v) / (knee - v0) } else { 2.72 - 0.3 * (v - knee) / (v1 - knee) };
    let deep = |v: f64| if v < knee { 0.36 - 0.24 * (knee - v) / (knee - v0) } else { 0.36 - 0.1 * (v - knee) / (v1 - knee) };
    let cut = |v: f64| {
        let (low, high) = (under(v), under(v) + deep(v));
        [[u0, low, v], [u0, high, v], [u1, high, v], [u1, low, v]]
    };
    prism(b, s, Mat::PAINT, cut(v0), cut(knee), PANEL);
    prism(b, s, Mat::PAINT, cut(knee), cut(v1), PANEL);
    for side in [-1., 1.] {
        let u = side * (e.width / 2. - 0.14);
        block(Mat::BASE, u, 0.27, front + 0.3, 0.46, 0.54, 0.56, GRANITE);
        block(Mat::PAINT, u, 1.7, front + 0.3, 0.4, 2.32, 0.5, PANEL);
        // The joint between its two panels.
        block(Mat::RUBBER, u, 1.62, front + 0.3, 0.404, 0.012, 0.504, 0x8b8d8c);
        panes(b, s, side * edge, knee + 0.04, back, &|v| under(v) + 0.02, 0xc9cdcc);
        for v in js::upto(front + 1.2, back - 0.3, 1.3) {
            block(Mat::LAMP, side * edge * 0.5, under(v) - 0.006, v, 0.13, 0.012, 0.13, 0xf4f3ea);
        }
    }
    let high = under(back) - 1.05;
    block(Mat::GLASS, 0., 1.05 + high / 2., back - 0.1, e.width - 0.3, high, 0.012, 0xa9c4c4);
    // A plain front view of a train in amber, on the edge of the roof.
    let mark = print(b, "Sillim exit mark", 96., 96., 1.05, |p| {
        rect(p, "#e9a21c", 0., 0., 96., 96.);
        rect(p, "#26282b", 24., 16., 48., 50.);
        rect(p, "#e9a21c", 32., 24., 32., 18.);
        rect(p, "#26282b", 18., 74., 60., 7.);
    });
    let lip = v0 + 0.1;
    block(Mat::PAINT, 0., under(lip) + 0.03, lip - 0.07, 0.26, 0.26, 0.06, 0x26282b);
    block(mark, 0., under(lip) + 0.03, lip - 0.104, 0.23, 0.23, 0.006, 0xffffff);
    let sign = print(b, &format!("Sillim exit {} {}", e.station, e.exit), 160., 176., 1.05, |p| {
        rect(p, "#24262a", 0., 0., 160., 176.);
        if e.exit.is_empty() {
            write(p, "출입구", 80., 90., 50., 150., "#f0ab22", 700);
        } else {
            write(p, e.exit, 80., 70., 104., 140., "#f0ab22", 700);
            write(p, "출입구", 80., 146., 26., 120., "#f0ab22", 600);
        }
    });
    // A white pier on granite carries the number at the back and rises above the
    // roof, with slats under the eaves on both sides of it (45311, 45234, 45236).
    if matches!(e.station, "서원" | "서울대벤처타운") {
        let v = v1 + 0.24;
        let low = js::min(0., (s.ground)(0., v)) - 0.1;
        let tall = under(v1) + deep(v1) + 0.26;
        block(Mat::BASE, 0., (low + 0.5) / 2., v, 0.7, 0.5 - low, 0.56, GRANITE);
        block(Mat::PAINT, 0., (0.5 + tall) / 2., v, 0.46, tall - 0.5, 0.44, PANEL);
        block(Mat::RUBBER, 0., 2.2, v, 0.5, 0.52, 0.48, 0x24262a);
        block(sign, 0., 2.2, v + 0.244, 0.46, 0.506, 0.006, 0xffffff);
        let long = e.width / 2. - 0.45;
        for side in [-1., 1.] {
            for i in 0..4 {
                block(Mat::STEEL, side * (0.27 + long / 2.), under(back) - 0.07 - f64::from(i) * 0.1, back - 0.07, long, 0.05, 0.05, 0xc4c7c6);
            }
        }
    }
    let v = front - 0.08;
    let top = under(v);
    block(Mat::RUBBER, 0., 2.38, v, 0.5, 0.54, 0.3, 0x24262a);
    block(sign, 0., 2.38, v - 0.154, 0.48, 0.528, 0.006, 0xffffff);
    for u in [-0.14, 0.14] {
        block(Mat::STEEL, u, (2.65 + top) / 2., v, 0.03, js::max(0.02, top - 2.65), 0.03, 0x8d9396);
    }
}
/// Low walls of granite with steel rails on both sides of the way to the mouth
/// (45324, 45329, 45339, 45281, 45303, 45239, 19066, 23657). `ahead` is the
/// length of that way. Not where people turn to the side at once.
pub fn approach(b: &Batch, e: &Entrance, s: &Site, ahead: f64) {
    if !own(e) {
        return;
    }
    let front = -e.length / 2.;
    let long = js::min(2.4, ahead - 0.7);
    if long < 0.9 {
        return;
    }
    let (near, far) = (front + 0.02, front - long);
    for side in [-1., 1.] {
        let room = if side > 0. { e.apron[1] } else { e.apron[0] };
        if room < 0.3 {
            continue;
        }
        let mid = side * (e.width / 2. + 0.02);
        let (g0, g1) = ((s.ground)(mid, near), (s.ground)(mid, far));
        let low = js::min(g0, g1) - 0.3;
        if !low.is_finite() || low < -2. {
            continue;
        }
        let top = |v: f64| 0.44 + js::min(0.3, js::max(-0.35, g1)) * (near - v) / long;
        let cut = |v: f64, half: f64, low: f64, high: f64| [[mid - half, low, v], [mid - half, high, v], [mid + half, high, v], [mid + half, low, v]];
        prism(b, s, Mat::BASE, cut(far, 0.14, low, top(far)), cut(near, 0.14, low, top(near)), GRANITE);
        let at = |v: f64, h: f64| (s.point)(mid, top(v) + h, v);
        let (v0, v1) = (far + 0.12, near - 0.1);
        for h in [0.34, 0.68] {
            b.rod(Mat::STEEL, at(v0, h), at(v1, h), 0.022, 0xc3c8c9, 0.);
        }
        for v in [v0, v1] {
            b.rod(Mat::STEEL, at(v, 0.34), at(v, 0.68), 0.022, 0xc3c8c9, 0.);
        }
        let n = js::max(2., js::round(long / 0.5));
        for i in js::range(0., n) {
            let v = v0 + 0.16 + (v1 - v0 - 0.32) * i / (n - 1.);
            b.rod(Mat::STEEL, at(v, -0.02), at(v, 0.68), 0.018, 0xc3c8c9, 0.);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::subway_entrances::entrances;

    #[test]
    fn every_exit_of_the_line_has_the_white_roof() {
        assert_eq!(entrances().filter(|e| own(e)).count(), 11);
    }
    #[test]
    fn benches_keep_inside_the_platform() {
        assert_eq!(benches(18.9).collect::<Vec<_>>(), [-14.1, 14.1]);
        assert_eq!(benches(15.).count(), 0);
    }
}
