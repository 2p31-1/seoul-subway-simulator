//! Small things on the flat ceilings of the underground platforms of Lines 3
//! to 8: hanging loudspeakers, square air outlets and dark intakes, detectors
//! and cameras. The green emergency exit sign belongs to the stairs.
//!
//! Seen at Cheonho (#861, #24869), Madu (#5712), Seoul National University of
//! Education (#28519), Gasan Digital Complex (#28511) and Konkuk University
//! (#4717). Elsewhere, and in the spacing everywhere, they are an estimate.
//! Sizes are read against the ceiling panels, not measured.
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::Batch;

pub struct Aisle<'a> {
    /// The platform along the track, and the middle of the station.
    pub a: f64,
    pub z: f64,
    pub centre: f64,
    /// Edge at the doors and the back, and the way from the back to the edge.
    pub edge: f64,
    pub back: f64,
    pub s: f64,
    /// Where the flat panels begin, from the edge.
    pub rim: f64,
    /// The row of columns, from the edge.
    pub post: f64,
    pub lamps: &'a [f64],
    /// Half the length of a lamp, and the pitch of a row. Zero for a line.
    pub pitch: f64,
    /// The station draws its own air outlets.
    pub vented: bool,
    /// Round lights along the doors, where the intakes would stand.
    pub spots: bool,
}

/// `height` is the underside at an offset, `open` a hole for stairs.
pub fn ceiling_props(b: &Batch, r: &Aisle, height: impl Fn(f64) -> f64, open: impl Fn(f64, f64, f64) -> bool) {
    let w = js::abs(r.edge - r.back);
    if w < 2.6 {
        return;
    }
    // Beside the columns, never inside one.
    let beside = |u: f64| {
        let off = u - r.post;
        r.edge - r.s * if js::abs(off) < 0.85 { r.post + if off > 0. && r.post + 1.1 < w { 0.85 } else { -0.85 } } else { u }
    };
    let at = |k: f64| beside(w * k);
    // Everything stands half way between two lamps.
    let clear = |d: f64, x: f64, m: f64| {
        let away = js::abs((d - r.centre) - js::round((d - r.centre) / r.pitch) * r.pitch);
        let lamp = r.lamps.iter().any(|row| js::abs(x - row) < m + 0.14 && (r.pitch < 2.4 || away < m + 0.7));
        d > r.a + 1. && d < r.z - 1. && !lamp && !open(d, x, m + 0.3)
    };
    let row = r.lamps.iter().map(|x| js::abs(x - r.edge)).fold(w, js::min);
    let first = r.centre - js::floor((r.centre - r.a - 1.) / 8.4) * 8.4;
    for (i, o) in js::upto(first, r.z, 8.4).enumerate() {
        // Outlets fill gaps in the lamp row (Gasan), intakes stand between that
        // row and the doors (Cheonho). A row without gaps leaves only the latter.
        let along = o + if r.spots { 2.8 } else { 1.4 };
        let gap = [along, r.edge - r.s * row];
        let door = [along, beside(js::max(row * 0.62, r.rim + 0.38))];
        let filled = i % 2 == 1 && clear(gap[0], gap[1], 0.31);
        let vent = if filled { gap } else { door };
        if !r.vented && clear(vent[0], vent[1], 0.31) {
            let h = height(vent[1]);
            if i % 2 == 0 { intake(b, vent, h) } else { outlet(b, vent, h) }
        }
        let horn = [o + 4.2, at(0.6)];
        if clear(horn[0], horn[1], 0.14) {
            speaker(b, horn, height(horn[1]));
        }
        for (d, k) in [(o + 7., 0.32), (o + 2.8 + 1.4, 0.86)] {
            if clear(d, at(k), 0.06) {
                detector(b, [d, at(k)], height(at(k)));
            }
        }
        if i % 3 == 1 {
            let x = r.edge - r.s * js::max(0.95, r.rim + 0.15);
            if clear(o + 7., x, 0.1) {
                camera(b, [o + 7., x], height(x), if i % 2 == 0 { 1. } else { -1. });
            }
        }
    }
}

