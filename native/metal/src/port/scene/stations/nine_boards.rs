//! Boards of the platforms in the first phase of Line 9: lit advertisements that lean
//! out over the screens, the stand with the maps of the area and the station, the
//! timetable beside a name, green strips on the granite foot of the wall and a wheeled
//! fire extinguisher. The sheets are our own.
use crate::canvas::{Align, Baseline, Font, Pen, css};
use crate::js::{self, PI};
use crate::material::Mat;
use crate::scene::geometry::{Batch, HALF, WHITE};
use crate::scene::korean_signs::station_font;
use crate::scene::stations::hall_fittings::print as lit;
use crate::scene::stations::line2_campus::print;
use crate::scene::stations::{nine_wall, nine_wells};

/// Where they are seen: 728, 731, 732, 733, 735, 47, 736, 497, 737, 49, 48 and 7379.
/// No photograph of the other stations shows one.
pub fn has_adverts(code: u32) -> bool {
    matches!(code, 903 | 907 | 909 | 911 | 914 | 915 | 917 | 919 | 920 | 921 | 924)
}

fn stroke(p: &Pen, ink: &str, wide: f64, points: &[[f64; 2]]) {
    p.set_stroke_style(css(ink));
    p.set_line_width(wide);
    p.begin_path();
    for (i, &[x, y]) in points.iter().enumerate() {
        if i == 0 { p.move_to(x, y) } else { p.line_to(x, y) }
    }
    p.stroke();
}
fn rect(p: &Pen, ink: &str, [x, y, w, h]: [f64; 4]) {
    p.set_fill_style(css(ink));
    p.fill_rect(x, y, w, h);
}
fn say(p: &Pen, text: &str, [x, y]: [f64; 2], size: f64, ink: &str, align: Align) {
    p.set_fill_style(css(ink));
    p.set_text_align(align);
    p.set_text_baseline(Baseline::Middle);
    p.set_font(Font::new(station_font(false, text), 600, size));
    p.fill_text(text, x, y, None);
}

/// Between the second and the third door of a car, from the lower louvres of the door
/// head to the ceiling: 49, 731, 733 and 735. `front` is the face of the head and `top` the ceiling. Read
/// against the panes below it the box is 1.9 m long; the lean is an estimate.
pub fn advert(b: &Batch, index: usize, d: f64, front: f64, s: f64, top: f64) {
    const TILT: f64 = 0.24;
    const LONG: f64 = 1.9;
    const TALL: f64 = 0.9;
    const DEEP: f64 = 0.09;
    let sheet = nine_wells::advert(b, index % 2 == 1);
    // The lower back corner touches the head.
    let (q, y) = (front + s * (0.03 + DEEP * js::cos(TILT) + TALL / 2. * js::sin(TILT)), top - 0.03 - TALL / 2. * js::cos(TILT));
    let at = |out: f64, up: f64| (q + s * (out * js::cos(TILT) + up * js::sin(TILT)), y - out * js::sin(TILT) + up * js::cos(TILT));
    let (x, h) = at(-DEEP / 2., 0.);
    b.box_r(Mat::PAINT, d, x, h, DEEP, TALL, LONG, 0xc9c9d0, 0., 0., -s * TILT);
    let (x, h) = at(0.004, 0.);
    b.face(sheet, d, x, h, LONG - 0.05, TALL - 0.05, s * HALF, WHITE, TILT);
    // Black arms from the head to the upper edge.
    let (back, h) = at(-DEEP, TALL * 0.3);
    for o in [-0.36, 0.36] {
        b.box_(Mat::RUBBER, d + o * LONG, (front + back) / 2., h, js::abs(back - front) + 0.02, 0.07, 0.05, 0x1c1d20);
    }
}

