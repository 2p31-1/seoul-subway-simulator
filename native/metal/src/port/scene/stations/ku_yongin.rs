//! Yongin EverLine: parts found by comparing the stations with their
//! photographs. Numbers are photographs in the ledger. Places and sizes that no
//! photograph fixes are marked as estimates.
use super::canopies::{VENDORS, vendors};
use super::floor_print::{self, PRINT, SHEET};
use super::hall_fittings::{exit_light, print};
use super::ku_survey::chair;
use crate::canvas::{Pen, css};
use crate::course::Platform;
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::{arrow, rect, write};
use crate::scene::geometry::*;
use crate::scene::signs::Signs;

const RED: &str = "#c4262e";

fn shape(p: &Pen, color: &str, points: &[[f64; 2]]) {
    p.set_fill_style(css(color));
    p.begin_path();
    for (i, &[x, y]) in points.iter().enumerate() {
        if i == 0 { p.move_to(x, y) } else { p.line_to(x, y) }
    }
    p.fill();
}
fn dot(p: &Pen, color: &str, x: f64, y: f64, r: f64) {
    p.set_fill_style(css(color));
    p.begin_path();
    p.arc(x, y, r, 0., PI * 2.);
    p.fill();
}

/// Yellow plate with the gap warning (36166, 36160, 36154, 36149, 36143, 36140, 6886).
fn gap_plate(p: &Pen) {
    rect(p, "#f2c91c", 0., 0., 768., 168.);
    shape(p, "#1f1e1b", &[[70., 134.], [130., 30.], [190., 134.]]);
    shape(p, "#f2c91c", &[[88., 124.], [130., 50.], [172., 124.]]);
    rect(p, "#1f1e1b", 126., 72., 8., 30.);
    rect(p, "#1f1e1b", 126., 108., 8., 8.);
    write(p, "발빠짐 주의!", 460., 66., 72., 440., RED, 800);
    write(p, "Watch your step !", 460., 128., 36., 420., "#1f1e1b", 600);
}
/// Grey strip at the hand: the number of the door on the left leaf, three red
/// marks on the right one (6886, 31020, 31033, 4847, 31029).
fn strip(p: &Pen, number: Option<&str>) {
    rect(p, "#6d6661", 0., 0., 800., 100.);
    let (x, turn) = if number.is_some() { (730., -HALF) } else { (70., HALF) };
    dot(p, "#26241f", x, 50., 30.);
    arrow(p, x, 50., 15., turn, "#e8e6e1");
    if let Some(number) = number {
        write(p, number, 520., 53., 66., 200., "#f3f2ee", 700);
        return;
    }
    for x in [170., 260., 350.] {
        dot(p, "#efece8", x, 50., 39.);
        dot(p, RED, x, 50., 34.);
        rect(p, "#f3e3e0", x - 8., 28., 16., 44.);
    }
}
/// How to open the doors by hand: a red head over two rows of pictures.
fn manual(p: &Pen) {
    rect(p, "#f1efe9", 0., 0., 320., 400.);
    rect(p, RED, 0., 0., 320., 74.);
    write(p, "승강장 안전문 수동 개방 요령", 160., 40., 28., 296., "#fff", 700);
    for y in [104., 250.] {
        rect(p, "#d5483f", 20., y, 74., 18.);
        for x in [20., 122., 224.] {
            rect(p, "#8f9596", x, y + 28., 76., 74.);
            rect(p, "#3f4749", x + 22., y + 44., 26., 58.);
        }
        rect(p, "#b9bab5", 20., y + 112., 280., 7.);
    }
}
/// Notice on an emergency door (10969, 10972, 10976, 6879, 29268, 50310).
fn escape(p: &Pen) {
    rect(p, "#f3f1ec", 0., 0., 240., 250.);
    rect(p, RED, 0., 0., 240., 92.);
    write(p, "비상문", 120., 40., 56., 200., "#fff", 800);
    write(p, "EXIT", 120., 76., 20., 160., "#fff", 600);
    for i in 0..5 {
        rect(p, "#4a4a48", 22., 114. + f64::from(i) * 25., if i == 4 { 120. } else { 196. }, 9.);
    }
}
fn band(p: &Pen) {
    rect(p, RED, 0., 0., 1280., 100.);
    write(p, "비상문 EMERGENCY EXIT DOOR 非常門", 640., 53., 52., 1040., "#fff", 700);
}
/// Orange banner with chevrons towards the doors in use.
fn forward(p: &Pen, right: bool) {
    rect(p, "#e2662a", 0., 0., 1280., 280.);
    let mid = if right { 510. } else { 770. };
    write(p, "안쪽으로 이동하여 주시기 바랍니다", mid, 116., 74., 900., "#fff", 700);
    write(p, "Please, move forward", mid, 206., 48., 640., "#fff", 500);
    for i in 0..3 {
        let x = 1030. + f64::from(i) * 70.;
        let points = [[x, 60.], [x + 34., 60.], [x + 84., 140.], [x + 34., 220.], [x, 220.], [x + 50., 140.]];
        shape(p, "#fff", &points.map(|[x, y]| [if right { x } else { 1280. - x }, y]));
    }
}
/// Green head with the last station over a dark list of all stops (217, 6879,
/// 6889, 29266, 31029, 46908 over the doors; 7461, 7527, 33192, 33197 at the windows).
fn route_map(b: &Batch, st: &Platform, own: bool) -> Option<Mat> {
    let stops = &b.course.stations;
    let (first, last) = (stops.first()?, stops.last()?);
    let (mut from, mut to) = if own { (first, last) } else { (last, first) };
    if to.stop.code == st.stop.code {
        (from, to) = (to, from);
    }
    let count = stops.len() as f64;
    Some(print(b, &format!("Yongin map {} to {}", st.stop.code, to.stop.code), 1536., 240., 0.95, |p| {
        rect(p, "#5cb544", 0., 0., 1536., 92.);
        rect(p, "#3b3d3f", 0., 92., 1536., 148.);
        write(p, "용인경전철", 170., 48., 46., 280., "#fff", 600);
        write(p, &format!("{} 방면", to.stop.name), 1220., 48., 58., 560., "#fff", 700);
        rect(p, "#5cb544", 40., 116., 1456., 7.);
        for i in 0..stops.len() {
            let k = if to.index >= from.index { i } else { stops.len() - 1 - i };
            let x = 70. + 1396. * i as f64 / js::max(1., count - 1.);
            let here = stops[k].stop.code == st.stop.code;
            dot(p, "#fff", x, 119., 11.);
            dot(p, "#d9812e", x, 119., 7.);
            write(p, &stops[k].stop.name, x, 164., 27., 88., if here { "#f4cf3a" } else { "#eceae6" }, 600);
            rect(p, "#8f9192", x - 28., 194., 56., 6.);
        }
    }))
}

