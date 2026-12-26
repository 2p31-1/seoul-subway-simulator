//! What hangs from the ceilings of ticket halls and platforms and lies in their
//! floors.
//! Photographs: green exit lights 21443, 19320, 28717, 30087 and 26087, smoke
//! curtains with a striped edge 26315, 25290 and others at `STRIPED`,
//! grilles and round outlets 27813, 19320 and 29605, dark camera domes 19320
//! and 30462, green plates in the floor 18881, 30045, 29717, 29495 and 29842. Where
//! each part hangs and how large it is are estimates.
use super::ceiling_cameras::{self, Eye};
use super::globe_lamp::BALL;
use super::own_halls::Post;
use super::platform_form::{Vents, air_outlet};
use crate::canvas::{Align, Baseline, Font, Pen, canvas_map, css};
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK, mat};
use crate::scene::concourse::Hall;
use crate::scene::geometry::*;
use crate::scene::korean_signs::station_font;
use std::sync::Arc;

/// Height of a smoke curtain below the ceiling.
const CURTAIN: f64 = 0.46;
/// From the gates to the smoke curtain, along the second pair of columns.
const CURTAIN_AT: f64 = 9.1;
/// Halls whose photographs show a smoke curtain with a striped edge: 26921,
/// 26315, 30087, 30277, 29329, 29325, 29322, 29548, 30288, 33295, 25290,
/// 29827, 33717, 30372 and 25403.
const STRIPED: [(&str, &[&str]); 5] = [
    ("K2", &["211-1", "222", "224"]),
    ("K3", &["309", "312", "313", "315", "320", "323", "329"]),
    ("K4", &["419"]),
    ("K5", &["522", "530"]),
    ("K7", &["721", "723"]),
];
/// Whether the hall has one, and whether its stripes are red (28717).
fn curtain_of(route: &str, id: &str) -> Option<bool> {
    let line = route.get(..2).unwrap_or(route);
    if (line, id) == ("K5", "527") {
        return Some(true);
    }
    STRIPED.iter().any(|(k, ids)| *k == line && ids.contains(&id)).then_some(false)
}
/// `glow` is the brightness of the whole print. At zero it is black.
pub(in crate::scene) fn print(b: &Batch, name: &str, w: f64, h: f64, glow: f64, draw: impl FnOnce(&Pen)) -> Mat {
    let key = mat(name);
    if !b.kit.has(key) {
        b.kit.sign(name, &Arc::new(canvas_map(w, h, |p, _, _| draw(p))), glow);
    }
    b.own_sign(key);
    key
}
fn rect(p: &Pen, color: &str, x: f64, y: f64, w: f64, h: f64) {
    p.set_fill_style(css(color));
    p.fill_rect(x, y, w, h);
}
fn stroke(p: &Pen, color: &str, wide: f64, points: &[[f64; 2]]) {
    p.set_stroke_style(css(color));
    p.set_line_width(wide);
    p.begin_path();
    for (i, &[x, y]) in points.iter().enumerate() {
        if i == 0 { p.move_to(x, y) } else { p.line_to(x, y) }
    }
    p.stroke();
}
/// Somebody running through a door, white on green.
fn runner(p: &Pen) {
    const GREEN: &str = "#0b9a5c";
    rect(p, GREEN, 0., 0., 128., 128.);
    rect(p, "#f4fff8", 12., 14., 104., 100.);
    rect(p, GREEN, 60., 14., 56., 84.);
    p.set_fill_style(css(GREEN));
    p.begin_path();
    p.arc(46., 33., 9., 0., PI * 2.);
    p.fill();
    stroke(p, GREEN, 13., &[[45., 46.], [54., 72.]]);
    stroke(p, GREEN, 8., &[[46., 48.], [28., 54.], [22., 68.]]);
    stroke(p, "#f4fff8", 7., &[[58., 54.], [74., 62.], [84., 52.]]);
    stroke(p, GREEN, 9., &[[52., 70.], [42., 86.], [20., 92.]]);
    stroke(p, "#f4fff8", 8., &[[60., 74.], [74., 84.], [72., 104.]]);
}
/// Green light boxes over the way, lit on both sides.
pub(super) fn exit_light(b: &Batch, d: f64, x: f64, y: f64, up: f64) {
    const SIZE: f64 = 0.34;
    let key = print(b, "Hall exit light", 128., 128., 1.25, runner);
    b.box_(Mat::BASE, d, x, y, SIZE + 0.03, SIZE + 0.03, 0.07, 0xdfe4e1);
    for (o, yaw) in [(-0.037, 0.), (0.037, PI)] {
        b.face(key, d + o, x, y, SIZE, SIZE, yaw, WHITE, 0.);
    }
    let foot = y + SIZE / 2. + 0.015;
    if up > foot {
        b.box_(Mat::STEEL, d, x, (foot + up) / 2., 0.025, up - foot, 0.025, 0x9a9fa1);
    }
}
fn curtain_edge(b: &Batch, red: bool) -> Mat {
    let (name, ink) = if red { ("Hall curtain edge red", "#c8322b") } else { ("Hall curtain edge", "#1d1d1b") };
    print(b, name, 1024., 32., 0.82, |p| {
        rect(p, if red { "#eceae4" } else { "#f0c419" }, 0., 0., 1024., 32.);
        p.set_fill_style(css(ink));
        for i in 0..17 {
            let x = f64::from(i) * 64. - 32.;
            p.begin_path();
            p.move_to(x, 32.);
            p.line_to(x + 32., 0.);
            p.line_to(x + 64., 0.);
            p.line_to(x + 32., 32.);
            p.fill();
        }
    })
}
fn curtain(b: &Batch, d: f64, left: f64, right: f64, top: f64, red: bool) {
    let edge = curtain_edge(b, red);
    let (mid, wide) = ((left + right) / 2., right - left);
    b.box_(Mat::STEEL, d, mid, top - CURTAIN / 2., wide, CURTAIN, 0.05, 0xa9adad);
    // Sheets of about three metres keep their stripes in proportion.
    let n = js::max(1., js::round(wide / 3.));
    for i in js::range(0., n) {
        let x = left + wide * (i + 0.5) / n;
        for (o, yaw) in [(-0.028, 0.), (0.028, PI)] {
            b.face(edge, d + o, x, top - CURTAIN + 0.045, wide / n, 0.09, yaw, WHITE, 0.);
        }
        if i > 0. {
            b.box_(Mat::STEEL, d, left + wide * i / n, top - CURTAIN / 2. + 0.05, 0.03, CURTAIN - 0.1, 0.062, 0x7f8587);
        }
    }
}
/// Clear pane with a striped edge over the foot of the platform stairs, from
/// the edge of the ceiling down to `low`. Photographs 2985, 4195, 20113, 20119,
/// 20224, 26160, 28609, 29549 and 29553. Its height is an estimate.
pub fn stair_curtain(b: &Batch, d: f64, x: f64, wide: f64, low: f64, top: f64) {
    let edge = curtain_edge(b, false);
    b.box_(Mat::GLASS, d, x, (low + top) / 2., wide, top - low, 0.012, 0xa9b4b2);
    let n = js::max(1., js::round(wide / 3.));
    for i in js::range(0., n) {
        for (o, yaw) in [(-0.01, 0.), (0.01, PI)] {
            b.face(edge, d + o, x + wide * ((i + 0.5) / n - 0.5), low + 0.045, wide / n, 0.09, yaw, WHITE, 0.);
        }
    }
}
/// Stations of the Seoul Metro parts of Lines 3 and 4 below the ground.
pub fn metro_stairs(route: &str, id: &str) -> bool {
    let stop = id.parse::<u32>().unwrap_or(0);
    route == "K3" && matches!(stop, 320..=349) || route == "K4" && matches!(stop, 413..=433)
}
/// Stone of the platform stairs of Lines 3 and 4 and their nosing: dark grey
/// granite in all photographs, paler at Isu (28609) and Express Bus Terminal
/// (28643).
pub fn stair_stone(route: &str, id: &str) -> Option<[u32; 2]> {
    if !matches!(route, "K3" | "K4") {
        return None;
    }
    // Mid grey granite with a paler edge (#24619, #26160, #32474, #20123).
    Some(if matches!((route, id), ("K3", "339") | ("K4", "433")) { [0xa19e98, 0xbab7b1] } else { [0x94918b, 0xaeaba5] })
}
/// A dark dome under a white foot.
fn camera(b: &Batch, d: f64, x: f64, top: f64) {
    b.pole(Mat::BASE, d, x, top - 0.05, 0.125, 0.1, 0xdfe0dc);
    b.place(&BALL, Mat::RUBBER, d, x, top - 0.1, 0.21, 0.21, 0.21, 0x0e1012);
}
/// Let into the stone, `y` above the rail.
fn floor_plate(b: &Batch, d: f64, x: f64, y: f64) {
    let plate = print(b, "Hall floor exit plate", 128., 128., 0.95, runner);
    b.face(plate, d, x, y + 0.014, 0.24, 0.24, 0., WHITE, -HALF);
}
/// Blue sheets wrapped round the columns of Dongdaemun on Line 4, towards
/// both ends of the platform, that lead to Line 1
/// (#20123). They keep clear of the name board, which faces `front`.
#[allow(clippy::too_many_arguments)]
pub fn transfer_sheets(b: &Batch, route: &str, id: &str, d: f64, x: f64, floor: f64, radius: f64, front: f64) {
    if !WEB_LOOK && (route, id) == ("K6", "612") {
        return bulgwang_sheets(b, d, x, floor, radius, front);
    }
    if (route, id) != ("K4", "421") {
        return;
    }
    let sheet = print(b, "Dongdaemun column to Line 1", 512., 700., 0.95, |p| {
        rect(p, "#22315f", 0., 0., 512., 700.);
        rect(p, "#2b4c92", 0., 540., 512., 160.);
        stroke(p, "#f4f5f7", 13., &[[136., 118.], [76., 54.]]);
        stroke(p, "#f4f5f7", 13., &[[76., 92.], [76., 52.], [116., 52.]]);
        p.set_fill_style(css("#e9ebf1"));
        p.begin_path();
        p.arc(256., 150., 96., 0., PI * 2.);
        p.fill();
        let text = |t: &str, y: f64, size: f64, wide: f64, weight: u16, color: &str| {
            p.set_font(Font::new(station_font(false, t), weight, size));
            p.set_fill_style(css(color));
            p.set_text_align(Align::Center);
            p.set_text_baseline(Baseline::Middle);
            p.fill_text(t, 256., y, wide);
        };
        text("1", 157., 158., 120., 700, "#22315f");
        text("호선", 290., 50., 200., 600, "#f4f5f7");
        text("갈아타는 곳", 366., 66., 330., 700, "#f4f5f7");
        text("Transfer to Line 1", 432., 36., 310., 500, "#f4f5f7");
        text("1号线   1號線", 488., 28., 250., 500, "#f4f5f7");
        text("소요산·인천·신창방면", 594., 42., 370., 700, "#f4f5f7");
        text("To Soyosan  Incheon  Sinchang", 650., 25., 350., 500, "#f4f5f7");
    });
    let r = radius + 0.012;
    let tall = r * WRAP_ANGLE * 700. / 512.;
    for yaw in [-front * 0.16, PI + front * 0.16] {
        b.wrap(Mat::STEEL, d, x, floor + 1.85, r - 0.003, tall + 0.03, yaw, 0x8d979b);
        b.wrap(sheet, d, x, floor + 1.85, r, tall, yaw, WHITE);
    }
}
/// The columns of Bulgwang on Line 6 carry the way to Line 3: a pale board with
/// an orange head and the stops of both ways on one face (24764), and a narrow
/// black blade towards the track (824). The names of the stops are left as ticks.
/// Which columns carry them is an estimate.
fn bulgwang_sheets(b: &Batch, d: f64, x: f64, floor: f64, radius: f64, front: f64) {
    const ORANGE: &str = "#e0662c";
    let board = print(b, "Bulgwang column to Line 3", 384., 640., 0.95, |p| {
        let text = |t: &str, x: f64, y: f64, size: f64, wide: f64, color: &str| {
            p.set_font(Font::new(station_font(false, t), 700, size));
            p.set_fill_style(css(color));
            p.set_text_align(Align::Center);
            p.set_text_baseline(Baseline::Middle);
            p.fill_text(t, x, y, wide);
        };
        rect(p, "#1d2a55", 0., 0., 384., 640.);
        rect(p, "#f2f3f0", 7., 7., 370., 626.);
        rect(p, ORANGE, 7., 7., 370., 82.);
        text("3호선 갈아타는 곳", 192., 38., 36., 350., "#ffffff");
        text("Transfer to Line 3", 192., 72., 20., 300., "#ffffff");
        rect(p, "#8d9298", 191., 96., 2., 525.);
        for (mid, way) in [(100., "오금 방면"), (286., "대화 방면")] {
            text(way, mid, 120., 30., 170., "#20242a");
            stroke(p, ORANGE, 8., &[[mid, 168.], [mid, 604.]]);
            for i in 0..14 {
                let y = 170. + 33. * f64::from(i);
                p.set_fill_style(css("#f2f3f0"));
                p.begin_path();
                p.arc(mid, y, 7., 0., PI * 2.);
                p.fill();
                rect(p, "#565b62", mid + 17., y - 3., 40., 6.);
            }
        }
    });
    let r = radius + 0.012;
    let tall = r * WRAP_ANGLE * 640. / 384.;
    let yaw = -front * 0.16;
    b.wrap(board, d, x, floor + 1.04, r, tall, yaw, WHITE);
    let blade = print(b, "Bulgwang blade to Line 3", 128., 512., 0.95, |p| {
        let text = |t: &str, y: f64, size: f64, color: &str| {
            p.set_font(Font::new(station_font(false, t), 700, size));
            p.set_fill_style(css(color));
            p.set_text_align(Align::Center);
            p.set_text_baseline(Baseline::Middle);
            p.fill_text(t, if t == "3" { 40. } else { 64. }, y, 116.);
        };
        rect(p, "#1b1d21", 0., 0., 128., 512.);
        stroke(p, "#ffffff", 8., &[[92., 40.], [36., 40.]]);
        stroke(p, "#ffffff", 8., &[[54., 22.], [36., 40.], [54., 58.]]);
        text("갈아타는 곳", 96., 22., "#ffffff");
        text("Transfer to", 126., 20., "#ffffff");
        p.set_fill_style(css("#c43c40"));
        p.begin_path();
        p.arc(40., 182., 24., 0., PI * 2.);
        p.fill();
        text("3", 184., 34., "#ffffff");
        rect(p, "#8d9298", 14., 254., 100., 3.);
        text("갈아타는 곳", 376., 22., "#ffffff");
        text("Transfer to", 406., 20., "#ffffff");
    });
    // The blade is on the side towards the track (824).
    let out = x + front * (radius + 0.015);
    b.box_(Mat::RUBBER, d, out, floor + 1.08, 0.03, 1.27, 0.31, 0x1b1d21);
    b.face(blade, d, out + front * 0.017, floor + 1.08, 0.3, 1.25, front * HALF, WHITE, 0.);
}

