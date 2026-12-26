//! src/scene/stations/maglev.ts
use super::arex_parts::{Shed, beam, ends, way_board};
use super::maglev_body::maglev_body;
use super::maglev_parking::maglev_parking;
use super::maglev_terminal::{maglev_terminal, paradise_arch};
use crate::course::{Course, Platform};
use crate::geom::color;
use crate::js;
use crate::material::{Mat, Material, WEB_LOOK};
use crate::scene::airport_stations::DAYLIGHT;
use crate::scene::geometry::*;
use crate::scene::open_station::{Apron, lay_deck};
use crate::scene::platform_access::UNDERPASS_DROP;
use crate::scene::turnout::platform_access;

// Incheon Airport Maglev, 102 to 106. White steel sheds with skylights,
// dark lamp standards on yellow feet and fully glazed sides. The
// plan sizes follow the mapped outlines. Heights are read from photos.
pub struct Form {
    pub from: f64,
    pub to: f64,
    /// Half width of the roof outline t metres from the station centre.
    pub half: fn(f64) -> f64,
    pub base: f64,
    pub rise: f64,
    pub dome: bool,
    /// Length of the skylight in every bay.
    pub light: f64,
    /// Depth of the rim.
    pub rim: f64,
}
pub(super) fn form(code: &str) -> Option<Form> {
    Some(match code {
        "102" => Form {
            from: -25.,
            to: 25.,
            half: |t| 15.4 * js::sqrt(js::max(0.02, 1. - js::pow(t / 29., 2.))),
            base: 4.8,
            rise: 0.,
            dome: false,
            light: 1.15,
            rim: 0.,
        },
        "103" => {
            let half = |t| {
                if t > 8. { 12.6 * js::pow(js::max(0.02, 1. - js::pow((t - 8.) / 21., 3.)), 1. / 3.) } else { 12.6 }
            };
            Form { from: -23., to: 22., half, base: 4.7, rise: 0.35, dome: false, light: 1.15, rim: 0.6 }
        }
        "104" => Form { from: -46., to: 27., half: |_| 12., base: 4.35, rise: 1.3, dome: true, light: 0., rim: 0.36 },
        "105" => Form {
            from: -29.,
            to: 36.,
            half: |t| 13. - js::max(0., js::abs(t - 3.5) - 32.) * 0.8,
            base: 4.8,
            rise: 0.15,
            dome: true,
            light: 0.,
            rim: 0.8,
        },
        "106" => {
            let half = |t| {
                if !WEB_LOOK && t > 0. {
                    return 12.4;
                }
                12.4 * js::pow(js::max(0.02, 1. - js::pow(js::abs(t) / 31., 4.)), 0.25)
            };
            Form { from: -26., to: 26., half, base: 4.7, rise: 0.35, dome: false, light: 1.15, rim: 0.8 }
        }
        _ => return None,
    })
}
pub fn maglev_stop(c: &Course, st: &Platform) -> bool {
    c.line.code == "Kp" && matches!(&*st.stop.code, "101" | "102" | "103" | "104" | "105" | "106")
}
const PALE: u32 = 0xd9dbd8;
const FRAME: u32 = 0xe4e6e4;
/// Underside of the roof above the platform hall.
fn roof_height(s: &Shed, form: &Form, x: f64) -> f64 {
    s.f + form.base + form.rise * (1. - js::pow(js::min(1., js::abs((x - s.gap / 2.) / 12.)), 2.))
}
/// Pale polished stone with a warm tone (photos 6522 and 6526), whiter inside the terminal.
pub fn maglev_floor(st: &Platform) -> u32 {
    if st.stop.code == "101" { 0xf2f4f4 } else { 0xc3bbb1 }
}
/// An upright rod, with fewer sides than a full column.
fn stub(b: &Batch, d: f64, x: f64, y: f64, r: f64, h: f64, color: u32) {
    stub_in(b, Mat::PAINT, d, x, y, r, h, color);
}
#[allow(clippy::too_many_arguments)]
fn stub_in(b: &Batch, key: Mat, d: f64, x: f64, y: f64, r: f64, h: f64, color: u32) {
    b.rod(key, b.coord(d, x, y - h / 2.), b.coord(d, x, y + h / 2.), r, color, 0.);
}
/// The two arms reach across the platform: photos 6550, 6523 and 1006.
fn lantern(s: &Shed, d: f64, x: f64) {
    let &Shed { b, f, .. } = s;
    let dark = 0x565a5e;
    let yellow = 0xe0ac2a;
    stub(b, d, x, f + 1.72, 0.085, 3.44, dark);
    stub(b, d, x, f + 0.11, 0.2, 0.22, yellow);
    stub(b, d, x, f + 0.25, 0.13, 0.08, yellow);
    for k in [-1., 1.] {
        b.rod(Mat::PAINT, b.coord(d, x, f + 3.2), b.coord(d, x + k * 0.46, f + 3.38), 0.045, dark, 0.);
        stub(b, d, x + k * 0.46, f + 3.27, 0.21, 0.11, dark);
        b.pole(Mat::LAMP, d, x + k * 0.46, f + 3.205, 0.15, 0.035, 0xfff6e6);
    }
}

