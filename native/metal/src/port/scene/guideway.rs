//! `src/scene/guideway.ts`.
use super::geometry::{Batch, P, P3, ProfilePoint, Sweep};
use super::turnout::Axis;
use super::way::gap_at;
use crate::js;
use crate::material::Mat;

/// `for (let d = Math.ceil(a / step) * step; d < z; d += step)`.
pub(super) fn marks(a: f64, z: f64, step: f64) -> impl Iterator<Item = f64> {
    std::iter::successors(Some((a / step).ceil() * step), move |d| Some(d + step)).take_while(move |d| *d < z)
}

// Rubber-tyred U Line and K-AGT. Dimensions approximate the two cab
// recordings. Both guide faces coincide with the horizontal tyre envelope.
pub fn tyre_guide(b: &Batch, a: f64, z: f64, axis: Axis) {
    let val = b.course.line.train.code == "Kj";
    let strip = |material: Mat, profile: &[ProfilePoint], color: u32| {
        b.sweep_with(material, a, z, &profile, color, 1.8, 1.25, Sweep { shift: Some(axis), banked: true, ..Sweep::default() })
    };
    strip(Mat::BED, &[P(-1.47, -0.49), P(-1.47, -0.283), P(1.47, -0.283), P(1.47, -0.49)], 0x585756);
    if !val {
        strip(Mat::CEMENT, &[P(-0.56, -0.27), P(-0.56, -0.126), P(0.56, -0.126), P(0.56, -0.27)], 0x97948c);
    }
    for s in [-1., 1.] {
        let x = 0.83 * s;
        strip(
            if val { Mat::STEEL } else { Mat::CEMENT },
            &[
                P3(x - 0.232, -0.256, 0.3),
                P(x - 0.232, -0.019),
                P(x - 0.218, 0.),
                P(x + 0.218, 0.),
                P(x + 0.232, -0.019),
                P3(x + 0.232, -0.256, 0.3),
            ],
            if val { 0xa5a39c } else { 0xc9c5bf },
        );
        strip(
            Mat::GRIME,
            &[P3(x - 0.165, 0.002, 0.85), P3(x - 0.109, 0.002, 0.55), P3(x + 0.08, 0.002, 0.59), P3(x + 0.165, 0.002, 0.92)],
            if val { 0xafaca0 } else { 0x898783 },
        );
        let (q, r) = (1.22 * s, 1.36 * s);
        strip(
            Mat::STEEL,
            &[
                P(q, 0.127),
                P(q, 0.338),
                P(r, 0.338),
                P(r, 0.307),
                P(q + s * 0.081, 0.307),
                P(q + s * 0.081, 0.156),
                P(r, 0.156),
                P(r, 0.127),
            ],
            0x8a8a89,
        );
        strip(Mat::CHROME, &[P(q - s * 0.002, 0.18), P(q - s * 0.002, 0.28)], 0xb7b6ae);
        strip(Mat::RUBBER, &[P(q, -0.017), P(q, 0.072), P(r, 0.072), P(r, -0.017)], 0x413935);
        strip(Mat::STEEL, &[P(q - 0.003 * s, 0.033), P(q - 0.003 * s, 0.066)], 0xa3a19e);
        if val {
            strip(Mat::BASE, &[P(0.42 * s, -0.21), P(0.42 * s, -0.099), P(0.5 * s, -0.099), P(0.5 * s, -0.21)], 0x847f72);
            strip(Mat::STEEL, &[P(0.4 * s, -0.1), P(0.4 * s, -0.068), P(0.53 * s, -0.068), P(0.53 * s, -0.1)], 0xababab);
        }
        for d in marks(a, z, 1.5) {
            let roll = b.frame(d).roll * b.course.layout_sign(d);
            b.box_r(Mat::BASE, d, axis(d) + r, -0.004 + r * roll, 0.103, 0.596, 0.128, 0x5b5854, 0., 0., roll);
            b.box_r(Mat::STEEL, d, axis(d) + x, -0.22 + x * roll, 0.832, 0.108, 0.159, 0x716d63, 0., 0., roll);
        }
    }
}

pub fn linear_motor(b: &Batch, a: f64, z: f64, axis: Axis) {
    b.sweep_with(
        Mat::BASE,
        a,
        z,
        &[P(-0.234, -0.169), P(-0.234, -0.068), P(0.234, -0.068), P(0.234, -0.169)],
        0x4c4542,
        1.,
        1.5,
        Sweep { shift: Some(axis), banked: true, ..Sweep::default() },
    );
    b.sweep_with(
        Mat::STEEL,
        a,
        z,
        &[P(-0.24, -0.072), P(-0.24, -0.036), P(0.24, -0.036), P(0.24, -0.072)],
        0xd2cfc9,
        0.8,
        1.5,
        Sweep { shift: Some(axis), banked: true, ..Sweep::default() },
    );
    for d in marks(a, z, 3.) {
        let roll = b.frame(d).roll * b.course.layout_sign(d);
        b.box_r(Mat::RUBBER, d, axis(d), -0.033, 0.48, 0.007, 0.019, 0x474039, 0., 0., roll);
        for x in [-0.19, 0.19] {
            b.box_r(Mat::BASE, d + 0.09, axis(d) + x, -0.031 + x * roll, 0.023, 0.012, 0.028, 0x726d5d, 0., 0., roll);
        }
    }
}

// EverLine deck. A pale slab carries the rails on separate concrete seats.
// The raised cable walkway between the tracks has yellow edge lines.
// Widths follow the front views at Eojeong and Dunjeon and are estimates.
pub fn guideway_deck(b: &Batch, a: f64, z: f64, axis: Axis, second: bool) {
    let slab = [P3(-1.77, -0.3, 0.72), P(-1.2, -0.29), P(0., -0.29), P(1.2, -0.29), P3(1.77, -0.3, 0.72)];
    b.sweep_with(Mat::CEMENT, a, z, &slab, 0xe2ddd2, 2.4, 2.5, Sweep { shift: Some(axis), ..Sweep::default() });
    if second {
        return;
    }
    let mid = |d: f64| gap_at(&b.course, d) / 2.;
    let walkway = [P3(-0.36, -0.31, 0.6), P(-0.36, 0.09), P(0.36, 0.09), P3(0.36, -0.31, 0.6)];
    b.sweep_with(Mat::CEMENT, a, z, &walkway, 0xdcd6c6, 2., 2.5, Sweep { shift: Some(&mid), ..Sweep::default() });
    for s in [-1., 1.] {
        let line = [P(s * 0.3 - 0.025, 0.094), P(s * 0.3 + 0.025, 0.094)];
        b.sweep_with(Mat::PAINT, a, z, &line, 0xd8b63c, 1., 2.5, Sweep { shift: Some(&mid), ..Sweep::default() });
    }
}
pub fn plinth(b: &Batch, d: f64, x: f64, g: f64, roll: f64, detail: bool) {
    for s in [-1., 1.] {
        let y = s * g * js::sin(roll);
        b.box_r(Mat::CEMENT, d, x + s * g, y - 0.225, 0.44, 0.13, 0.36, 0xb9b4a8, 0., 0., roll);
        b.box_r(Mat::STEEL, d, x + s * g, y - 0.15, 0.3, 0.02, 0.17, 0x54473d, 0., 0., roll);
        if detail {
            for k in [-1., 1.] {
                b.box_r(Mat::BASE, d, x + s * g + k * 0.092, y - 0.122, 0.05, 0.044, 0.075, 0x594336, 0., 0.14, roll);
            }
        }
    }
}
