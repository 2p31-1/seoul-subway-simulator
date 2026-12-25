//! 광명역의 껍데기: 큰 지붕 끝의 격자 유리, 길 쪽의 처마, 승강장의 구멍 뚫린 벽판.
//!
//! The plan is OSM way 371375388: the vault reaches 46 to 48 m to either side
//! of the axis of the hall and the eaves 66 to 71 m, both over the whole 307 m.
//! Everything else is read off photographs, heights and pitches are estimates:
//! the lattice from Gwangmyeong_Station_Korail_20170909.JPG and
//! Gwangmyeong_Station-Platform.JPG, the eaves from Gwangmyeong_04.jpg and
//! KTX-Gwangmyeong-station-entrance-east-20191024-120423.jpg, the wall from
//! Gwangmyeong_Station_sign.jpg, all on Wikimedia Commons.
use super::geometry::{Batch, P};
use super::gwangmyeong_yard::{PLAZA, WIDTH};
use crate::canvas::{Pen, canvas_map, css};
use crate::js;
use crate::material::{Mat, Material, Side, mat};
use std::sync::Arc;

const AXIS: f64 = WIDTH / 2.;
const WHITE: u32 = 0xe2e4e1;
/// Length of one pair of wall panels with the strip of concrete beside it.
const BAY: f64 = 3.8;
const PANEL: f64 = 1.51;

fn double(b: &Batch, name: &str, make: impl FnOnce() -> Material) -> Mat {
    let key = mat(name);
    if !b.kit.has(key) {
        b.kit.set(name, Material { side: Side::Double, ..make() });
    }
    key
}

/// Two square panels of pale concrete with ten rows of square holes, and the
/// plain strip between the pairs.
fn paint_panels(g: &Pen, w: f64, h: f64) {
    g.set_fill_style(css("#b9b8b2"));
    g.fill_rect(0., 0., w, h);
    let side = w * PANEL / BAY;
    for k in [0., 1.] {
        let x = k * side;
        g.set_fill_style(css("#4a4a48"));
        g.fill_rect(x, 0., side, h);
        g.set_fill_style(css(if k == 0. { "#d5d4cf" } else { "#cfcec9" }));
        g.fill_rect(x + 2.5, 2.5, side - 5., h - 5.);
        for i in js::range(0., 10.) {
            for j in js::range(0., 10.) {
                let (u, v) = (x + side * (0.1 + 0.8 * i / 9.), h * (0.1 + 0.8 * j / 9.));
                g.set_fill_style(css("#33332f"));
                g.fill_rect(u - side * 0.017, v - h * 0.017, side * 0.034, h * 0.034);
                // The lit lower rim of the hole.
                g.set_fill_style(css("#efeee9"));
                g.fill_rect(u - side * 0.017, v + h * 0.017, side * 0.034, 1.2);
            }
        }
    }
}

/// Pale polished slabs of 60 cm, the floor of the platforms. The scanned granite is brown.
fn paint_slabs(g: &Pen, w: f64, h: f64) {
    let n = 4.;
    for i in js::range(0., n) {
        for j in js::range(0., n) {
            let tone = ["#d6d5d0", "#d0cfca", "#dbdad5", "#d3d1cb"][((i * 3. + j * 5. + i * j) % 4.) as usize];
            g.set_fill_style(css("#a5a39d"));
            g.fill_rect(i * w / n, j * h / n, w / n, h / n);
            g.set_fill_style(css(tone));
            g.fill_rect(i * w / n + 1., j * h / n + 1., w / n - 2., h / n - 2.);
        }
    }
}
/// Side of the picture of `floor`, metres.
pub const SLABS: f64 = 2.4;
pub fn floor(b: &Batch, polished: bool) -> Mat {
    let (name, roughness) = if polished { ("gwangmyeong-floor", 0.3) } else { ("gwangmyeong-pavement", 0.92) };
    double(b, name, || Material { map: Some(Arc::new(canvas_map(512., 512., paint_slabs).repeating())), roughness, ..Material::standard() })
}

/// The wall behind a platform of the shuttle: `x` its face, `side` towards the
/// tracks, from the platform at `foot` up to `top`.
pub fn wall(b: &Batch, [start, end]: [f64; 2], x: f64, side: f64, foot: f64, top: f64) {
    let key = double(b, "gwangmyeong-panels", || Material {
        map: Some(Arc::new(canvas_map(640., 254., paint_panels).repeating())),
        roughness: 0.86,
        ..Material::standard()
    });
    let low = foot + 0.42;
    b.sweep(Mat::PAINT, start, end, &[P(x, foot), P(x, low)], 0xc4c2bb, 2.2, 3.2);
    let rows = (top - low) / PANEL;
    // Batches of whole bays keep the counts of the picture small.
    let step = BAY * 8.;
    for a in js::upto(start, end, step) {
        let z = js::min(end, a + step);
        let n = (z - a) / BAY;
        let q = x + side * 0.012;
        b.quad_uv(
            key,
            [
                (b.coord(a, q, low), [0., 0.]),
                (b.coord(z, q, low), [n, 0.]),
                (b.coord(z, q, top), [n, rows]),
                (b.coord(a, q, top), [0., rows]),
            ],
            0xffffff,
        );
    }
}