/// The same things along a platform below the ground: plates in the floor
/// 4199, 907 and 18526, exit lights 303 and 2073, a camera 18526. `x` runs
/// between the edge and the stairs. `ceiling` is missing where the platform
/// has one of its own form. `eye` is the shape of the cameras where it was seen.
pub fn platform_fittings(b: &Batch, [a, z]: [f64; 2], x: f64, floor: f64, ceiling: Option<f64>, eye: Option<Eye>, clear: &dyn Fn(f64) -> bool) {
    let mid = (a + z) / 2.;
    let near = |step: f64| js::range_to(-js::floor((z - a) / 2. / step), js::floor((z - a) / 2. / step)).map(move |k| mid + k * step);
    for d in near(20.).filter(|d| *d > a + 4. && *d < z - 4.) {
        floor_plate(b, d, x, floor);
    }
    let Some(top) = ceiling else { return };
    for d in near(28.).map(|d| d + 5.).filter(|d| *d > a + 4. && *d < z - 4. && clear(*d)) {
        exit_light(b, d, x, floor + 2.6, top);
    }
    for d in [mid - 24., mid + 24.].into_iter().filter(|d| *d > a + 4. && *d < z - 4. && clear(*d)) {
        match eye {
            Some(eye) => ceiling_cameras::hang(b, eye, [d, x], top, js::sign(d - mid)),
            None => camera(b, d, x, top),
        }
    }
}