/// A leaf of a door. `at` is its middle, its lateral place, the side of the
/// platform, the floor and the width. Doors count from the head of the train;
/// that the wheelchair is at the last one is read off 6886, 31020 and 4847.
pub fn leaf(k: &Batch, at: [f64; 5], i: usize, count: usize, o: f64, own: bool) {
    let [d, x, s, f, span] = at;
    let left = o * s * k.layout_sign(d) < 0.;
    let number = if own { count - i } else { i + 1 };
    let last = number == count;
    let q = x + s * (0.021 + k.print_gap(d));
    let wide = span - 0.24;
    k.box_(Mat::PAINT, d, x, f + 0.36, 0.034, 0.18, wide, 0xe9c51f);
    k.face(print(k, "Yongin gap plate", 768., 168., 0.95, gap_plate), d, q, f + 0.36, wide, 0.18, s * HALF, WHITE, 0.);
    k.box_(Mat::PAINT, d, x, f + 1.036, 0.034, 0.1, wide, 0x6d6661);
    let key = if left {
        let text = format!("1-{number}");
        print(k, &format!("Yongin door {text}"), 800., 100., 0.95, |p| strip(p, Some(&text)))
    } else {
        print(k, "Yongin door marks", 800., 100., 0.95, |p| strip(p, None))
    };
    k.face(key, d, q, f + 1.036, wide, 0.1, s * HALF, WHITE, 0.);
    if left && last {
        let key = print(k, "Yongin wheelchair mark", 208., 256., 0.95, |p| {
            rect(p, "#58b53b", 0., 0., 208., 256.);
            chair(p);
        });
        k.box_(Mat::PAINT, d, x, f + 0.68, 0.034, 0.4, 0.34, 0x58b53b);
        k.face(key, d, q, f + 0.68, 0.34, 0.4, s * HALF, WHITE, 0.);
    }
    // The sheet hangs on the right leaf of that door and on the left one of
    // the others (6886, 31020, 4847, 31033).
    if left != last {
        k.box_(Mat::PAINT, d, x, f + 1.5, 0.034, 0.55, 0.44, 0xe6e4de);
        k.face(print(k, "Yongin manual opening", 320., 400., 0.95, manual), d, q, f + 1.5, 0.44, 0.55, s * HALF, WHITE, 0.);
    }
}

