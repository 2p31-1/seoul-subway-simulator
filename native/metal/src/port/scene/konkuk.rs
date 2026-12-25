//! src/scene/konkuk.ts
use crate::scene::open_concrete;
use super::concourse::station_hall;
use super::geometry::*;
use super::platform_access::UNDERPASS_DROP;
use crate::course::{Course, Platform};
use crate::js;
use crate::material::{Mat, Material, mat};

// Line 2's 3F side platforms descend to a 2F concourse. The station
// diagram shows two wider stair halls linked by a narrower passage.
// Longitudinal dimensions are estimates, relative to the platform centre.
pub fn konkuk(c: &Course, st: &Platform) -> bool {
    c.line.code == "K2" && st.stop.code == "212"
}
pub fn konkuk_access(st: &Platform) -> [f64; 2] {
    [st.d - 40., st.d + 40.]
}
pub const HALL_HALF: f64 = 74.;
pub const HALL_BASE: f64 = -5.12;
pub fn konkuk_hall(b: &Batch, st: &Platform, lo: f64, hi: f64, f: f64) {
    let mid = (lo + hi) / 2.;
    let floor = f - UNDERPASS_DROP;
    let top = -1.36;
    let hall = station_hall(&b.course, st);
    let section = |a: f64, z: f64, inset: f64| {
        let left = lo + inset;
        let right = hi - inset;
        b.sweep(Mat::CEMENT, a, z, &[P(left, top), P(left, HALL_BASE), P(right, HALL_BASE), P(right, top)], 0xbab9b3, 2., 3.2);
        // The ticket hall lays its own floor (bridge_hall.rs).
        let [from, to] = hall.as_ref().map_or([z, z], |hall| [hall.a - 0.05, hall.z + 1.75].map(|d| js::min(z, js::max(a, d))));
        for [u, v] in [[a, from], [to, z]] {
            if v - u > 0.01 {
                b.sweep(Mat::GRANITE, u, v, &[P(left, floor), P(right, floor)], 0xccccca, 2., 3.2);
            }
        }
        for x in [left, right] {
            let side = if x < mid { -1. } else { 1. };
            b.sweep(Mat::STEEL, a, z, &[P(x + side * 0.03, -2.04), P(x + side * 0.03, -3.85)], 0x486068, 1., 3.2);
            for d in js::upto(a, z, 1.8) {
                b.box_(Mat::BASE, d, x + side * 0.06, -2.95, 0.09, 1.87, 0.09, 0xbac0bc);
            }
        }
    };
    let a = st.d - HALL_HALF;
    let z = st.d + HALL_HALF;
    let inset = 3.;
    section(a, st.d - 24., 0.);
    section(st.d - 24., st.d + 24., inset);
    section(st.d + 24., z, 0.);
    for side in [-1., 1.] {
        let y = (top + HALL_BASE) / 2.;
        let h = top - HALL_BASE;
        b.box_(Mat::BASE, st.d + side * HALL_HALF, mid, y, hi - lo, h, 0.15, 0xbab9b3);
        for x in [lo + inset / 2., hi - inset / 2.] {
            b.box_(Mat::BASE, st.d + side * 24., x, y, inset, h, 0.15, 0xbab9b3);
        }
    }
}

// See docs/seoul-elevated-platforms.md for the photographed views and estimates.
pub fn konkuk_roof(b: &Batch, a: f64, z: f64, gap: f64) {
    let mid = gap / 2.;
    b.sweep(Mat::GLASS, a, z, &[P(mid - 1.12, 7.56), P(mid + 1.12, 7.56)], 0xd9e9ee, 1., 3.2);
    for s in [-1., 1.] {
        b.sweep(Mat::LAMP, a, z, &[P(mid + s * 0.99, 7.51), P(mid + s * 1.1, 7.51)], 0xf4efe0, 1., 3.2);
    }
    for d in js::upto(a, z + 0.001, 3.) {
        b.box_(Mat::STEEL, d, mid, 7.52, 2.31, 0.09, 0.081, 0x848881);
    }
}