/// Reddish timber on two pale stone feet, without a back: photos 6526, 6523 and 6505.
fn bench(&Shed { b, f, .. }: &Shed, d: f64, x: f64) {
    for o in [-0.62, 0.62] {
        b.box_(Mat::BASE, d + o, x, f + 0.19, 0.38, 0.38, 0.24, 0xb4b3ae);
    }
    for q in [-0.156, 0., 0.156] {
        b.box_(Mat::PAINT, d, x + q, f + 0.41, 0.148, 0.06, 1.9, 0x9c4f2c);
    }
    b.face(Mat::SHADOW, d, x, f + 0.028, 1.1, 2.6, 0., 0xffffff, -HALF);
}
/// Two screens in one blue case on blue tubes: photos 6550, 6517 and 6545.
fn display(&Shed { b, f, labels, .. }: &Shed, d: f64, x: f64, roof: f64) {
    let y = f + 2.75;
    let blue = 0x2c5fa8;
    b.box_(Mat::PAINT, d, x, y, 2.36, 0.6, 0.16, blue);
    for o in [-1., 1.] {
        b.face(labels.led, d + o * 0.086, x, y, 2.16, 0.45, if o > 0. { PI } else { 0. }, WHITE, 0.);
        b.box_(Mat::PAINT, d + o * 0.088, x, y, 0.07, 0.46, 0.01, blue);
        b.box_(Mat::PAINT, d, x + o * 0.42, (roof + y) / 2., 0.05, roof - y, 0.05, 0x3a78c4);
    }
}
/// Stainless hand rail in front of the panes where no train stands: photos 616 and 6539.
fn edge_rail(&Shed { b, f, .. }: &Shed, from: f64, to: f64, x: f64) {
    if to - from < 1. {
        return;
    }
    for (y, r) in [(1.04, 0.028), (0.8, 0.018), (0.3, 0.018)] {
        b.pipe(Mat::STEEL, from, to, x, f + y, r, 0xc6cbcd);
    }
    let n = js::max(1., js::round((to - from) / 1.6));
    for i in js::range_to(0., n) {
        b.box_(Mat::STEEL, from + (to - from) * i / n, x, f + 0.52, 0.04, 1.04, 0.05, 0xb9bfc1);
    }
}