/// A fixed pane, by its place from the last door outwards: a plain one, a black
/// panel beside a white service door, two emergency doors and then the panes
/// where no train stops (10969 to 10978, 29268, 29276, 50310, 46633). The size of
/// the panes is that of the grid, so the order is right and the places are estimates.
#[allow(clippy::too_many_arguments)]
pub fn pane(b: &Batch, id: &str, d: f64, l: f64, x: f64, s: f64, f: f64, doors: &[f64], width: f64) {
    let (first, last) = (js::min_of(doors.iter().copied()), js::max_of(doors.iter().copied()));
    // `way` points along the line to the doors.
    let (out, way) = if d < first { (first - width / 2. - d, 1.) } else { (d - last - width / 2., -1.) };
    let place = if out < 0. || l < 1. { 0. } else { js::floor(out / l) };
    if place == 1. {
        let (dark, pale) = (d + way * l / 4., d - way * l / 4.);
        b.box_(Mat::RUBBER, dark, x, f + 1.13, 0.118, 2.262, l / 2., 0x15181b);
        b.box_(Mat::STEEL, dark, x + s * 0.06, f + 1.2, 0.004, 0.012, l / 2., 0x3a3f43);
        let key = print(b, "Yongin green plate", 160., 256., 0.95, |p| {
            rect(p, "#7ccb4e", 0., 0., 160., 256.);
            rect(p, "#eef4e8", 18., 22., 124., 60.);
            for y in [104., 130., 156.] {
                rect(p, "#3f7d2c", 22., y, 116., 10.);
            }
            rect(p, "#9ad877", 18., 184., 124., 54.);
        });
        b.face(key, dark, x + s * (0.064 + b.print_gap(dark)), f + 1.94, 0.22, 0.35, s * HALF, WHITE, 0.);
        b.box_(Mat::BASE, pale, x, f + 1.13, 0.118, 2.262, l / 2., 0xe6e8e6);
        // The outline of the service door and its black lock.
        let (w, t) = (l / 2. - 0.16, x + s * 0.06);
        for o in [-1., 1.] {
            b.box_(Mat::RUBBER, pale + o * w / 2., t, f + 1.1, 0.004, 1.9, 0.01, 0x7d8285);
        }
        for y in [0.15, 2.05] {
            b.box_(Mat::RUBBER, pale, t, f + y, 0.004, 0.01, w, 0x7d8285);
        }
        b.box_(Mat::RUBBER, pale + way * (w / 2. - 0.06), t, f + 1.12, 0.02, 0.24, 0.05, 0x1c1f21);
        return;
    }
    let low = if place >= 2. { 0.72 } else { 1.02 };
    let wide = l - 0.33;
    b.box_(Mat::PAINT, d, x, f + low, 0.031, 0.1, wide, 0xb23238);
    if wide > 0.6 {
        b.face(print(b, "Yongin emergency band", 1280., 100., 0.95, band), d, x + s * (0.019 + b.print_gap(d)), f + low, wide, 0.1, s * HALF, WHITE, 0.);
    }
    if place == 2. || place == 3. {
        // The handles meet in the middle of the pair.
        let e = if place == 2. { -way } else { way };
        b.box_(Mat::STEEL, d + e * (l / 2. - 0.055), x + s * 0.06, f + 1.12, 0.012, 0.3, 0.06, 0xc9cdce);
        b.box_(Mat::RUBBER, d + e * (l / 2. - 0.055), x + s * 0.068, f + 1.12, 0.006, 0.2, 0.03, 0x2a2e31);
        b.face(print(b, "Yongin emergency notice", 240., 250., 0.95, escape), d + e * (l / 2. - 0.34), x + s * (0.02 + b.print_gap(d)), f + 1.6, 0.3, 0.32, s * HALF, WHITE, 0.);
    }
    // Giheung 10964 to 10967 and 50310, Kangnam Univ. 6880 and 6881, Everland 46633.
    if place >= 4. && matches!(id, "Y110" | "Y111" | "Y124") && l > 1.2 {
        let right = way * s * b.layout_sign(d) > 0.;
        let name = if right { "Yongin move right" } else { "Yongin move left" };
        let tall = (l - 0.3) * 280. / 1280.;
        b.box_(Mat::PAINT, d, x, f + 2.17 - tall / 2., 0.031, tall, l - 0.3, 0xe2662a);
        b.face(print(b, name, 1280., 280., 0.95, |p| forward(p, right)), d, x + s * (0.019 + b.print_gap(d)), f + 2.17 - tall / 2., l - 0.3, tall, s * HALF, WHITE, 0.);
    }
}