#[allow(clippy::too_many_arguments)]
pub fn konkuk_side(b: &Batch, a: f64, z: f64, gap: f64, x: f64, s: f64, f: f64, panel: u32, roof: u32, rib: u32) {
    let (inner, ridge, eave) = (x - s * 0.095, gap / 2. + s * 1.12, x + s * 0.21);
    // The slab ends on x. Clad it 30 mm proud so the two faces do not flicker.
    let face = x + s * 0.03;
    b.sweep(Mat::BASE, a, z, &[P(face, -1.33), P(face, f + 1.02), P(inner, f + 1.02), P(inner, f)], panel, 1., 3.2);
    b.sweep(Mat::GLASS, a, z, &[P(x, f + 1.02), P(x, 4.01)], 0xb0ccce, 1., 3.2);
    b.sweep(Mat::PAINT, a, z, &[P(inner, f + 1.46), P(inner, f + 1.68)], 0x347959, 1., 3.2);
    b.sweep(Mat::PAINT, a, z, &[P(x, 4.01), P(x, 4.57)], 0xd6d2bb, 1., 3.2);
    b.sweep(Mat::BASE, a, z, &[P(x, 4.57), P(x, 5.78)], 0x47403e, 1., 3.2);
    for i in 0..10 {
        let y = 4.6 + i as f64 * 0.115;
        b.sweep(Mat::PAINT, a, z, &[P(inner, y), P(x, y + 0.07)], 0x71655e, 1., 3.2);
    }
    for h in [f + 0.066, f + 1.02, 4.01, 4.57] {
        b.sweep(Mat::STEEL, a, z, &[P(inner - s * 0.018, h - 0.034), P(inner - s * 0.018, h + 0.034), P(x, h + 0.034)], 0x676863, 1., 3.2);
    }
    let sheet = [P(eave, 5.7), P(ridge, 7.56), P(ridge, 7.71), P(eave, 5.85), P(eave, 5.7)];
    b.sweep(open_concrete::sheet(b, &sheet), a, z, &sheet, roof, 1., 3.2);
    for i in 0..=7 {
        let u = eave + (ridge - eave) * i as f64 / 7.;
        let y = 5.7 + 1.86 * i as f64 / 7.;
        b.sweep(Mat::PAINT, a, z, &[P(u - 0.05, y), P(u - 0.05, y - 0.16), P(u + 0.05, y - 0.16), P(u + 0.05, y)], rib, 1., 3.2);
    }
    let count = ((z - a) / 1.5).ceil() as usize;
    for i in 0..=count {
        let d = a + (z - a) * i as f64 / count as f64;
        b.box_(Mat::STEEL, d, x - s * 0.033, 2.99, 0.092, 3.19, 0.052, 0x87887e);
        if i % 4 == 0 {
            b.box_(Mat::PAINT, d, inner, (f + 5.68) / 2., 0.18, 5.68 - f, 0.19, 0x578476);
            b.rod(Mat::PAINT, b.coord(d, x, 5.56), b.coord(d, ridge, 7.4), 0.105, rib, 0.187);
        }
    }
}

/// Panes tinted brown, dark against the track (Konkuk and Gangbyeon, 2022).
pub fn gate_glass(b: &Batch) -> Mat {
    let brown = mat("gate-glass");
    if !b.kit.has(brown) {
        let tint = Material { color: crate::geom::Color::of(0x4a382b), transparent: true, opacity: 0.66, depth_write: false, roughness: 0.12, ..Material::standard() };
        b.kit.set("gate-glass", tint);
    }
    brown
}
#[allow(clippy::too_many_arguments)]
pub fn konkuk_doors(
    b: &Batch, positions: &[f64], x: f64, s: f64, f: f64, width: f64, a: f64, z: f64,
    warning: Option<super::signs::SignKey>, leaves: Option<[&Batch; 2]>,
) {
    let brown = gate_glass(b);
    let (ivory, yellow, glass) = (0xe9e9e3, 0xe5ca84, 0xffffff);
    let fixed = |l: f64, r: f64| {
        let n = ((r - l) / 1.29).ceil() as usize;
        let pane = x - s * 0.044;
        for i in 0..n {
            let length = (r - l) / n as f64;
            let d = l + (i as f64 + 0.5) * length;
            if length < 0.1 {
                continue;
            }
            b.box_(Mat::PAINT, d, pane, f + 0.175, 0.096, 0.35, length, ivory);
            b.box_(brown, d, pane, f + 0.956, 0.032, 1.212, length - 0.065, glass);
            b.box_(Mat::PAINT, d, pane, f + 1.592, 0.09, 0.068, length, ivory);
            b.box_(Mat::PAINT, d - length / 2. + 0.033, pane, f + 0.95, 0.085, 1.25, 0.065, ivory);
            b.box_(Mat::RUBBER, d, pane, f + 0.044, 0.109, 0.088, length, 0x303334);
        }
    };
    let mut cursor = a;
    for &d in positions {
        fixed(cursor, d - width / 2.);
        cursor = d + width / 2.;
        for o in [-1., 1.] {
            let leaf = leaves.map_or(b, |parts| parts[if o < 0. { 0 } else { 1 }]);
            let (mid, px, len) = (d + o * width / 4., x + s * 0.063, width / 2. - 0.01);
            leaf.box_(brown, mid, px, f + 0.897, 0.03, 1.21, len, glass);
            leaf.box_(Mat::PAINT, mid, px, f + 0.166, 0.058, 0.27, len, yellow);
            leaf.box_(Mat::PAINT, mid, px, f + 1.506, 0.052, 0.037, len, yellow);
            leaf.box_(Mat::RUBBER, d + o * 0.024, px, f + 0.771, 0.057, 1.49, 0.042, 0x24272a);
            if let Some(warning) = warning {
                for k in [-1., 1.] {
                    leaf.face(warning, mid, px + k * 0.021, f + 1.327, 0.69, 0.206, k * HALF, WHITE, 0.);
                }
            }
            b.box_(Mat::PAINT, d + o * (width / 2. + 0.045), x, f + 0.816, 0.212, 1.632, 0.09, ivory);
            b.box_(Mat::LIGHT, d + o * (width / 2. + 0.045), x, f + 1.639, 0.152, 0.024, 0.076, 0xe7b451);
        }
    }
    fixed(cursor, z);
}