/// A white cone on a short neck, open side down.
fn speaker(b: &Batch, [d, x]: [f64; 2], h: f64) {
    b.pole(Mat::BASE, d, x, h - 0.03, 0.05, 0.06, 0xc9c7c1);
    for (r, y) in [(0.072, 0.075), (0.098, 0.1), (0.124, 0.125), (0.146, 0.148)] {
        b.pole(Mat::BASE, d, x, h - y, r, 0.026, 0xdedcd6);
    }
    b.pole(Mat::BASE, d, x, h - 0.163, 0.118, 0.006, 0x8d8b87);
}
/// Nested square louvres, one panel of 0.6 m.
fn outlet(b: &Batch, [d, x]: [f64; 2], h: f64) {
    for (i, half) in [0.3, 0.225, 0.15, 0.075].into_iter().enumerate() {
        let y = h - 0.01 - i as f64 * 0.004;
        b.box_(Mat::BASE, d, x, y, half * 2., 0.016, half * 2., 0x6b6964);
        b.box_(Mat::BASE, d, x, y - 0.003, half * 2. - 0.05, 0.016, half * 2. - 0.05, 0xd2d0ca);
    }
}
fn intake(b: &Batch, [d, x]: [f64; 2], h: f64) {
    b.box_(Mat::BASE, d, x, h - 0.01, 0.6, 0.016, 0.6, 0xc4c2bc);
    b.box_(Mat::BASE, d, x, h - 0.014, 0.52, 0.016, 0.52, 0x1f2021);
    for i in [-3., -2., -1., 0., 1., 2., 3.] {
        b.box_(Mat::BASE, d + i * 0.066, x, h - 0.02, 0.52, 0.016, 0.018, 0x55534f);
    }
}
fn detector(b: &Batch, [d, x]: [f64; 2], h: f64) {
    b.pole(Mat::BASE, d, x, h - 0.012, 0.055, 0.024, 0xe2e0da);
    b.pole(Mat::BASE, d, x, h - 0.034, 0.032, 0.024, 0xcfcdc7);
}
/// A dark barrel under a white mount on a thin pole (#861), looking along the
/// platform and a little down.
fn camera(b: &Batch, [d, x]: [f64; 2], h: f64, way: f64) {
    b.pole(Mat::STEEL, d, x, h - 0.2, 0.014, 0.4, 0xb9b8b4);
    b.box_(Mat::PAINT, d, x, h - 0.44, 0.09, 0.12, 0.13, 0xdcdcd8);
    let at = |u: f64| b.coord(d + way * u, x, h - 0.55 - u * 0.2);
    b.rod(Mat::PAINT, at(-0.11), at(0.13), 0.058, 0x8f8f8d, 0.);
    b.rod(Mat::BASE, at(0.06), at(0.135), 0.064, 0x2a2b2d, 0.);
    b.rod(Mat::BASE, at(0.12), at(0.128), 0.056, 0x0e0f11, 0.112);
    b.rod(Mat::PAINT, at(-0.112), at(-0.106), 0.056, 0x8f8f8d, 0.1);
}

/// The lit green running man, hung beside the way out board at the stairs.
pub fn exit_lamp(b: &Batch, d: f64, x: f64, y: f64, top: f64) {
    b.box_(Mat::BASE, d, x, y, 0.42, 0.24, 0.07, 0x4b4e4d);
    for o in [-0.15, 0.15] {
        b.box_(Mat::STEEL, d, x + o, (y + 0.12 + top) / 2., 0.014, js::max(0.02, top - y - 0.12), 0.014, 0x8e8f8c);
    }
    for (o, yaw) in [(-1., 0.), (1., js::PI)] {
        b.face(crate::material::mat("exit-lamp"), d + o * 0.037, x, y, 0.4, 0.22, yaw, 0xffffff, 0.);
    }
}