/// What lies along the row of doors. `x` is the middle of the screens.
#[allow(clippy::too_many_arguments)]
pub fn row(b: &Batch, st: &Platform, doors: &[f64], edge: f64, x: f64, s: f64, f: f64, width: f64, top: f64, [a, z]: [f64; 2]) {
    let own = s == st.side;
    for (i, &d) in doors.iter().enumerate() {
        // White lamp in the head under the names (6878, 6886, 31020, 31033, 4847).
        b.box_(Mat::LIGHT, d, x + s * 0.13, top + 0.125, 0.012, 0.024, 0.32, 0xf2f3f0);
        // Dark strip with the number of the door between two red ones, behind
        // the studs (36166, 36160, 36154, 36149, 36143, 36140).
        let number = if own { doors.len() - i } else { i + 1 };
        let text = format!("1-{number}");
        let key = print(b, &format!("Yongin floor {text}"), 2240., 128., 0.8, |p| {
            rect(p, "#85827b", 0., 0., 2240., 128.);
            for x in [8., 1592.] {
                rect(p, RED, x, 6., 640., 116.);
                rect(p, "#f0c92a", x + 40., 24., 560., 80.);
                write(p, "안전 대기선", x + 320., 66., 70., 500., RED, 800);
            }
            for (x, w) in [(816., 190.), (1020., 200.), (1234., 190.)] {
                rect(p, "#33322f", x, 6., w, 116.);
            }
            write(p, "안전선", 911., 66., 62., 180., "#f0c92a", 700);
            write(p, &text, 1120., 66., 66., 180., "#e8e6e0", 700);
            write(p, "진입금지", 1329., 66., 50., 180., "#f0c92a", 700);
            for x in [664., 1440.] {
                shape(p, "#255f77", &[[x, 122.], [x + 68., 10.], [x + 136., 122.]]);
            }
        });
        b.face(key, d, edge + s * 1.035, f + SHEET, 2.6, 0.148, s * HALF, WHITE, -HALF);
        // Blue footprints on both sides of the way out (36140, 36143, 36149).
        for o in [-1., 1.] {
            for k in [-0.075, 0.075] {
                let at = d + o * (width / 2. + 0.2) + k;
                for (color, up, grow) in [(0x3a62ad_u32, SHEET, 0.014), (0xd7dee6, SHEET + PRINT, 0.)] {
                    floor_print::disc(b, Mat::PAINT, [at, edge + s * 1.33], f + up, 0.042 + grow, color);
                    floor_print::disc(b, Mat::PAINT, [at, edge + s * 1.45], f + up, 0.032 + grow, color);
                }
            }
        }
    }
    // The route over the emergency doors, on both sides of the doors in use.
    let Some(map) = route_map(b, st, own) else { return };
    let off = width / 2. + 4.9;
    for d in [js::min_of(doors.iter().copied()) - off, js::max_of(doors.iter().copied()) + off] {
        if d > a + 1.7 && d < z - 1.7 {
            b.face(map, d, x + s * 0.134, top + 0.36, 3.2, 0.5, s * HALF, WHITE, 0.);
        }
    }
}

