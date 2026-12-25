//! src/scene/stations/viaduct-house.ts
use super::viaduct_fronts::{viaduct_front, viaduct_fronts};
use crate::course::Platform;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::*;
use crate::scene::signs::Signs;
use crate::scene::verge::verge_land;

/// Galmae and Namchuncheon stand under and around their own viaduct. Their
/// storeys follow the street photographs in docs/seoul-station-survey.md;
/// bay widths, depths and the side that carries the name are estimates.
pub fn viaduct_house(line: &str, code: &str) -> bool {
    line.starts_with("Kf") && matches!(code, "P123" | "P139") || viaduct_front(line, code)
}
#[allow(clippy::too_many_arguments)]
pub fn viaduct_storey(b: &Batch, st: &Platform, lo: f64, hi: f64, a: f64, z: f64, f: f64, labels: &Signs) {
    let c = &b.course;
    let land = verge_land(c);
    let ground = land.as_ref().and_then(|l| l.ground.as_ref());
    let nam = st.stop.code == "P139";
    let depth = |d: f64, x: f64| {
        let p = c.frame(d);
        let q = x * c.layout_sign(d);
        js::min(-4., ground.map_or(p.y - 8.2, |g| g(p.x - p.dz * q, p.z + p.dx * q)) - p.y)
    };
    if viaduct_front(&c.line.code, &st.stop.code) {
        return viaduct_fronts(b, st, lo, hi, a, z, f, labels, &depth);
    }
    let front = c.dir * c.layout_sign(st.d);
    let hall = if nam && !crate::material::WEB_LOOK { crate::scene::concourse::station_hall(c, st) } else { None };
    for s in [-1., 1.] {
        let x = if s < 0. { lo } else { hi };
        let o = x + s * 0.34;
        let band = |from: f64, to: f64, color: u32, u: f64| b.sweep(Mat::BASE, a, z, &[P(u, from), P(u, to)], color, 2.4, 8.);
        if nam {
            // Grey cladding, open at the platform windows, over two open storeys.
            band(-2.7, f + 0.38, 0xb1ada7, o);
            band(f + 2.62, 6.5, 0xb1ada7, o);
            for y in [f + 0.38, f + 2.62] {
                b.sweep(Mat::BASE, a, z, &[P(x, y), P(o, y)], 0x9a9792, 2., 8.);
            }
            for y in [-1.5, -0.3, 3.9, 5.] {
                b.sweep(Mat::PAINT, a, z, &[P(o + s * 0.012, y), P(o + s * 0.012, y + 0.05)], 0x8a8681, 2., 8.);
            }
            b.sweep(Mat::BASE, a, z, &[P(o + s * 0.3, -2.78), P(o + s * 0.3, -2.56), P(o, -2.5)], 0xc3c0ba, 2., 8.);
            if let Some(hall) = &hall {
                super::gyeongchun_rooms::arcade(b, [a, z], o, s, st.d, hall);
            } else {
                b.sweep(Mat::BASE, a, z, &[P(o, -2.7), P(o - s * 5., -2.7)], 0x8f8c87, 2., 8.);
                b.sweep(Mat::BASE, a, z, &[P(o - s * 5., -2.7), P(o - s * 5., -9.6)], 0x75736f, 2.4, 8.);
            }
            b.sweep(Mat::BASE, a, z, &[P(o, -5.9), P(o, -5.), P(o - s * 5., -5.)], 0xaaa7a1, 2., 8.);
            let n = js::round((z - a) / 8.4);
            let step = (z - a) / n;
            for i in js::range_to(0., n) {
                let d = a + i * step;
                let y = depth(d, o) - 0.3;
                b.box_(Mat::BASE, d, o - s * 0.45, (y - 2.7) / 2., 0.95, -2.7 - y, 0.95, 0xb1ada7);
                if i == n {
                    continue;
                }
                // Louvres under the eaves and railings on the middle floor.
                b.box_(Mat::PAINT, d + step / 2., o + s * 0.02, 5.95, 0.04, 0.62, step - 1.3, 0x85827d);
                for y in [-4.5, -4.] {
                    b.box_(Mat::STEEL, d + step / 2., o - s * 0.2, y, 0.05, 0.05, step - 1., 0xb4b8ba);
                }
            }
        } else {
            // White ribbed shell swelling out below the platform windows.
            b.sweep(
                Mat::PAINT,
                a,
                z,
                &[P(x, f + 1.16), P(x + s * 0.5, f + 0.5), P(x + s * 0.72, -0.4), P(x + s * 0.6, -1.35), P(x + s * 0.2, -1.7)],
                0xdfe1df,
                1.2,
                8.,
            );
            for d in js::upto(a + 1.5, z, 3.) {
                b.rod(Mat::PAINT, b.coord(d, x + s * 0.52, f + 0.5), b.coord(d, x + s * 0.74, -0.4), 0.03, 0xb9bdbb, 0.05);
            }
            let u = x + s * 0.24;
            b.sweep(Mat::BASE, a, z, &[P(u, -1.7), P(u, -10.4)], 0xcfc5b8, 2.4, 8.);
            for y in [-3., -4.4, -5.8, -7.2] {
                b.sweep(Mat::BASE, a, z, &[P(u + s * 0.012, y), P(u + s * 0.012, y + 0.05)], 0xa99f93, 2., 8.);
            }
            for d in js::upto(a + 9., z - 6., 15.) {
                if js::abs(d - st.d) > 14. {
                    b.box_(Mat::GLASS, d, u + s * 0.03, -4.1, 0.05, 1.2, 3.4, 0x2f4250);
                }
            }
        }
        if s != front {
            continue;
        }
        let at = st.d;
        let base = depth(at, o);
        // Dark glazed entrance under a flat canopy.
        let face = if nam { o - s * 4.95 } else { x + s * 0.27 };
        b.box_(Mat::GLASS, at, face, base + 1.55, 0.08, 3.1, if nam { 7.4 } else { 16. }, 0x26343c);
        for i in js::range_to(-3., 3.) {
            b.box_(Mat::STEEL, at + i * (if nam { 1.2 } else { 2.6 }), face + s * 0.06, base + 1.55, 0.07, 3.1, 0.08, 0xc6cbcd);
        }
        if !nam {
            b.box_(Mat::BASE, at, face + s * 1.7, base + 3.35, 3.5, 0.32, 19., 0xdedbd4);
        }
        if nam {
            b.face(labels.exterior, at, o + s * 0.05, 5.05, 6.8, 1.36, s * HALF, WHITE, 0.);
        } else {
            let u = x - s * 0.5;
            b.box_(Mat::STEEL, at, u - s * 0.09, 8.4, 0.1, 1.9, 8.2, 0x9aa3a8);
            for k in [-3., 0., 3.] {
                b.box_(Mat::STEEL, at + k, u - s * 0.2, 7., 0.1, 2.4, 0.1, 0x8d9498);
            }
            b.face(labels.exterior, at, u - s * 0.03, 8.4, 7.6, 1.52, s * HALF, WHITE, 0.);
        }
    }
}