pub fn maglev_station(s: &Shed, mut stairs: impl FnMut(f64)) {
    let Some(form) = &form(&s.st.stop.code) else {
        return maglev_terminal(s);
    };
    if s.st.stop.code == "102" {
        maglev_parking(s);
    }
    if s.st.stop.code == "104" {
        paradise_arch(s);
    }
    let &Shed { b, st, aprons, labels, a, z, f, .. } = s;
    let dir = b.course.dir;
    let from = st.d + (if dir > 0. { form.from } else { -form.to });
    let to = st.d + (if dir > 0. { form.to } else { -form.from });
    let lo = js::min_of(aprons.iter().map(|p| p.left));
    let hi = js::max_of(aprons.iter().map(|p| p.right));
    if !b.kit.has(DAYLIGHT) {
        b.kit.set("arex-skylight", Material { color: color(0xc5e7ff), ..Material::basic() });
    }
    ends(s);
    lay_deck(b, st, aprons, from, to, lo + 0.06, hi - 0.06, 0x8b8c88);
    // Frames across the hall, with purlins between them. Most roofs are flat
    // and have a skylight in every bay: photos 6550, 6516 and 6505. Paradise
    // City and Water Park have one glass dome instead, built with the roof.
    let bays = js::round((to - from) / if form.dome { 3.65 } else { 3.1 });
    let pitch = (to - from) / bays;
    let n = 8.;
    let at = |i: f64| lo + (hi - lo) * i / n;
    for i in js::range_to(0., bays) {
        let d = from + i * pitch;
        for j in js::range(0., n) {
            beam(
                b,
                Mat::PAINT,
                d,
                at(j),
                roof_height(s, form, at(j)) - 0.3,
                at(j + 1.),
                roof_height(s, form, at(j + 1.)) - 0.3,
                0.3,
                0.15,
                PALE,
            );
        }
        if i == bays || form.dome {
            continue;
        }
        let mid = d + pitch / 2.;
        for j in js::range(0., n) {
            let x = at(j);
            let y = roof_height(s, form, x) - 0.1;
            let q = at(j + 1.);
            let h = roof_height(s, form, q) - 0.1;
            beam(b, DAYLIGHT, mid, x, y, q, h, 0.03, form.light, 0xf2f4ee);
        }
    }
    for j in js::range(1., n) {
        let x = at(j);
        let y = roof_height(s, form, x);
        b.sweep(
            Mat::PAINT,
            from,
            to,
            &[P(x - 0.05, y - 0.1), P(x - 0.05, y - 0.27), P(x + 0.05, y - 0.27), P(x + 0.05, y - 0.1)],
            *color(PALE).multiply_scalar(1.5),
            1.,
            3.2,
        );
    }
    for &Apron { left, right, fence } in aprons {
        let k = js::or(fence, 1.);
        let wall = if k < 0. { left } else { right };
        let m = (left + right) / 2.;
        let track = if k < 0. { right } else { left };
        // Round columns stand just inside the glazing.
        let posts = js::round((to - from) / 6.2);
        let gapd = (to - from) / posts;
        for i in js::range_to(0., posts) {
            let d = js::min(to - 0.4, js::max(from + 0.4, from + i * gapd));
            let x = wall - k * 0.5;
            b.pole(Mat::PAINT, d, x, (f + roof_height(s, form, x) - 0.3) / 2., 0.24, roof_height(s, form, x) - 0.3 - f, 0xeceeec);
            stub(b, d, x, f + 0.05, 0.27, 0.1, 0x7e8284);
        }
        // Long Term Parking has dark bands across the floor, the others rows of
        // dark tiles, staggered as in the photographs.
        if st.stop.code == "102" {
            for d in js::upto(from + 2., to - 1., 2.4) {
                let near = js::abs(d - st.d) < 7.6;
                let bands = if near {
                    vec![[track + k * 0.75, m - k * 1.25], [m + k * 1.25, wall - k * 0.3]]
                } else {
                    vec![[track + k * 0.75, wall - k * 0.3]]
                };
                for [u, v] in bands {
                    b.box_(Mat::BASE, d, (u + v) / 2., f - 0.001, js::abs(v - u), 0.012, 0.95, 0x4b4d50);
                }
            }
        } else if !WEB_LOOK && matches!(&*st.stop.code, "105" | "106") {
            super::ka_maglev::strips(b, st, a, z, [track, wall, m], k, f);
        } else {
            for (i, d) in js::upto(a + 1.1, z - 0.6, 1.5).enumerate() {
                let stagger = if i % 2 == 0 { 0. } else { 0.95 };
                for j in (0..2).map(f64::from) {
                    let x = track + k * (1.55 + j * 1.9 + stagger);
                    if js::abs(x - m) < 1.3 && js::abs(d - st.d) < 8.7 {
                        continue;
                    }
                    // No dark tile lies under the guiding path.
                    if js::abs(x - wall + k * 1.45) < 0.48 {
                        continue;
                    }
                    b.box_(Mat::BASE, d, x, f + 0.004, 0.62, 0.012, 0.24, 0x45474a);
                }
            }
        }
        // None stands before the gate posts: photos 6440, 466 and 44106.
        for t in [-16.2, 8.4, 10.8, 16.2] {
            lantern(s, st.d + t, m);
        }
        let hang = roof_height(s, form, m) - 0.3;
        for t in [-13., 13.] {
            let d = st.d + t;
            if t > 0. {
                way_board(s, d, m - k * 0.25, f + 2.75, 2.2, 0.46, hang, k, k == st.side);
            } else {
                display(s, d, m - k * 0.25, hang);
            }
            for o in [-1.3, 1.3] {
                bench(s, d + o, wall - k * 1.02);
            }
        }
        // The name plate hangs on the glazing and faces the train.
        for t in [-11.4, 0., 11.4] {
            let d = st.d + t;
            let x = wall - k * 0.82;
            b.box_(Mat::STEEL, d, x + k * 0.02, f + 1.86, 0.03, 0.05, 2.4, 0x9aa1a4);
            b.face(labels.name_for(k == st.side), d, x - k * 0.05, f + 1.86, 2.72, 0.5, -k * HALF, WHITE, 0.);
            for e in [-1., 1.] {
                b.box_(Mat::STEEL, d + e * 1.1, x + k * 0.2, f + 1.86, 0.4, 0.05, 0.05, 0x9aa1a4);
            }
        }
        // The train stops short of both ends of the deck.
        let train = &b.course.line.train;
        let reach = f64::from(train.count) * train.length / 2. + 0.6;
        edge_rail(s, a + 0.3, st.d - reach, track + k * 0.36);
        edge_rail(s, st.d + reach, z - 0.3, track + k * 0.36);
        // Hand rail in front of the glass.
        for y in [0.62, 1.02] {
            b.sweep(
                Mat::STEEL,
                from,
                to,
                &[P(wall - k * 0.24, f + y), P(wall - k * 0.24, f + y + 0.05), P(wall - k * 0.29, f + y + 0.05), P(wall - k * 0.29, f + y)],
                0xb7bdbf,
                1.,
                3.2,
            );
        }
        stairs(m);
        balustrades(s, m);
        maglev_side(s, form, wall, k, from, to);
    }
    maglev_body(s, form);
}