fn plan(p: &Pen) {
    rect(p, "#b4b7b6", 0., 0., 370., 975.);
    rect(p, "#b9b4cf", 14., 14., 342., 440.);
    write(p, "역 이용안내 및 비상대피도", 185., 52., 28., 310., "#2c2b38", 700);
    write(p, "Station Guide & Evacuation Map", 185., 84., 17., 300., "#2c2b38", 500);
    shape(p, "#8dc3c4", &[[14., 330.], [200., 230.], [356., 300.], [356., 454.], [14., 454.]]);
    for (i, color) in ["#4b8fb5", "#8e86bd", "#6b6f8f"].iter().enumerate() {
        let y = 150. + i as f64 * 78.;
        shape(p, color, &[[80., y + 40.], [200., y], [312., y + 24.], [186., y + 68.]]);
    }
    for x in [130., 240.] {
        rect(p, "#d0483f", x, 170., 9., 180.);
    }
    rect(p, "#4d7d80", 14., 454., 342., 150.);
    for i in 0..6 {
        let y = 470. + f64::from(i) * 21.;
        rect(p, "#dfe9e6", 30., y, 120., 9.);
        rect(p, "#c5dad9", 170., y, 170., 9.);
    }
    rect(p, "#f1f3ee", 40., 632., 130., 100.);
    rect(p, "#3f9350", 40., 632., 130., 26.);
    rect(p, "#26282a", 236., 634., 100., 46.);
}
fn hydrant(p: &Pen) {
    rect(p, "#adb0af", 0., 0., 330., 860.);
    rect(p, "#7f8382", 0., 262., 330., 4.);
    rect(p, "#7f8382", 0., 400., 330., 4.);
    rect(p, "#17191b", 46., 34., 236., 200.);
    rect(p, "#4a5054", 130., 60., 130., 100.);
    rect(p, "#c3224a", 156., 124., 96., 102.);
    write(p, "SOS", 204., 168., 34., 88., "#fff", 800);
    write(p, "비상전화", 204., 204., 20., 88., "#fff", 600);
    dot(p, "#26282a", 82., 372., 12.);
    for i in 0..5 {
        for j in 0..5 {
            dot(p, "#6d7170", 214. + f64::from(i) * 14., 306. + f64::from(j) * 14., 4.);
        }
    }
    for (i, text) in ["소", "화", "전"].iter().enumerate() {
        write(p, text, 165., 500. + i as f64 * 110., 58., 80., "#33363a", 700);
    }
}
/// Along the windows: the hydrant with the telephone beside the plan of the
/// station (2401, 3073, 7403, 7407, 36155, 36161, 36168, 45147, 47032), a stocked
/// drink machine (36144, 36150, 36167; a blue one at Everland, 46634), the route
/// (7461, 7527, 33192, 33197) and the lit exit mark (18835, 18840, 18842 to 18844).
/// `s` points to the wall and `x` is the middle of the row.
#[allow(clippy::too_many_arguments)]
pub fn fittings(b: &Batch, st: &Platform, [c, v]: [f64; 2], x: f64, wall: f64, s: f64, f: f64, [a, z]: [f64; 2]) {
    let id = &*st.stop.code;
    let (q, yaw) = (x - s * (0.186 + b.print_gap(c)), -s * HALF);
    b.box_(Mat::STEEL, c - 0.37, x, f + 0.86, 0.36, 1.72, 0.68, 0xa8abaa);
    b.face(print(b, "Yongin hydrant", 330., 860., 0.85, hydrant), c - 0.37, q, f + 0.86, 0.66, 1.7, yaw, WHITE, 0.);
    b.box_(Mat::RED, c - 0.37 - 0.17, q - s * 0.02, f + 1.09, 0.05, 0.075, 0.075, 0xd83a35);
    b.box_(Mat::STEEL, c + 0.37, x, f + 0.98, 0.36, 1.96, 0.76, 0xa8abaa);
    b.face(print(b, "Yongin station plan", 370., 975., 0.9, plan), c + 0.37, q, f + 0.98, 0.74, 1.94, yaw, WHITE, 0.);
    b.box_(Mat::PAINT, c - 0.9, x, f + 0.03, 0.26, 0.06, 0.26, 0xb42a29);
    b.pole(Mat::PAINT, c - 0.9, x, f + 0.29, 0.075, 0.46, 0xb42a29);
    b.pole(Mat::RUBBER, c - 0.9, x, f + 0.56, 0.03, 0.08, 0x202326);
    let paint = if id == "Y124" { [0x1f5fae] } else { [VENDORS[0]] };
    vendors(b, v + 0.62, x, f, -s, &paint, false);
    // Beyond the name boards at both ends. The place is an estimate.
    if let Some(map) = route_map(b, st, s == st.side) {
        for d in [st.d - 15.7, st.d + 15.7] {
            if d < a + 2.2 || d > z - 2.2 {
                continue;
            }
            let q = wall - s * 0.7;
            b.box_(Mat::PAINT, d, q, f + 1.9, 0.05, 0.5, 3., 0x3b3d3f);
            b.face(map, d, q - s * (0.029 + b.print_gap(d)), f + 1.9, 2.98, 0.466, yaw, WHITE, 0.);
            for k in [-1.2, 1.2] {
                b.rod(Mat::STEEL, b.coord(d + k, q, f + 1.9), b.coord(d + k, wall - s * 0.05, f + 1.9), 0.018, 0x8b8d8b, 0.);
            }
        }
    }
    // The height of the mark is an estimate.
    if matches!(id, "Y111" | "Y124") {
        return;
    }
    let (d, y) = (st.d - 8.5, f + 2.72);
    exit_light(b, d, wall - s * 0.8, y, 0.);
    b.rod(Mat::STEEL, b.coord(d, wall - s * 0.63, y), b.coord(d, wall - s * 0.05, y), 0.02, 0x8b8d8b, 0.);
}