/// The glass of one end of the vault at `d`, in a lattice of white steel that
/// stands `out` of it. `crown` is the height of the vault over an offset from
/// the axis. The glass begins over the bridge at `sill`.
pub fn curtain(b: &Batch, d: f64, out: f64, sill: f64, crown: &dyn Fn(f64) -> f64) {
    const REACH: f64 = 46.;
    const PITCH: f64 = 2.;
    let glass = double(b, "gwangmyeong-curtain", || Material {
        color: crate::geom::color(0xc9dde2),
        transparent: true,
        opacity: 0.2,
        depth_write: false,
        roughness: 0.12,
        metalness: 0.3,
        ..Material::standard()
    });
    let bays = REACH / PITCH;
    for i in js::range(-bays, bays) {
        let (u, v) = (i * PITCH, (i + 1.) * PITCH);
        b.quad(
            glass,
            b.coord(d, AXIS + u, sill),
            b.coord(d, AXIS + v, sill),
            b.coord(d, AXIS + v, crown(v)),
            b.coord(d, AXIS + u, crown(u)),
            0xffffff,
            4.,
        );
    }
    let outer = d + out * 0.9;
    for i in js::range_to(-bays, bays) {
        let u = i * PITCH;
        let h = crown(u) - sill;
        b.box_(Mat::BASE, d, AXIS + u, sill + h / 2., 0.07, h, 0.12, WHITE);
        // Every third post is a truss: a second chord with rungs.
        if i % 3. == 0. {
            b.box_(Mat::BASE, outer, AXIS + u, sill + h / 2., 0.13, h, 0.13, WHITE);
            for k in js::upto(sill, sill + h, PITCH) {
                b.box_(Mat::BASE, d + out * 0.45, AXIS + u, k, 0.06, 0.06, 0.9, WHITE);
            }
        }
    }
    for y in js::upto(sill, crown(0.), PITCH) {
        // Half the width of the vault at this height.
        let half = (1..=(REACH * 4.) as usize).map(|k| k as f64 / 4.).take_while(|&u| crown(u) > y).last().unwrap_or(0.);
        b.box_(Mat::BASE, d, AXIS, y, half * 2., 0.07, 0.12, WHITE);
        b.box_(Mat::BASE, outer, AXIS, y, half * 2., 0.09, 0.09, WHITE);
    }
    // The rim of the vault over the lattice.
    for i in js::range(-bays, bays) {
        let (u, v) = (i * PITCH, (i + 1.) * PITCH);
        for (at, r) in [(d, 0.12), (d + out * 1.3, 0.1)] {
            b.rod(Mat::BASE, b.coord(at, AXIS + u, crown(u) - 0.1), b.coord(at, AXIS + v, crown(v) - 0.1), r, WHITE, 0.);
        }
        b.rod(Mat::BASE, b.coord(d, AXIS + u, crown(u) - 0.1), b.coord(d + out * 1.3, AXIS + v, crown(v) - 0.1), 0.05, WHITE, 0.);
    }
}

/// Section of the eaves: metres from the axis, height over the plaza. They
/// hang low beside the vault and rise towards the street.
const EAVES: [[f64; 2]; 6] = [[47.9, 7.8], [51.5, 7.2], [55.5, 7.5], [60., 8.8], [65., 10.8], [69., 12.7]];
fn soffit(v: f64) -> f64 {
    let i = EAVES.iter().rposition(|p| p[0] <= v).unwrap_or(0).min(EAVES.len() - 2);
    let ([a, y], [z, h]) = (EAVES[i], EAVES[i + 1]);
    PLAZA + y + (h - y) * (v - a) / (z - a)
}