// Both flights keep the ends of the common 14 m opening, but run straight.
const TREADS: f64 = 38.;
const PITCH: f64 = 0.35;
/// Two escalators side by side fill the opening of 102 to 106: photos 6440,
/// 6438, 466, 6512 and 44106.
pub fn maglev_steps(b: &Batch, d: f64, x: f64, f: f64) {
    b.box_(Mat::RUBBER, d, x, f - UNDERPASS_DROP - 0.242, 2.16, 0.039, 14.02, 0x202423);
    b.box_(Mat::RUBBER, d + 6.65, x, f - UNDERPASS_DROP - 0.066, 2.14, 0.132, 0.7, 0x313339);
    for k in [-1., 1.] {
        b.box_(Mat::CEMENT, d, x + k * 1.08, f - 3., 0.052, 6., 14., 0xd2d0c8);
        for i in js::range(0., TREADS) {
            let at = d - 7. + (i + 0.5) * PITCH;
            let top = f - (i + 1.) * UNDERPASS_DROP / TREADS;
            b.box_(Mat::STEEL, at, x + k * 0.54, top - 0.115, 0.98, 0.23, PITCH + 0.002, 0x3a3d40);
            // Orange lines mark the nosing and both sides of every step.
            b.box_(Mat::PAINT, at - PITCH / 2. + 0.02, x + k * 0.54, top + 0.003, 0.74, 0.006, 0.03, 0xd0762a);
            for o in [-0.36, 0.36] {
                b.box_(Mat::PAINT, at, x + k * 0.54 + o, top + 0.003, 0.03, 0.006, PITCH, 0xd0762a);
            }
        }
    }
}