/// Colour of the panels over the platforms below the hall. They are pale in the
/// photographs with the lamps on (6881, 6886, 46634); the strength is an estimate.
pub fn soffit() -> crate::geom::Color {
    tint(0xb5a79c, 4.5)
}
/// Column in white glazed tiles with a steel foot, under a smooth flared head
/// (6881, 18832, 46634). The size of the tiles is an estimate.
pub fn column(b: &Batch, d: f64, x: f64, f: f64, y: f64) -> bool {
    if WEB_LOOK {
        return false;
    }
    const R: f64 = 0.52;
    let head = y - 0.72;
    b.pole(Mat::BASE, d, x, (f + head) / 2., R, head - f, 0xe4e5e2);
    for h in js::upto(f + 0.31, head - 0.08, 0.17) {
        b.pole(Mat::BASE, d, x, h, R + 0.002, 0.007, 0xa3a5a2);
    }
    for i in js::range(0., 28.) {
        let t = i * PI / 14.;
        b.box_(Mat::BASE, d + js::cos(t) * R, x + js::sin(t) * R, (f + head) / 2., 0.007, head - f, 0.007, 0xa3a5a2);
    }
    b.pole(Mat::STEEL, d, x, f + 0.07, 0.54, 0.14, 0xb7b4ac);
    b.pole(Mat::STEEL, d, x, y - 0.76, 0.535, 0.09, 0xb7b4ac);
    for j in js::range(0., 18.) {
        b.pole(Mat::PAINT, d, x, head + (j + 0.5) * 0.04, 0.54 + 0.27 * (j + 0.5) / 18., 0.041, 0xc9c4ba);
    }
    true
}