/// Upright sheet on the fixed pane under such a box: 731 at Gayang and 47 at Yeouido.
/// `x` is the middle of the glass. The size is read against the pane.
pub fn pane(b: &Batch, orange: bool, d: f64, x: f64, s: f64, f: f64) {
    let sheet = if orange {
        print(b, "nine-pane-orange", 640., 960., |p, w, h| {
            rect(p, "#e8862c", [0., 0., w, h]);
            rect(p, "#f6e3c4", [60., 440., w - 120., 380.]);
            say(p, "마음 놓고 타는", [w / 2., 150.], 64., "#fff6e6", Align::Center);
            say(p, "우리 지하철", [w / 2., 260.], 88., "#fff6e6", Align::Center);
            for (i, tone) in ["#5b7f9c", "#c25b45", "#7c9a5a"].iter().enumerate() {
                let x = 190. + i as f64 * 130.;
                p.set_fill_style(css(tone));
                p.begin_path();
                p.arc(x, 560., 44., 0., PI * 2.);
                p.fill();
                rect(p, tone, [x - 50., 616., 100., 204.]);
            }
        })
    } else {
        print(b, "nine-pane-night", 640., 960., |p, w, h| {
            rect(p, "#141a33", [0., 0., w, h]);
            for i in 0..60 {
                let (x, y) = (f64::from(i * 97 % 640), f64::from(i * 53 % 700));
                rect(p, "#c9d2ee", [x, y, 3., 3.]);
            }
            say(p, "별을 보러 가는 길", [w / 2., 200.], 70., "#eef1fb", Align::Center);
            say(p, "광고 문의", [w / 2., 300.], 40., "#aeb8da", Align::Center);
            stroke(p, "#e9e2cf", 60., &[[320., 520.], [320., 740.]]);
            stroke(p, "#e08a3a", 34., &[[320., 750.], [320., 880.]]);
        })
    };
    b.face(sheet, d, x + s * 0.05, f + 1.17, 1.3, 1.95, s * HALF, WHITE, 0.);
}

/// Streets round the station with a yellow list beside them, the platform in outline
/// and a pale notice.
fn area(p: &Pen) {
    rect(p, "#dfe4f0", [0., 0., 512., 640.]);
    for i in 0..9 {
        for j in 0..8 {
            let tone = ["#eef0f6", "#e6e4ee", "#f3f1ee", "#dce8dc"][(i * 5 + j * 3) % 4];
            let (x, y) = (i as f64 * 54. - 40. + j as f64 * 9., j as f64 * 92. - 30. - i as f64 * 10.);
            rect(p, tone, [x, y, 44., 78.]);
        }
    }
    for y in [150., 420.] {
        stroke(p, "#f7e7a8", 16., &[[0., y + 40.], [400., y - 40.]]);
    }
    stroke(p, "#f7e7a8", 20., &[[120., 0.], [230., 640.]]);
    stroke(p, "#b59a55", 9., &[[0., 330.], [170., 300.], [400., 270.]]);
    rect(p, "#c9a03c", [150., 268., 74., 60.]);
    for [x, y] in [[96., 262.], [246., 236.], [122., 350.], [262., 324.]] {
        rect(p, "#e7c21a", [x, y, 24., 24.]);
    }
    rect(p, "#f0cf3a", [400., 0., 112., 640.]);
    for i in 0..15 {
        let y = 34. + f64::from(i) * 40.;
        rect(p, "#3b3730", [412., y, 16., 16.]);
        rect(p, "#8c7a35", [436., y + 2., 40. + f64::from(i * 7 % 5) * 6., 5.]);
        rect(p, "#8c7a35", [436., y + 11., 28. + f64::from(i * 3 % 4) * 8., 4.]);
    }
}
fn plan(p: &Pen) {
    rect(p, "#e9edf6", [0., 0., 576., 640.]);
    rect(p, "#c6cad6", [0., 0., 576., 66.]);
    say(p, "역 안내도", [24., 34.], 32., "#34363c", Align::Left);
    say(p, "Station Map", [170., 36.], 22., "#5f636d", Align::Left);
    // Two floors one above the other, drawn aslant.
    for (y, ink, long) in [(210., "#c2c8d8", 300.), (330., "#aab2c9", 340.), (480., "#5b6277", 380.)] {
        let (x, r) = (100., long * 0.42);
        p.set_fill_style(css(ink));
        p.begin_path();
        p.move_to(x, y);
        p.line_to(x + long, y - r * 0.5);
        p.line_to(x + long + 24., y - r * 0.5 + 34.);
        p.line_to(x + 24., y + 34.);
        p.fill();
    }
    for [x, y] in [[180., 250.], [300., 208.], [262., 372.], [372., 330.]] {
        stroke(p, "#8d95ab", 9., &[[x, y - 60.], [x + 26., y + 50.]]);
    }
    say(p, "B1", [52., 214.], 30., "#50545f", Align::Center);
    say(p, "B2", [52., 344.], 30., "#50545f", Align::Center);
    say(p, "B3", [52., 494.], 30., "#50545f", Align::Center);
    rect(p, "#d8473c", [306., 414., 14., 14.]);
    rect(p, "#c98a2b", [0., 610., 576., 30.]);
}
fn pale(p: &Pen) {
    rect(p, "#eef1f8", [0., 0., 512., 640.]);
    say(p, "지하철 이용 안내", [256., 84.], 40., "#4a5160", Align::Center);
    for i in 0..11 {
        rect(p, "#aeb6c6", [60., 160. + f64::from(i) * 40., 300. + f64::from(i * 5 % 7) * 14., 8.]);
    }
}

