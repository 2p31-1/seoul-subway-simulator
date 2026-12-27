//! src/scene/stations/loop-rail.ts
use crate::course::Platform;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::{Batch, P};
use crate::scene::open_concrete;

/// Loops of the Gyeonggang Line without screen doors, for the platform in the
/// direction of travel (near) and the other one. Gonjiam has a railing on both
/// outer edges. The second platform there is assumed to match the photographed
/// one. Bubal has it on the Pangyo platform only, the Chungju trains use the
/// other loop. nuttari.net gonjiam and bubal, Commons 부발역 승강장.
/// Wolgot (7406, 33753), Incheon Nonhyeon (30131, 38998) and Namdong Induspark (35145) have it
/// on the Suin Line. One platform of each is seen, the other is assumed to match.
pub fn railed_loop(code: &str, st: &Platform, dir: f64, near: bool) -> bool {
    !WEB_LOOK && code == "Kd" && matches!(&*st.stop.code, "K260" | "K262" | "K264")
        || code == "Kh" && (&*st.stop.code == "K415" || &*st.stop.code == "K418" && near == (dir < 0.))
}
/// Stainless railing panels with a chained gap between them and a guiding line
/// behind. s points from the edge into the platform. Lengths are estimated from
/// photographs of Gonjiam.
pub fn loop_rail(b: &Batch, a: f64, z: f64, edge: f64, s: f64, floor: f64) {
    let x = edge + s * 0.32;
    let count = js::max(1., js::round((z - a - 0.6) / 5.2));
    let pitch = (z - a - 0.6) / count;
    let half = pitch / 2. - 0.4;
    let steel = 0xb9bcbc;
    for i in js::range(0., count) {
        let d = a + 0.3 + (i + 0.5) * pitch;
        for y in [0.16, 1.2] {
            b.box_(Mat::STEEL, d, x, floor + y, 0.045, 0.045, half * 2., steel);
        }
        for o in [-1., 1.] {
            b.box_(Mat::STEEL, d + o * half, x, floor + 0.6, 0.055, 1.2, 0.055, steel);
        }
        let bars = js::round(half * 2. / 0.15);
        for k in js::range(1., bars) {
            b.box_(Mat::STEEL, d - half + k * half * 2. / bars, x, floor + 0.68, 0.02, 1., 0.02, steel);
        }
        if i < count - 1. {
            for [p, q, u, v] in [[0., 0.4, 1.02, 0.86], [0.4, 0.8, 0.86, 1.02]] {
                b.rod(Mat::STEEL, b.coord(d + half + p, x, floor + u), b.coord(d + half + q, x, floor + v), 0.012, 0x6f7476, 0.);
            }
        }
    }
    b.sweep(open_concrete::tactile(b, Mat::BUMPS, true), a, z, &[P(edge + s * 0.72, floor + 0.0105), P(edge + s * 1.02, floor + 0.0105)], 0xe0c4e6, 0.304, 2.);
}
