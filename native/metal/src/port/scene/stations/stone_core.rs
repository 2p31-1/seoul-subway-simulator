//! `src/scene/stations/stone-core.ts`.
use crate::canvas::{Pen, canvas_map, css, hex};
use crate::js;
use crate::material::{Mat, Material, Surfaces, mat};
use crate::scene::geometry::*;
use crate::scene::signs::Signs;
use std::sync::Arc;

// Chungmuro, Line 3. The island has no columns. A block of grey granite
// runs down the middle and a ribbed lining curves out of its top into the
// ceiling over each aisle. Passages cut through the block. Seen in the
// photographs of 2013, 2018 and 2025 listed in docs/seoul-line34-platforms.md.
// Heights were judged against the screen doors, and the places of the
// passages and the width of the block are estimates.
const LINING: Mat = mat("rib-lining");
const SLAB: Mat = mat("core-stone");
struct Installed;
fn core_materials(kit: &Surfaces) {
    kit.memo.peek(|| {
        let set = |name: &str, w: f64, h: f64, roughness: f64, draw: fn(&Pen, f64, f64)| {
            let map = canvas_map(w, h, draw).repeating();
            kit.set(name, Material { map: Some(Arc::new(map)), roughness, ..Material::standard() });
        };
        set("rib-lining", 8., 128., 0.62, ribs);
        set("core-stone", 512., 512., 0.6, slabs);
        Installed
    });
}
/// Four ribs of 8 cm to one repeat, lying across the platform.
fn ribs(c: &Pen, w: f64, h: f64) {
    for y in js::range(0., h) {
        let t = (y % 32.) / 32.;
        let v = if t < 0.12 {
            142.
        } else if t < 0.2 {
            188.
        } else if t < 0.86 {
            236. - 14. * t
        } else {
            206.
        };
        c.set_fill_style(hex(js::round(v) as u32 * 0x01_01_01));
        c.fill_rect(0., y, w, 1.);
    }
}
/// Sawn granite slabs, 1.2 m long and 0.6 m high, four to one repeat.
fn slabs(c: &Pen, w: f64, h: f64) {
    let rng = random(331.);
    for i in [0., 1.] {
        for j in [0., 1., 2., 3.] {
            let v = js::round(196. + rng.next() * 22.) as u32;
            c.set_fill_style(hex(v * 0x01_01_01 + 0x00_01_02));
            c.fill_rect(j * 128., i * 256., 128., 256.);
        }
    }
    let grain = ["#5a5c6044", "#ffffff48", "#2e303433"].map(css);
    for _ in 0..26000 {
        let v = rng.next();
        c.set_fill_style(grain[if v < 0.45 { 0 } else if v < 0.8 { 1 } else { 2 }]);
        let (x, y) = (rng.next() * w, rng.next() * h);
        c.fill_rect(x, y, 1.2, 1.2);
    }
    // The profile runs along the canvas, the platform down it.
    c.set_fill_style(css("#4c4e51"));
    for j in [0., 1., 2., 3.] {
        c.fill_rect(j * 128., 0., 2., h);
    }
    for i in [0., 1.] {
        c.fill_rect(0., i * 256., w, 2.);
    }
}
pub fn stone_core_at(route: &str, id: &str) -> bool {
    route == "K3" && id == "331"
}

const HALF_BLOCK: f64 = 1.3;
const SILL: f64 = 2.42;
const REACH: f64 = 1.9;
const STONE: u32 = 0xc6c5c1;
const DARK: u32 = 0xa3a29f;
/// Height of the ceiling beside the doors, above the platform.
pub const CORE_CEILING: f64 = 3.5;
pub struct Core<'a> {
    pub a: f64,
    pub z: f64,
    pub d: f64,
    pub f: f64,
    pub y: f64,
    pub edge: f64,
    pub gap: f64,
    pub ceiling: u32,
    pub stairs: f64,
    pub labels: &'a Signs,
}