/// Grey-brown slab of about 2.9 by 2.25 m with a ribbed foot and three lit sheets:
/// 728, 734, 531, 497 and 735.
pub fn stand(b: &Batch, d: f64, wall: f64, s: f64, f: f64) {
    const LONG: f64 = 2.9;
    const TALL: f64 = 2.25;
    const DEEP: f64 = 0.16;
    let front = wall + s * (0.02 + DEEP);
    b.box_(Mat::PAINT, d, wall + s * (0.02 + DEEP / 2.), f + TALL / 2., DEEP, TALL, LONG, 0x77706c);
    for i in 0..14 {
        b.box_(Mat::PAINT, d, front + s * 0.003, f + 0.07 + 0.04 * f64::from(i), 0.006, 0.016, LONG, 0x625b58);
    }
    let sheets = [
        lit(b, "nine-stand-area", 512., 640., 1.1, area),
        lit(b, "nine-stand-plan", 576., 640., 1.1, plan),
        lit(b, "nine-stand-pale", 512., 640., 1.1, pale),
    ];
    // From the left of the reader.
    let hand = s * b.layout_sign(d);
    let mut from = -1.38;
    for (sheet, wide) in sheets.into_iter().zip([0.88, 0.98, 0.82]) {
        b.face(sheet, d + hand * (from + wide / 2.), front + s * 0.004, f + 1.38, wide, 1.32, s * HALF, WHITE, 0.);
        from += wide + 0.04;
    }
}

/// The panel next to a name with the times of the trains, white columns on pale grey
/// under a dark head: 733 and 7379.
/// Only the hours can be read.
pub fn timetable(b: &Batch, d: f64, wall: f64, s: f64, f: f64) {
    let sheet = print(b, "nine-times", 1024., 480., |p, w, h| {
        rect(p, "#d5d6d2", [0., 0., w, h]);
        rect(p, "#3f4246", [0., 0., w, 104.]);
        say(p, "열차시각표", [36., 54.], 48., "#f0f0ec", Align::Left);
        say(p, "Timetable", [290., 58.], 30., "#c3c5c6", Align::Left);
        for (k, title) in ["평일", "토요일", "휴일"].iter().enumerate() {
            let x = 30. + k as f64 * 330.;
            rect(p, "#e9eae6", [x, 122., 306., 340.]);
            say(p, title, [x + 153., 142.], 24., "#3f4246", Align::Center);
            for i in 0..20 {
                let y = 168. + i as f64 * 14.4;
                say(p, &format!("{:02}", (i + 5) % 24), [x + 8., y], 13., "#3f4246", Align::Left);
                for m in 0..[5, 9, 12, 12, 9, 7, 7][(i + k) % 7] {
                    rect(p, "#8b8e90", [x + 36. + f64::from(m) * 22., y - 3., 13., 6.]);
                }
            }
        }
    });
    let [middle, tall] = nine_wall::NAME;
    b.face(sheet, d, wall + s * 0.021, f + middle, nine_wall::PANEL - 0.014, tall - 0.014, s * HALF, WHITE, 0.);
}

