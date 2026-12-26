//! src/scene/stations/nine-machines.ts
//!
//! Machines against the platform walls of Line 9. No maker's mark is copied.
//! The order comes from the photograph; the place along the platform is
//! estimated. s points from the wall to the walking area. A row is written from
//! left to right as one stands before it.
use crate::geom::Color;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::{Batch, HALF, WHITE, tint};
use crate::scene::nine_signs::SignKey;
use crate::scene::stations::goldline::purifier;
use crate::scene::stations::wall_calls::{mirror, notice, telephone, zone_post};

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Snack,
    Drinks,
    Coffee,
    Water,
    Air,
    Bin,
}
use Kind::*;
fn row(code: &str) -> &'static [Kind] {
    match code {
        "902" if !WEB_LOOK => &[Drinks, Coffee, Drinks],
        // 39337.
        "906" if !WEB_LOOK => &[Bin, Snack, Water],
        // 39329.
        "907" if !WEB_LOOK => &[Water, Snack, Air],
        "909" => &[Bin, Snack, Drinks, Water],
        // 39310.
        "910" if !WEB_LOOK => &[Bin, Water, Drinks, Coffee, Snack],
        "911" => &[Water, Snack, Bin],
        // 39291.
        "912" if !WEB_LOOK => &[Water, Snack, Snack, Bin],
        "913" if !WEB_LOOK => &[Snack, Coffee, Drinks, Water],
        "915" if !WEB_LOOK => &[Air, Drinks],
        "914" => &[Drinks, Snack],
        "916" => &[Drinks, Water, Bin],
        "917" => &[Bin, Snack, Coffee, Water],
        "918" => &[Snack, Water, Air],
        "919" => &[Bin, Drinks, Water],
        "920" => &[Drinks, Air],
        "921" if !WEB_LOOK => &[Air, Drinks, Water, Bin],
        "922" if !WEB_LOOK => &[Air],
        // Photo 39221.
        "924" if !WEB_LOOK => &[Water, Drinks],
        // 38364.
        "925" if !WEB_LOOK => &[Snack, Coffee, Water, Bin],
        _ => &[],
    }
}
/// Metres from the middle to the row at a side wall, against the first course.
/// At Sapyeong it is further out, clear of the foot of the stairs.
pub fn row_at(code: &str) -> f64 {
    if code == "924" { 51. } else { 28.2 }
}
fn width(kind: Kind) -> f64 {
    match kind {
        Snack => 1.16,
        Drinks => 1.1,
        Coffee => 0.72,
        Water => 0.78,
        Air => 0.66,
        Bin => 0.52,
    }
}
const BOTTLES: [u32; 6] = [0x5fae9c, 0xd98a3c, 0xe9e2cf, 0x6f9fc4, 0xb8453c, 0x8fb75a];
pub fn machines(b: &Batch, code: &str, d: f64, wall: f64, s: f64, f: f64) {
    let row = row(code);
    if row.is_empty() {
        return;
    }
    // On the islands people walk behind them.
    let free = !WEB_LOOK && matches!(code, "902" | "907" | "925");
    // Facing the wall, the right hand points along the track or against it.
    let right = s * b.layout_sign(d);
    let mut u = -row.iter().fold(0., |t, &k| t + width(k) + 0.06) / 2.;
    for (n, &kind) in row.iter().enumerate() {
        let n = n as f64;
        let w = width(kind);
        let q = d + right * (u + w / 2.);
        let deep = 0.78;
        let x = wall + s * (deep / 2. + 0.04);
        let front = wall + s * (deep + 0.04);
        u += w + 0.06;
        // Panel on the front, l across and h high.
        let on =
            |key: Mat, o: f64, y: f64, l: f64, h: f64, color: u32, out: f64| b.box_(key, q + o, front + s * out, f + y, 0.012, h, l, color);
        if kind == Air {
            purifier(b, q, wall + s * 0.02, s, f);
            if free {
                // Its rear, an estimate like that of the others.
                let on = |y: f64, l: f64, h: f64, color: u32| b.box_(Mat::PAINT, q, wall + s * 0.066, f + y, 0.01, h, l, color);
                on(0.86, 0.5, 1.46, 0xc9ccca);
                on(0.42, 0.4, 0.44, 0x3a3e41);
                for k in js::range(0., 9.) {
                    b.box_(Mat::BASE, q, wall + s * 0.058, f + 0.23 + k * 0.047, 0.01, 0.014, 0.4, 0x8b9092);
                }
                b.box_(Mat::RUBBER, q - 0.2, wall + s * 0.05, f + 0.06, 0.03, 0.12, 0.03, 0x111213);
            }
            continue;
        }
        if kind == Bin {
            let c = wall + s * 0.3;
            b.box_(Mat::GLASS, q, c, f + 0.4, 0.42, 0.66, 0.44, 0xb9c4c8);
            for y in [0.05, 0.76] {
                b.box_(Mat::STEEL, q, c, f + y, 0.46, 0.05, 0.48, 0x8f9497);
            }
            for i in [-1., 1.] {
                for j in [-1., 1.] {
                    b.box_(Mat::STEEL, q + i * 0.22, c + j * 0.21, f + 0.4, 0.025, 0.76, 0.025, 0x8f9497);
                }
            }
            continue;
        }
        if kind == Water {
            b.box_(Mat::PAINT, q, x - s * 0.06, f + 0.88, deep - 0.12, 1.76, w, 0xa3a7a9);
            on(Mat::LIGHT, 0., 1.42, w - 0.1, 0.52, 0x2f7fbd, -0.114);
            on(Mat::LIGHT, 0., 1.36, w - 0.1, 0.14, 0x8fc3e4, -0.11);
            on(Mat::LIGHT, 0., 0.62, 0.26, 0.74, 0x9fd0ea, -0.114);
            on(Mat::LIGHT, 0., 1.03, 0.12, 0.12, 0x3f8fc8, -0.114);
            if free {
                back(b, q, wall + s * 0.04, w, s, f);
            }
            continue;
        }
        let dark = kind != Drinks;
        b.box_(Mat::PAINT, q, x, f + 0.95, deep, 1.86, w, if dark { 0x26282b } else { 0xb4b7b9 });
        b.box_(Mat::RUBBER, q, x, f + 0.03, deep - 0.06, 0.06, w - 0.06, 0x17181a);
        if !WEB_LOOK {
            sides(b, [q, x], [deep, w], s, f, dark);
            if free {
                back(b, q, wall + s * 0.04, w, s, f);
            }
        }
        if kind == Coffee {
            on(Mat::LIGHT, 0., 1.5, w - 0.12, 0.6, 0x5b5148, 0.006);
            on(Mat::LIGHT, 0., 1.1, w - 0.16, 0.1, 0xe6e4dd, 0.006);
            on(Mat::RUBBER, 0., 0.8, w - 0.2, 0.3, 0x101113, 0.006);
            continue;
        }
        // A lit window with four or five shelves of bottles, and the keypad beside it.
        let glass = if dark { w - 0.3 } else { w - 0.12 };
        let o = if dark { -0.09 * right } else { 0. };
        let low = if dark { 0.42 } else { 1.02 };
        let high = 1.76;
        let shelves = if dark { 5. } else { 3. };
        let step = (high - low) / shelves;
        on(Mat::STRIP, o, (low + high) / 2., glass, high - low, 0xdde7e4, 0.006);
        for i in js::range(0., shelves) {
            let y = low + step * i;
            on(Mat::STEEL, o, y + 0.02, glass, 0.025, 0x9aa0a2, 0.012);
            let m = js::floor(glass / 0.13);
            for k in js::range(0., m) {
                on(
                    Mat::LIGHT,
                    o + (k - (m - 1.) / 2.) * 0.13,
                    y + 0.04 + step * 0.33,
                    0.07,
                    step * 0.62,
                    BOTTLES[((i * 2. + js::floor(k / 2.) + n) % 6.) as usize],
                    0.012,
                );
            }
        }
        if dark {
            on(Mat::RUBBER, (w / 2. - 0.09) * right, 1.2, 0.13, 0.9, 0x111214, 0.006);
            on(Mat::LIGHT, (w / 2. - 0.09) * right, 1.32, 0.08, 0.12, 0x7fb4d8, 0.012);
            on(Mat::RUBBER, o, 0.24, glass, 0.16, 0x111214, 0.006);
        } else {
            b.box_(Mat::PAINT, q, front + s * 0.004, f + 1.84, 0.02, 0.09, w, 0xb73a34);
            on(Mat::LIGHT, -0.2 * right, 0.78, 0.4, 0.26, 0x2b6ea8, 0.006);
            on(Mat::RUBBER, 0.24 * right, 0.8, 0.26, 0.16, 0x1b1d1f, 0.006);
            on(Mat::RUBBER, 0., 0.34, 0.7, 0.18, 0x1b1d1f, 0.006);
        }
    }
}
/// The sides of a machine: a rubber seam behind the door, and on the pale ones a
/// red wave along the rear edge as at 36892, without the letters there.
fn sides(b: &Batch, [q, x]: [f64; 2], [deep, w]: [f64; 2], s: f64, f: f64, dark: bool) {
    for o in [-1., 1.] {
        let on = |t: f64, y: f64, wide: f64, h: f64, color: u32| b.box_(Mat::PAINT, q + o * (w / 2. + 0.003), x + s * t, f + y, wide, h, 0.006, color);
        on(deep / 2. - 0.09, 0.95, 0.012, 1.8, 0x1b1d1f);
        if dark {
            continue;
        }
        let rows = 14;
        for i in 0..rows {
            let t = f64::from(i) / f64::from(rows);
            let wide = 0.1 + 0.075 * js::sin(t * 5.2 + 0.4);
            on(-deep / 2. + wide / 2., 0.09 + (t + 0.5 / f64::from(rows)) * 1.76, wide, 1.76 / f64::from(rows) + 0.002, 0xb3262b);
        }
        on(deep / 2. - 0.045, 1.835, 0.09, 0.09, 0xb73a34);
    }
}
/// The rear of one that stands free: seams, the grille of the cooler, a plate
/// and the cable. No photograph shows it, so this is an estimate.
fn back(b: &Batch, q: f64, x: f64, w: f64, s: f64, f: f64) {
    let on = |o: f64, y: f64, l: f64, h: f64, color: u32| b.box_(Mat::PAINT, q + o, x - s * 0.004, f + y, 0.008, h, l, color);
    on(0., 0.95, w - 0.02, 1.84, 0x8b9092);
    on(0., 0.36, w - 0.16, 0.52, 0x17191b);
    for k in js::range(0., 12.) {
        b.box_(Mat::STEEL, q, x - s * 0.012, f + 0.13 + k * 0.042, 0.01, 0.012, w - 0.18, 0x4b5053);
    }
    on(0., 0.7, w - 0.04, 0.012, 0x5e6365);
    on(0., 1.5, w - 0.04, 0.012, 0x5e6365);
    b.box_(Mat::PAINT, q + w * 0.28, x - s * 0.01, f + 1.12, 0.006, 0.12, 0.2, 0xe4e5e1);
    b.box_(Mat::RUBBER, q - w * 0.36, x - s * 0.02, f + 0.05, 0.025, 0.1, 0.03, 0x111213);
}
/// Bench of the safety zones: timber boards in a frame of grey tube, with two
/// low rests that part the seat (36497, 39212).
fn zone_bench(b: &Batch, d: f64, wall: f64, s: f64, f: f64) {
    let at = |u: f64| wall + s * u;
    let (long, tube) = (1.86, 0x8b9196);
    for i in 0..5 {
        b.box_(Mat::PAINT, d, at(0.17 + 0.095 * f64::from(i)), f + 0.43, 0.085, 0.03, long, 0x9c6238);
    }
    for u in [0.13, 0.59] {
        b.box_(Mat::PAINT, d, at(u), f + 0.4, 0.04, 0.05, long, tube);
        for e in [-1., 1.] {
            b.box_(Mat::PAINT, d + e * long / 2., at(u), f + 0.3, 0.05, 0.6, 0.05, tube);
        }
    }
    for e in [-1., 1.] {
        for y in [0.03, 0.61] {
            b.box_(Mat::PAINT, d + e * long / 2., at(0.36), f + y, 0.51, 0.05, 0.055, tube);
        }
        b.box_(Mat::STEEL, d + e * 0.32, at(0.36), f + 0.53, 0.36, 0.025, 0.035, 0xb4b8ba);
        for u in [0.19, 0.53] {
            b.box_(Mat::STEEL, d + e * 0.32, at(u), f + 0.485, 0.025, 0.09, 0.035, 0xb4b8ba);
        }
    }
}
/// The dark monitor on a bracket above the telephone.
fn zone_monitor(b: &Batch, d: f64, wall: f64, s: f64, f: f64) {
    b.box_(Mat::PAINT, d, wall + s * 0.17, f + 2.6, 0.34, 0.06, 0.08, 0x2a2c2f);
    b.box_(Mat::PAINT, d, wall + s * 0.36, f + 2.6, 0.06, 0.56, 0.96, 0x17181b);
    b.box_(Mat::GLASS, d, wall + s * 0.392, f + 2.6, 0.006, 0.5, 0.9, 0x232b36);
}
/// Safety zone: mirrors in the wall, a red emergency telephone sign and a post
/// with a red lamp. Everything is placed to the left and right of `d` as one
/// faces the wall: photo 36509 for Eonju, 36497 for Seonjeongneung and 39212
/// for Samseong Jungang. Sports Complex follows Eonju by assumption.
pub fn safety_zone(b: &Batch, code: f64, d: f64, wall: f64, s: f64, f: f64) {
    let post = code != 927.;
    if !WEB_LOOK {
        let right = s * b.layout_sign(d);
        let at = |o: f64| d + right * o;
        let (mirrors, sheet, call, seat, lamp): (&[(f64, f64)], f64, f64, f64, Option<(f64, f64)>) = match code as u32 {
            927 => (&[(-1.35, 1.), (1.35, 1.7)], -2.3, -0.15, 0.55, None),
            928 => (&[(-1.7, 0.7), (1.1, 1.4)], -0.1, -0.75, -0.4, Some((2.3, -1.))),
            _ => (&[(-0.35, 1.4)], 0.9, 1.7, 1.95, Some((-1.55, 1.))),
        };
        for &(o, wide) in mirrors {
            mirror(b, at(o), wall, s, f, wide);
        }
        notice(b, at(sheet), wall, s, f);
        telephone(b, at(call), wall, s, f);
        zone_monitor(b, at(call), wall, s, f);
        zone_bench(b, at(seat), wall, s, f);
        if let Some((o, towards)) = lamp {
            zone_post(b, at(o), wall, s, f, right * towards);
        }
        return;
    }
    let windows: &[f64] = if post { &[-0.2] } else { &[-1.6, 1.3] };
    for o in windows {
        b.box_(Mat::STEEL, d + o, wall + s * 0.02, f + 1.62, 0.05, 1.26, 1.72, 0x8d9294);
        b.box_(Mat::GLASS, d + o, wall + s * 0.05, f + 1.62, 0.012, 1.18, 1.64, 0x39444a);
        b.box_(Mat::LIGHT, d + o + 0.3, wall + s * 0.044, f + 1.9, 0.008, 0.05, 0.8, tint(0xdfe9ec, 1.2));
    }
    let q = d + (if post { 1.5 } else { -0.15 });
    b.box_(Mat::PAINT, q, wall + s * 0.03, f + 1.22, 0.05, 0.3, 0.2, 0x2c2f32);
    // Handset between its two cups, and three short strokes below it.
    for o in [-0.07, 0.07] {
        b.box_(Mat::STRIP, q - 0.035 * s, wall + s * 0.03, f + 1.98 + o * 1.5, 0.03, 0.07, 0.09, 0xe23b32);
    }
    b.box_(Mat::STRIP, q + 0.035 * s, wall + s * 0.03, f + 1.98, 0.03, 0.26, 0.05, 0xe23b32);
    for o in [-0.09, 0., 0.09] {
        b.box_(Mat::STRIP, q + o, wall + s * 0.03, f + 1.74, 0.03, 0.08, 0.06, 0xe23b32);
    }
    if !post {
        return;
    }
    let x = wall + s * 0.62;
    let p = d - 1.55;
    b.pole(Mat::BASE, p, x, f + 0.04, 0.15, 0.08, 0x55585a);
    b.box_(Mat::PAINT, p, x, f + 0.84, 0.15, 1.6, 0.15, 0x4a4d50);
    b.box_(Mat::STRIP, p, x, f + 1.79, 0.16, 0.3, 0.16, 0xf05a3c);
}