/// Glass sides, dark hand belts and gate posts of the pair of escalators.
fn balustrades(s: &Shed, m: f64) {
    let &Shed { b, f, st, .. } = s;
    let d = platform_access(&b.course, st);
    let slope = UNDERPASS_DROP / TREADS / PITCH;
    let lean = js::atan(slope);
    let (from, to) = (-6.6, 6.7);
    let run = to - from;
    let l = run / js::cos(lean);
    let mid = d + (from + to) / 2.;
    // Height above the platform of a line parallel to the steps.
    let above = |h: f64| f + h - slope * ((from + to) / 2. + 7.);
    for u in [-0.98, -0.11, 0.11, 0.98] {
        let x = m + u;
        let belt = |a: f64, z: f64, y: f64, h: f64| {
            b.rod(Mat::PAINT, b.coord(d + a, x, f + y), b.coord(d + z, x, f + h), 0.035, 0x1b1e20, 0.075);
        };
        belt(-7.5, -7.62, 0.52, 0.72);
        belt(-7.62, -7.5, 0.72, 0.93);
        belt(-7.5, from, 0.93, 0.95);
        belt(from, to, 0.95, 0.95 - run * slope);
        // The balustrade follows the belt and stays clear of the treads.
        b.box_(Mat::GLASS, d - 7.05, x, f + 0.6, 0.02, 0.6, 0.9, 0x8fc4b8);
        b.box_r(Mat::GLASS, mid, x, above(0.8), 0.02, 0.6 * js::cos(lean), l, 0x8fc4b8, 0., lean, 0.);
    }
    for (u, w) in [(-0.98, 0.16), (0., 0.34), (0.98, 0.16)] {
        b.box_r(Mat::STEEL, mid, m + u, above(0.33), w, 0.36 * js::cos(lean), l, 0x55595c, 0., lean, 0.);
        b.box_(Mat::STEEL, d - 7.05, m + u, f + 0.16, w, 0.32, 0.9, 0x55595c);
    }
    // Dark landing plate with a red and a blue disc, and a post in one lane.
    b.box_(Mat::STEEL, d - 7.62, m, f + 0.006, 2.1, 0.012, 1.24, 0x4a4d50);
    for (k, colour) in [(-1., 0xc23a3a), (1., 0x2f5fb0)] {
        let x = m + k * 0.54;
        let y = f + 0.0135;
        b.pole(Mat::PAINT, d - 8., x, y, 0.2, 0.003, colour);
        b.pole(Mat::PAINT, d - 8., x, y + 0.002, 0.165, 0.003, 0xe9eae8);
        if k < 0. {
            b.box_(Mat::PAINT, d - 8., x, y + 0.005, 0.24, 0.003, 0.06, colour);
        } else {
            b.box_(Mat::PAINT, d - 8.03, x, y + 0.005, 0.055, 0.003, 0.16, colour);
            for i in [0., 1., 2.] {
                b.box_(Mat::PAINT, d - 7.94 + i * 0.03, x, y + 0.005, 0.18 - i * 0.06, 0.003, 0.031, colour);
            }
        }
    }
    // It stands towards the middle, so that people pass between it and the glass.
    stub_in(b, Mat::CHROME, d - 7.78, m + 0.26, f + 0.47, 0.045, 0.94, 0xc6c9c9);
    // White posts carry a dark signal head and a column of yellow stickers.
    for u in [-1.2, -0.1, 0.1, 1.2] {
        b.box_(Mat::PAINT, d - 8.3, m + u, f + 0.56, 0.13, 1.12, 0.16, 0xe4e6e5);
        b.box_(Mat::PAINT, d - 8.3, m + u, f + 0.04, 0.136, 0.08, 0.166, 0x26292c);
        b.box_(Mat::PAINT, d - 8.385, m + u, f + 0.98, 0.11, 0.2, 0.012, 0x1f2327);
        for i in [0., 1., 2., 3.] {
            b.box_(Mat::PAINT, d - 8.385, m + u, f + 0.34 + i * 0.125, 0.06, 0.06, 0.012, 0xe0ac2a);
        }
        b.box_(Mat::PAINT, d - 8.385, m + u, f + 0.2, 0.1, 0.07, 0.012, 0x3a78c4);
    }
}

/// Full height glazing of one side with slats below the eaves.
fn maglev_side(s: &Shed, form: &Form, wall: f64, k: f64, from: f64, to: f64) {
    let &Shed { b, f, st, .. } = s;
    let sill = f + 0.3;
    let head = f + 3.35;
    let top = roof_height(s, form, wall) - 0.05;
    b.sweep(Mat::GLASS, from, to, &[P(wall, sill), P(wall, head)], 0xa9cbd4, 1., 3.2);
    b.sweep(
        Mat::BASE,
        from,
        to,
        &[P(wall + k * 0.06, -0.45), P(wall + k * 0.06, sill), P(wall - k * 0.1, sill), P(wall - k * 0.1, f - 0.05)],
        0xe3e5e3,
        1.,
        3.2,
    );
    for y in [sill, f + 1.3, f + 2.4, head] {
        b.sweep(
            Mat::PAINT,
            from,
            to,
            &[P(wall + k * 0.05, y - 0.04), P(wall + k * 0.05, y + 0.04), P(wall - k * 0.07, y + 0.04), P(wall - k * 0.07, y - 0.04)],
            FRAME,
            1.,
            3.2,
        );
    }
    let slats = js::max(3., js::round((top - head) / 0.2));
    for i in js::range(1., slats) {
        let y = head + (top - head) * i / slats;
        b.sweep(Mat::PAINT, from, to, &[P(wall + k * 0.07, y - 0.05), P(wall - k * 0.05, y + 0.05)], 0xd4d7d6, 1., 3.2);
    }
    let n = js::round((to - from) / 1.55);
    let step = (to - from) / n;
    for i in js::range_to(0., n) {
        b.box_(Mat::PAINT, from + i * step, wall - k * 0.01, (sill + top) / 2., 0.13, top - sill, 0.075, FRAME);
    }
    // Paradise City has one red bay just before the way down: photo 6440.
    if st.stop.code == "104" {
        let bay = js::round((platform_access(&b.course, st) - 9.5 - from) / step - 0.5) + 0.5;
        for l in [0.03, 0.05, 0.07, 0.09, 0.11] {
            b.box_(Mat::GLASS, from + bay * step, wall - k * l, (sill + head) / 2., 0.02, head - sill, step - 0.1, 0xd8201c);
        }
    }
}