/// The eaves over the pavement on both sides of the hall, from `a` to `z`,
/// with the glass front of the halls under them.
pub fn eaves(b: &Batch, [a, z]: [f64; 2]) {
    const FRONT: f64 = 57.;
    const POSTS: f64 = 63.6;
    const THICK: f64 = 0.36;
    let sheet = double(b, "gwangmyeong-eaves", || Material { roughness: 0.55, ..Material::standard() });
    let pane = double(b, "gwangmyeong-front", || Material { roughness: 0.16, metalness: 0.2, ..Material::standard() });
    let bays = 40.;
    let bay = (z - a) / bays;
    for s in [-1., 1.] {
        let x = |v: f64| AXIS + s * v;
        let under = EAVES.map(|[v, _]| P(x(v), soffit(v)));
        let over = EAVES.map(|[v, _]| P(x(v), soffit(v) + THICK));
        b.sweep(sheet, a - 1.5, z + 1.5, &under, 0xe6e4dc, 4., 8.);
        b.sweep(sheet, a - 1.5, z + 1.5, &over, 0xa9aeb0, 4., 8.);
        for v in [EAVES[0][0], EAVES[5][0]] {
            b.sweep(sheet, a - 1.5, z + 1.5, &[P(x(v), soffit(v)), P(x(v), soffit(v) + THICK)], 0xd9dbd9, 4., 8.);
        }
        for d in [a - 1.5, z + 1.5] {
            for w in EAVES.windows(2) {
                let (u, v) = (w[0][0], w[1][0]);
                let at = |v: f64, up: f64| b.coord(d, x(v), soffit(v) + up);
                b.quad(sheet, at(u, 0.), at(v, 0.), at(v, THICK), at(u, THICK), 0xd9dbd9, 4.);
            }
        }
        // Pavement of the plaza up to the road, 5 cm proud of the ground.
        b.sweep(floor(b, false), a, z, &[P(x(47.9), PLAZA + 0.05), P(x(70.), PLAZA + 0.05), P(x(70.), PLAZA - 0.9)], 0xd2cfc8, SLABS, 6.);
        // Glass between white posts, on a low kerb.
        let top = soffit(FRONT) - 0.05;
        b.sweep(pane, a, z, &[P(x(FRONT), PLAZA + 0.05), P(x(FRONT), top)], 0x5f7b88, 4., 8.);
        for (y, h) in [(PLAZA + 0.2, 0.3), (PLAZA + 2.7, 0.14), (PLAZA + 5.2, 0.1), (top - 0.12, 0.24)] {
            b.box_(Mat::BASE, (a + z) / 2., x(FRONT + 0.05), y, 0.12, h, z - a, WHITE);
        }
        for i in js::range_to(0., bays) {
            let d = a + i * bay;
            b.box_(Mat::BASE, d, x(FRONT + 0.06), (PLAZA + top) / 2., 0.16, top - PLAZA, 0.16, WHITE);
            if i < bays {
                for k in [1. / 3., 2. / 3.] {
                    b.box_(Mat::BASE, d + k * bay, x(FRONT + 0.04), (PLAZA + top) / 2., 0.07, top - PLAZA, 0.06, WHITE);
                }
            }
            // A rib under the sheet, and round posts with two arms at the kerb.
            for w in EAVES.windows(2) {
                let (u, v) = (w[0][0], w[1][0]);
                b.rod(Mat::BASE, b.coord(d, x(u), soffit(u) - 0.14), b.coord(d, x(v), soffit(v) - 0.14), 0.11, WHITE, 0.);
            }
            let head = soffit(POSTS) - 0.2;
            b.pole(Mat::BASE, d, x(POSTS), (PLAZA + head) / 2., 0.24, head - PLAZA, WHITE);
            for v in [POSTS - 3.8, POSTS + 3.8] {
                b.rod(Mat::BASE, b.coord(d, x(POSTS), head - 2.6), b.coord(d, x(v), soffit(v) - 0.2), 0.1, WHITE, 0.);
            }
            b.box_(Mat::STRIP, d + bay / 2., x(60.5), soffit(60.5) - 0.05, 0.34, 0.06, 0.34, 0xfff6dd);
        }
        // Grey cladding closes the halls at both ends.
        for d in [a, z] {
            for (u, v) in [(47.9, 51.5), (51.5, 55.5), (55.5, FRONT)] {
                let at = |v: f64, y: f64| b.coord(d, x(v), y);
                b.quad(sheet, at(u, PLAZA), at(v, PLAZA), at(v, soffit(v)), at(u, soffit(u)), 0x9da2a3, 4.);
            }
            for y in js::upto(PLAZA + 1.2, PLAZA + 7., 1.2) {
                b.box_(Mat::RUBBER, d, x((47.9 + FRONT) / 2.), y, FRONT - 47.9, 0.025, 0.03, 0x5d6163);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eaves_stay_on_the_plan_and_over_people() {
        assert!(EAVES.windows(2).all(|w| w[1][0] > w[0][0]));
        // The nearest road runs 76 m from the axis.
        assert!(EAVES[5][0] < 71.);
        for [v, y] in EAVES {
            assert!(y > 6.);
            assert!((soffit(v) - PLAZA - y).abs() < 1e-9);
        }
    }
}