/// Pale green strips that glow in the dark, with a double arrow at either end, high on
/// the granite: 27314, 35226, 35202 and 7379. The arrows point to the stairs. One on
/// every other panel is an estimate; the photographs have them 0.9 to 3 m apart.
pub fn strips(b: &Batch, [a, z]: [f64; 2], wall: f64, s: f64, f: f64, mid: f64) {
    let mut d = mid + js::ceil((a + 1. - mid) / 3.) * 3.;
    while d < z - 1. {
        let to_right = (mid - d) * s * b.layout_sign(d) > 0.;
        let draw = |p: &Pen, w: f64, h: f64, way: f64| {
            rect(p, "#b4dcb6", [0., 0., w, h]);
            for x in [40., 74., w - 74., w - 40.] {
                stroke(p, "#2c7a4a", 9., &[[x - way * 9., 8.], [x + way * 9., h / 2.], [x - way * 9., h - 8.]]);
            }
        };
        let sheet = if to_right {
            lit(b, "nine-strip-right", 640., 56., 0.85, |p| draw(p, 640., 56., 1.))
        } else {
            lit(b, "nine-strip-left", 640., 56., 0.85, |p| draw(p, 640., 56., -1.))
        };
        b.face(sheet, d, wall + s * 0.017, f + 0.44, 0.52, 0.045, s * HALF, WHITE, 0.);
        d += 3.;
    }
}

/// A red bottle on two wheels with a bent handle: 49, 497, 531 and 734.
pub fn extinguisher(b: &Batch, d: f64, wall: f64, s: f64, f: f64) {
    let x = wall + s * 0.32;
    const RED: u32 = 0xb0201c;
    b.pole(Mat::PAINT, d, x, f + 0.44, 0.125, 0.64, RED);
    b.pole(Mat::PAINT, d, x, f + 0.79, 0.085, 0.07, RED);
    b.pole(Mat::RUBBER, d, x, f + 0.86, 0.035, 0.1, 0x1c1d1f);
    for o in [-0.15, 0.15] {
        let hub = |k: f64| b.coord(d + o + k * 0.025, x - s * 0.1, f + 0.11);
        b.rod(Mat::RUBBER, hub(-1.), hub(1.), 0.11, 0x17181a, 0.);
        b.rod(Mat::PAINT, b.coord(d + o * 0.75, x - s * 0.12, f + 0.12), b.coord(d + o * 0.75, x - s * 0.16, f + 1.02), 0.012, RED, 0.);
    }
    let bar = |o: f64| b.coord(d + o, x - s * 0.16, f + 1.02);
    b.rod(Mat::RUBBER, bar(-0.13), bar(0.13), 0.014, 0x1c1d1f, 0.);
    // The hose hangs beside the bottle.
    let hose: Vec<_> = (0..=8)
        .map(|i| {
            let t = f64::from(i) / 8.;
            b.coord(d + 0.05 + 0.13 * js::sin(PI * t), x + s * 0.1, f + 0.86 - 0.5 * t)
        })
        .collect();
    for pair in hose.windows(2) {
        b.rod(Mat::RUBBER, pair[0], pair[1], 0.013, 0x1c1d1f, 0.);
    }
}
