//! src/scene/stations/hoegi-stair.ts
//!
//! Covered stairs of Hoegi beside both long walls (#3707, #25645, #28508,
//! #25646). They go down to the right of somebody who faces the building, under
//! folded sheets on a glazed side, and end below an arched hood. Lengths are
//! estimates from the photographs.
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK, mat};
use crate::scene::geometry::{Batch, P, Sweep, WHITE};

const OUTER: f64 = 4.5;
const INNER: f64 = 0.25;
const LOW: f64 = -1.7;
/// 둥근 덮개는 계단 발치보다 이만큼 앞에서 시작한다.
const HOOD: f64 = 2.6;
const BROWN: u32 = 0x8d857b;
const PALE: u32 = 0xd3d5d1;
const GLASS: u32 = 0x587d88;
/// `top` is where the stairs leave the hall, `x` the wall and s the street.
#[allow(clippy::too_many_arguments)]
pub fn hoegi_stair(b: &Batch, top: f64, x: f64, s: f64, high: f64, axis: &dyn Fn(f64) -> f64, band: Option<Mat>) {
    // Right of the viewer is forward on the right side and back on the left.
    let way = s;
    let flights = 3.;
    let steps = 19.;
    let rise = (high - LOW) / flights / steps;
    let go = 0.3;
    let rest = 1.5;
    let at = |t: f64, u: f64, y: f64| b.coord(top + way * t, axis(top + way * t) + x + s * u, y);
    let mut nodes = vec![[-1.2, high], [0., high]];
    for k in js::range(0., flights) {
        let [t, y] = nodes[nodes.len() - 1];
        for i in js::range(0., steps) {
            let d = top + way * (t + (i + 0.5) * go);
            b.box_(
                Mat::GRANITE,
                d,
                axis(d) + x + s * (INNER + OUTER) / 2.,
                y - (i + 0.5) * rise - 0.1,
                OUTER - INNER - 0.2,
                rise + 0.2,
                go + 0.02,
                0xaaa8a1,
            );
        }
        nodes.push([t + steps * go, y - steps * rise]);
        if k < flights - 1. {
            nodes.push([t + steps * go + rest, y - steps * rise]);
        }
    }
    for k in 1..nodes.len() {
        let [p, h] = nodes[k - 1];
        let [q, g] = nodes[k];
        let n = js::max(1., js::round((q - p) / 1.45));
        let last = k == nodes.len() - 1;
        // 계단 지붕과 유리는 둥근 덮개가 시작하는 데서 끝나고, 덮개 밑은 트여 있다(28508, 19864).
        let (e, m) = if last && !WEB_LOOK { (q - HOOD, h + (g - h) * (q - HOOD - p) / (q - p)) } else { (q, g) };
        // Panels run from the street up to the sill of the glazed side.
        b.quad(mat("front-panel"), at(p, OUTER, LOW), at(q, OUTER, LOW), at(q, OUTER, g + 0.8), at(p, OUTER, h + 0.8), PALE, 2.4);
        b.quad(Mat::STEEL, at(p, OUTER, h + 0.8), at(e, OUTER, m + 0.8), at(e, OUTER, m + 2.5), at(p, OUTER, h + 2.5), GLASS, 1.);
        for j in js::range_to(0., n) {
            let t = p + (q - p) * j / n;
            let y = h + (g - h) * j / n;
            // 덮개 밑에서는 손잡이까지만 선다.
            let tall = if t > e + 0.01 { 1.35 } else { 2.5 };
            b.rod(Mat::STEEL, at(t, OUTER + 0.03, y + 0.8), at(t, OUTER + 0.03, y + tall), 0.045, 0xcfd4d3, 0.);
        }
        b.rod(Mat::STEEL, at(p, OUTER + 0.03, h + 1.35), at(q, OUTER + 0.03, g + 1.35), 0.04, 0xcfd4d3, 0.);
        if q - p < 2. {
            b.quad(Mat::GRANITE, at(p, INNER, h), at(q, INNER, g), at(q, OUTER, g), at(p, OUTER, h), 0xaaa8a1, 2.4);
        }
        // Folded roof with a deep edge towards the street.
        let u = OUTER + 0.55;
        b.quad(Mat::BASE, at(p, INNER - 0.2, h + 2.95), at(e, INNER - 0.2, m + 2.95), at(e, u, m + 2.95), at(p, u, h + 2.95), BROWN, 1.);
        b.quad(Mat::BASE, at(p, INNER - 0.2, h + 2.5), at(e, INNER - 0.2, m + 2.5), at(e, u, m + 2.5), at(p, u, h + 2.5), 0xc9c8c2, 1.);
        b.quad(Mat::BASE, at(p, u, h + 2.45), at(e, u, m + 2.45), at(e, u, m + 2.98), at(p, u, h + 2.98), 0x7c746b, 1.);
        if !last && q - p > 2. {
            b.box_(
                Mat::LAMP,
                top + way * (p + q) / 2.,
                axis(top + way * (p + q) / 2.) + x + s * 2.4,
                (h + g) / 2. + 2.44,
                1.1,
                0.05,
                0.14,
                0xeef2f4,
            );
        }
    }
    // Upper end, closed against the wall.
    let [e, y] = nodes[0];
    b.quad(mat("front-panel"), at(e, INNER, LOW), at(e, OUTER, LOW), at(e, OUTER, y + 2.95), at(e, INNER, y + 2.95), PALE, 2.4);
    // Arched hood, whose curve faces the street.
    let foot = nodes[nodes.len() - 1][0];
    let a = foot - HOOD;
    let z = foot + 4.8;
    let n = 10.;
    let far = OUTER + 1.3;
    // 계단 지붕의 밑면보다 낮추지 않는다. 내려오는 사람의 머리에 걸리지 않고, 지붕이 내려와 만난 데서 덮개가
    // 다시 둥글게 솟는 모양이 된다(28508, 19864).
    let soffit = |t: f64| if WEB_LOOK { f64::NEG_INFINITY } else { LOW + js::max(0., foot - t) / go * rise + 2.5 };
    let arc = |i: f64| {
        let t = a + (z - a) * i / n;
        [t, js::max(LOW + 2.75 + 1.35 * js::sin(PI * (0.12 + 0.88 * i / n)), soffit(t))]
    };
    for i in js::range(0., n) {
        let [p, h] = arc(i);
        let [q, g] = arc(i + 1.);
        b.quad(Mat::BASE, at(p, INNER - 0.2, h + 0.5), at(q, INNER - 0.2, g + 0.5), at(q, far, g + 0.5), at(p, far, h + 0.5), BROWN, 1.);
        b.quad(Mat::BASE, at(p, INNER - 0.2, h), at(q, INNER - 0.2, g), at(q, far, g), at(p, far, h), 0xc9c8c2, 1.);
        b.quad(Mat::BASE, at(p, far, h - 0.05), at(q, far, g - 0.05), at(q, far, g + 0.55), at(p, far, h + 0.55), 0x7c746b, 1.);
    }
    let [end, tip] = arc(n);
    b.quad(
        Mat::BASE,
        at(end, INNER - 0.2, tip - 0.05),
        at(end, far, tip - 0.05),
        at(end, far, tip + 0.55),
        at(end, INNER - 0.2, tip + 0.55),
        0x7c746b,
        1.,
    );
    for [t, u] in [[a + 0.5, OUTER + 0.7], [z - 0.8, OUTER + 0.7], [z - 0.8, INNER + 0.5]] {
        let h = arc(js::round((t - a) / (z - a) * n))[1];
        b.box_(Mat::STEEL, top + way * t, axis(top + way * t) + x + s * u, (LOW + h) / 2., 0.3, h - LOW, 0.3, 0xa7a8a4);
    }
    b.box_(Mat::LAMP, top + way * (foot + 1.6), axis(top + way * (foot + 1.6)) + x + s * 2.4, LOW + 3.88, 1.4, 0.05, 0.2, 0xeef2f4);
    let Some(band) = band else { return };
    // Blue name band over the way in, which faces along the wall.
    let d = top + way * (foot + 0.5);
    let q = axis(d) + x + s * (INNER + OUTER) / 2.;
    b.box_(Mat::PAINT, d, q, LOW + 2.62, 4., 0.5, 0.1, 0x234f9c);
    b.face(band, d + way * 0.06, q, LOW + 2.62, 3.9, 0.455, if way > 0. { PI } else { 0. }, WHITE, 0.);
}
/// Stone piers and a low wall below the south side, which is open to the
/// tracks (#3707, #25646).
pub fn hoegi_piers(b: &Batch, a: f64, z: f64, x: f64, s: f64, axis: &dyn Fn(f64) -> f64, skip: [f64; 2]) {
    let n = js::round((z - a) / 8.6);
    let top = 6.46;
    b.sweep_with(
        mat("front-panel"),
        a,
        z,
        &[P(x + s * 0.12, LOW), P(x + s * 0.12, LOW + 2.2)],
        PALE,
        2.4,
        8.,
        Sweep { shift: Some(axis), ..Default::default() },
    );
    for i in js::range_to(0., n) {
        let d = a + 0.9 + (z - a - 1.8) * i / n;
        if d > skip[0] && d < skip[1] {
            continue;
        }
        b.box_(mat("front-panel"), d, axis(d) + x + s * 0.45, (LOW + top) / 2., 1.1, top - LOW, 1.7, 0xc6c5bd);
    }
}