/// Lightning rods on the roof, two at each end (8632, 8642, 8649, 8655, 8671,
/// 8679, 8699, 9055, 19059, 19079, 25108, 25478, 45111). Height and distance from
/// the ends are estimates. `top` is the height of the roof.
pub fn masts(b: &Batch, [a, z]: [f64; 2], mid: f64, half: f64, top: impl Fn(f64, f64) -> f64) {
    if WEB_LOOK {
        return;
    }
    for d in [a + 2.5, z - 2.5] {
        for s in [-1., 1.] {
            let x = mid + s * half * 0.55;
            let y = top(d, x);
            b.box_(Mat::STEEL, d, x, y + 0.04, 0.24, 0.16, 0.24, 0x9a9d9c);
            b.pole(Mat::STEEL, d, x, y + 0.6, 0.032, 1.2, 0xa9acab);
            b.pole(Mat::STEEL, d, x, y + 1.8, 0.014, 1.3, 0xa9acab);
        }
    }
}

/// On the island of Giheung: the name on a tall black post (2649, 2735, 5772), a
/// clear bin and a white kiosk by the lamp post with yellow rings (10967, 10968,
/// 29508, 50309, 50313). Places along the platform are estimates.
pub fn island(b: &Batch, st: &Platform, labels: &Signs, mid: f64, f: f64) {
    if WEB_LOOK {
        return;
    }
    let dir = b.course.dir;
    let d = st.d + dir * 13.6;
    b.pole(Mat::PAINT, d, mid, f + 1.25, 0.075, 2.5, 0x202224);
    b.box_(Mat::RUBBER, d, mid, f + 2.72, 0.1, 0.62, 3., 0x30333f);
    for t in [-1., 1.] {
        b.face(labels.name_for(t == st.side), d, mid + t * (0.056 + b.print_gap(d)), f + 2.72, 2.94, 0.58, t * HALF, WHITE, 0.);
    }
    for h in [1.5, 1.72] {
        b.pole(Mat::PAINT, st.d + dir * 10.4, mid, f + h, 0.078, 0.09, 0xe8c21d);
    }
    let d = st.d + dir * 11.2;
    let (bin, kiosk) = (mid - 0.36, mid + 0.36);
    b.box_(Mat::GLASS, d, bin, f + 0.74, 0.46, 0.46, 0.46, 0xe3e8e8);
    b.box_(Mat::GLASS, d, bin, f + 0.3, 0.3, 0.42, 0.3, 0xcfd4d4);
    for h in [0.04, 0.95] {
        b.box_(Mat::RUBBER, d, bin, f + h, 0.5, 0.06, 0.5, 0x1f2224);
    }
    for o in [-0.22, 0.22] {
        for t in [-0.22, 0.22] {
            b.box_(Mat::STEEL, d + o, bin + t, f + 0.5, 0.024, 0.88, 0.024, 0xd3d6d6);
        }
    }
    b.box_(Mat::BASE, d, kiosk, f + 0.52, 0.42, 1.04, 0.3, 0xeceeec);
    b.box_r(Mat::RUBBER, d, kiosk, f + 1.16, 0.4, 0.28, 0.05, 0x1c1f22, 0., 0.3, 0.);
}