/// Seokchon: a long core with rounded ends stands in the row of columns and
/// holds the lift. Photos 44580, 6736 and 6738. The length, the order of the
/// boards and which end of the platform it stands on are estimates.
#[allow(clippy::too_many_arguments)]
pub fn lift_block(b: &Batch, d: f64, x: f64, f: f64, h: f64, r: f64, post: Color, base: u32, name: &dyn Fn(bool) -> SignKey) {
    let half = 2.1;
    let dark = 0x3d4046;
    b.box_(Mat::PAINT, d, x, f + 0.006, 2. * r + 0.88, 0.012, 2. * half, 0x5c5d5b);
    let layer = |key: Mat, y: f64, tall: f64, out: f64, c: Color| {
        b.box_(key, d, x, f + y, 2. * (r + out), tall, 2. * half, c);
        for e in [-half, half] {
            b.pole(key, d + e, x, f + y, r + out, tall, c);
        }
    };
    for e in [-half, half] {
        b.pole(Mat::PAINT, d + e, x, f + 0.006, r + 0.44, 0.012, 0x5c5d5b);
    }
    layer(Mat::PAINT, h / 2., h, 0., post);
    for y in [0.14, 0.91, 1.68, 2.45, 3.22].into_iter().filter(|&y| y < h - 0.05) {
        layer(Mat::STEEL, y, 0.014, 0.005, Color::of(0x757677));
    }
    layer(Mat::BASE, 0.065, 0.13, 0.012, Color::of(base));
    for k in [-1., 1.] {
        let side = |u: f64, y: f64, w: f64, tall: f64, c: u32, key: Mat, out: f64| {
            b.box_(key, d + u, x + k * (r + out / 2.), f + y, out, tall, w, c);
        };
        // Dark bands of the transfer signs run from floor to ceiling.
        side(-1.75, h / 2., 0.62, h, dark, Mat::PAINT, 0.012);
        // The door of the lift in its steel frame, with the call button.
        side(0.95, 1.12, 1.36, 2.24, 0xb9bcbe, Mat::STEEL, 0.02);
        side(0.95, 1.05, 1.06, 2.1, 0x6f7478, Mat::STEEL, 0.03);
        side(0.95, 1.05, 0.012, 2.1, 0x33363a, Mat::STEEL, 0.034);
        side(1.78, 1.1, 0.12, 0.3, 0x2f3236, Mat::PAINT, 0.024);
        side(-0.55, 1.5, 1.24, 0.64, 0x6e7174, Mat::STEEL, 0.02);
        b.face(name(k > 0.), d - 0.55, x + k * (r + 0.026), f + 1.5, 1.2, 0.6, k * HALF, WHITE, 0.);
        b.box_(Mat::RED, d + 0.02, x + k * (r + 0.02), f + 2.3, 0.04, 0.26, 0.26, 0xc4262b);
    }
}