/// Stretches of the block along the platform. Passages lie between them.
fn core_spans(a: f64, z: f64, d: f64, stairs: f64) -> impl Iterator<Item = [f64; 2]> {
    let mouth = stairs + 0.9;
    [[a, d - 56.], [d - 48., mouth - 4.4], [mouth, d + 44.], [d + 52., z]].into_iter().filter(|[u, v]| v - u > 1.)
}

pub fn stone_core(b: &Batch, r: &Core) {
    core_materials(&b.kit);
    let &Core { a, z, d, f, y, .. } = r;
    let mid = r.gap / 2.;
    let top = f + CORE_CEILING;
    let out = mid - r.edge - 0.05;
    // Ribs and joints count from the stop; far down the line they would waver.
    let near = || Sweep { uv_origin: d, ..Default::default() };
    let curve = |o: f64| -> Vec<ProfilePoint> {
        (0..9)
            .map(|i| {
                let t = PI / 2. * i as f64 / 8.;
                let rise = f + SILL + 0.1 + (CORE_CEILING - SILL - 0.1) * js::sin(t);
                P3(mid + o * (HALF_BLOCK + REACH * (1. - js::cos(t))), rise, 0.7 + 0.3 * js::sin(t))
            })
            .collect()
    };
    let flat = |u: f64, v: f64, from: f64, to: f64| {
        b.sweep_with(LINING, u, v, &[P(from, top), P(to, top)], r.ceiling, 0.32, 4.2, near());
    };
    for o in [-1., 1.] {
        flat(a, z, mid + o * (HALF_BLOCK + REACH), mid + o * out);
        b.sweep(Mat::BASE, a, z, &[P(mid + o * out, top), P(mid + o * out, y + 0.2)], r.ceiling, 1., 4.2);
        // One line of tubes follows the doors. Short strips cross the aisle.
        let x = mid + o * (out - 0.42);
        let tray = [P(x - 0.15, top - 0.1), P(x - 0.15, top - 0.01), P(x + 0.15, top - 0.01), P(x + 0.15, top - 0.1)];
        b.sweep(Mat::STEEL, a, z, &tray, 0xb4b6b6, 1., 3.2);
        b.sweep(Mat::LAMP, a, z, &[P(x - 0.11, top - 0.09), P(x + 0.11, top - 0.09)], 0xe8f0ff, 1., 3.2);
        for q in js::upto(d - js::floor((d - a - 1.) / 3.2) * 3.2, z - 1., 3.2) {
            let x = mid + o * (HALF_BLOCK + REACH + 0.42);
            b.box_(Mat::STEEL, q, x, top - 0.02, 1.4, 0.05, 0.2, 0xb9bab8);
            b.box_(Mat::LAMP, q, x, top - 0.036, 1.32, 0.03, 0.13, 0xe8f0ff);
        }
    }
    for (n, [u, v]) in core_spans(a, z, d, r.stairs).enumerate() {
        let well = u > r.stairs && u < r.stairs + 2.;
        for o in [-1., 1.] {
            let x = mid + o * HALF_BLOCK;
            b.sweep_with(SLAB, u, v, &[P3(x, f, 0.8), P(x, f + 1.2), P(x, f + SILL)], STONE, 2.4, 3.2, near());
            let foot = [P(x + o * 0.13, f), P(x + o * 0.13, f + 0.2), P(x + o * 0.1, f + 0.24), P(x, f + 0.24)];
            b.sweep(Mat::BASE, u, v, &foot, 0xb3aea6, 1., 3.2);
            // Tubes behind a white lip wash the foot of the lining.
            let lip = [P(x, f + SILL), P(x + o * 0.07, f + SILL), P(x + o * 0.07, f + SILL + 0.05)];
            b.sweep(Mat::STEEL, u, v, &lip, 0xc9cbcb, 1., 3.2);
            b.sweep(Mat::STRIP, u, v, &[P(x + o * 0.066, f + SILL + 0.05), P(x, f + SILL + 0.1)], 0xeef3ff, 1., 3.2);
            b.sweep_with(LINING, u, v, &curve(o), r.ceiling, 0.32, 4.2, near());
        }
        for (end, out) in [(u, -1.), (v, 1.)] {
            if end == a || end == z {
                continue;
            }
            let open = well && out < 0.;
            // The stairs climb between two cheeks where the block opens to them.
            for &o in if open { &[-1., 1.][..] } else { &[0.] } {
                let w = if open { 0.12 } else { 2. * HALF_BLOCK };
                let x = mid + o * (HALF_BLOCK - 0.06);
                let (l, q) = (x - w / 2., x + w / 2.);
                b.quad(SLAB, b.coord(end, l, f), b.coord(end, l, f + SILL), b.coord(end, q, f + SILL), b.coord(end, q, f), STONE, 2.4);
                b.box_(Mat::BASE, end + out * 0.05, x, f + 0.12, w + if open { 0. } else { 0.2 }, 0.24, 0.12, 0xb3aea6);
            }
            for o in [-1., 1.] {
                let mut p = P(mid + if open { o * (HALF_BLOCK - 0.12) } else { 0. }, f + SILL);
                for q in curve(o) {
                    let at = |x: f64, y: f64| b.coord(end, x, y);
                    b.quad(Mat::BASE, at(p[0], p[1]), at(q[0], q[1]), at(q[0], top), at(p[0], top), r.ceiling, 1.);
                    p = q;
                }
            }
        }
        // Boards, lit charts and stone seats repeat along each stretch.
        let count = js::max(1., js::floor((v - u) / 14.));
        let pitch = (v - u) / count;
        for i in js::range(0., count) {
            for o in [-1., 1.] {
                let at = u + (i + 0.5) * pitch;
                let x = mid + o * HALF_BLOCK;
                let facing = o * PI / 2.;
                let labels = r.labels;
                let (w, h) = labels.plaque.as_ref().map_or((1.66, 0.92), |p| (p.width, p.height));
                b.box_(Mat::STEEL, at, x + o * 0.02, f + 1.78, 0.04, h + 0.04, w + 0.04, 0x8d9091);
                b.face(labels.name_for(o < 0.), at, x + o * 0.044, f + 1.78, w, h, facing, 0xffffff, 0.);
                if pitch < 9. {
                    continue;
                }
                b.box_(Mat::PAINT, at - 4.3, x + o * 0.05, f + 1.6, 0.1, 0.86, 3.34, 0x3c4043);
                b.face(labels.map, at - 4.3, x + o * 0.104, f + 1.6, 3.2, 0.8, facing, 0xffffff, 0.);
                b.box_(Mat::BASE, at + 3.6, x + o * 0.22, f + 0.235, 0.44, 0.47, 2.8, DARK);
                b.box_(Mat::STEEL, at + 5.6, x + o * 0.03, f + 1.4, 0.06, 0.62, 0.46, 0xa4a9a6);
                if (i + n as f64) % 2. == 0. {
                    b.box_(Mat::PAINT, at + 6.2, x + o * 0.05, f + 0.98, 0.1, 0.4, 0.3, 0xa52a22);
                }
            }
        }
    }
    // The ceiling runs level over the passages.
    let mut from = a;
    for [u, v] in core_spans(a, z, d, r.stairs).chain([[z, z]]) {
        if u - from > 0.1 {
            flat(from, u, mid - HALF_BLOCK - REACH, mid + HALF_BLOCK + REACH);
            for x in [mid - 1.1, mid + 1.1] {
                b.box_(Mat::LAMP, (from + u) / 2., x, top - 0.03, 0.2, 0.03, 1.24, 0xe8f0ff);
            }
        }
        from = v;
    }
}