/// Where the ceiling stands and what it leaves free.
pub struct Overhead<'a> {
    pub roof: &'a dyn Fn(f64, f64) -> f64,
    /// Whether the ceiling is flat there, with nothing in it but the lamps.
    pub flat: &'a dyn Fn(f64, f64) -> bool,
    /// Rows of lamps across the hall. They hang every three metres from the gates.
    pub rows: f64,
    /// Distance of the tactile path from the axis.
    pub lane: f64,
    pub posts: &'a [Post],
}
pub fn hall_fittings(b: &Batch, id: &str, hall: &Hall, over: &Overhead) {
    let &Hall { y, a, z, gate, left, right, .. } = hall;
    let &Overhead { roof, flat, rows, lane, posts } = over;
    let mid = (left + right) / 2.;
    let clear = |d: f64, x: f64, half: f64| posts.iter().all(|p| (p[0] - d).hypot(p[1] - x) > p[2] + half);
    // The board to the exits hangs before the second pair of columns.
    let mut lights = vec![z - 3.7];
    lights.extend((gate - 5.6 > a + 1.).then_some(gate - 5.6));
    lights.extend((z - gate > 17.6).then_some(gate + 11.6));
    for &d in &lights {
        let x = if clear(d, mid, 0.5) { mid } else { mid + 1.2 };
        exit_light(b, d, x, y + 2.46, roof(d, x));
    }
    let screen = gate + CURTAIN_AT;
    let red = curtain_of(&b.course.line.code, id).filter(|_| z - screen > 3. && [left, mid, right].iter().all(|&x| flat(screen, x)));
    if let Some(red) = red {
        curtain(b, screen, left, right, roof(screen, mid), red);
    }
    // Between the lamps, in turn.
    let first = -js::floor((gate - a - 2.5) / 3.);
    for k in js::range_to(first, js::floor((z - gate - 2.5) / 3.)) {
        let d = gate + 1.5 + k * 3.;
        for i in js::range(1., rows) {
            let x = left + (right - left) * i / rows;
            if !flat(d, x) || !clear(d, x, 0.4) || lights.iter().any(|l| js::abs(l - d) < 0.5 && js::abs(x - mid) < 0.6) {
                continue;
            }
            let top = roof(d, x);
            match (k + i * 2.).rem_euclid(6.) as i32 {
                0 => air_outlet(b, Vents::Square, d, x, top),
                3 => air_outlet(b, Vents::Round, d, x, top),
                // A loudspeaker behind its mesh.
                1 => {
                    b.pole(Mat::BASE, d, x, top - 0.008, 0.12, 0.016, 0xdadad4);
                    b.pole(Mat::BASE, d, x, top - 0.012, 0.095, 0.022, 0x8d9090);
                }
                // A smoke detector.
                4 => {
                    b.pole(Mat::BASE, d, x, top - 0.012, 0.06, 0.024, 0xefefea);
                    b.pole(Mat::BASE, d, x, top - 0.034, 0.038, 0.03, 0xe2e2dc);
                }
                _ => {}
            }
        }
    }
    for (d, x) in [(gate + 2.6, mid + 2.2), (z - 3., mid - 1.8)] {
        if !flat(d, x) || !clear(d, x, 0.4) {
            continue;
        }
        camera(b, d, x, roof(d, x));
    }
    // Beside the tactile path.
    for d in [gate + 5., gate + 12.] {
        if d < z - 4. && clear(d, lane + 0.42, 0.25) {
            floor_plate(b, d, lane + 0.42, y);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn curtains_belong_to_one_station() {
        assert_eq!(curtain_of("K2", "222"), Some(false));
        assert_eq!(curtain_of("K5", "527"), Some(true));
        assert_eq!(curtain_of("K5", "526"), None);
        // Branches share the row of their line.
        assert_eq!(curtain_of("K2S", "224"), Some(false));
    }
    #[test]
    fn prints_can_be_painted() {
        runner(&Pen::new(128., 128.));
    }
}
