//! src/scene/stations/maglev-body.ts
use super::arex_hall_parts::{bar, ground, mass, panel, spot};
use super::arex_parts::{Shed, across, along};
use super::maglev::Form;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::*;
use crate::scene::nine_signs::SignKey;

// The concourse hangs below the platforms on a few broad piers. Both sides
// are built alike, so the plan needs no mirroring for the return course.
const PANEL_PALE: u32 = 0xe6e8e7;
const BLUE: u32 = 0x3f86bd;
const UNDER: f64 = -3.2;
// Only the brown light from the ground reaches the soffit, as in arex-parts.
const LINING: u32 = 0xb9ccdc;
const SOFFIT: u32 = 0x8d8478;
pub fn maglev_body(s: &Shed, form: &Form) {
    let &Shed { b, gap, st, labels, f, .. } = s;
    let lining = tint(LINING, 2.6);
    let c = gap / 2.;
    let code = &*st.stop.code;
    let dir = b.course.dir;
    let w = js::max_of(s.aprons.iter().map(|p| p.right)) - c;
    // Lateral offsets here are symmetrical, so q is measured from the middle.
    let q = |k: f64, x: f64| {
        if dir > 0. { c + k * x } else { s.gap - (c + k * x) }
    };
    let &Form { from, to, base, rise, dome, half, rim, .. } = form;
    let mid = (from + to) / 2.;
    let length = to - from;
    let edge = |t: f64| f + base + rise * (1. - js::pow(js::min(1., js::abs(half(t) / 12.)), 2.));
    if code == "102" {
        disc(s, form);
    } else {
        // Weather skin, soffit and the rounded rim between them.
        let rows = if code == "104" { 2. } else { 22. };
        let over = if code == "106" { 3.6 } else { 3.8 };
        let a = from - over;
        let z = to + over;
        let cols = 10.;
        let height = |t: f64, u: f64| {
            let x = half(t) * u;
            f + base + rise * (1. - js::pow(js::min(1., js::abs(x / 12.)), 2.))
        };
        let at = |i: f64, j: f64, y: f64| {
            let t = a + (z - a) * i / rows;
            let u = -1. + 2. * j / cols;
            [t, q(1., half(t) * u), height(t, u) + y]
        };
        // The deck over the platforms is darker than the eaves outside.
        let deck = |i: f64, j: f64| {
            let t = a + (z - a) * (i + 0.5) / rows;
            let x = half(t) * js::abs(-1. + (2. * j + 1.) / cols);
            match code {
                "104" => lining,
                _ if !(t > from && t < to && x < w) => lining,
                "105" => tint(0x9da39f, 1.7),
                _ => tint(SOFFIT, 1.7),
            }
        };
        let skin = if code == "105" { 0xd7dad9 } else { 0xb9c0c5 };
        for i in js::range(0., rows) {
            for j in js::range(0., cols) {
                let top = rim - 0.02;
                panel(s, Mat::BASE, at(i, j, top), at(i, j + 1., top), at(i + 1., j + 1., top), at(i + 1., j, top), skin);
                panel(s, Mat::PAINT, at(i, j, 0.), at(i + 1., j, 0.), at(i + 1., j + 1., 0.), at(i, j + 1., 0.), deck(i, j));
            }
            for j in [0., cols] {
                panel(s, Mat::PAINT, at(i, j, -0.02), at(i + 1., j, -0.02), at(i + 1., j, rim), at(i, j, rim), 0xdfe2e2);
            }
        }
        for i in [0., rows] {
            for j in js::range(0., cols) {
                panel(s, Mat::PAINT, at(i, j, -0.02), at(i, j + 1., -0.02), at(i, j + 1., rim), at(i, j, rim), 0xdfe2e2);
            }
        }
        // Glazed oval ridge of Paradise City and Water Park seen from outside.
        if dome {
            let (r, l, m) = (3.8, 12., 16.);
            for i in js::range(0., m) {
                let u = i / m * PI * 2.;
                let v = (i + 1.) / m * PI * 2.;
                let ring = |e: f64, k: f64| [l * k * js::cos(e), q(1., r * k * js::sin(e)), f + base + rise + (if k < 1. { 1.05 } else { 0.2 })];
                let peak = [0., q(1., 0.), f + base + rise + 1.3];
                panel(s, Mat::GLASS, ring(u, 1.), ring(v, 1.), ring(v, 0.72), ring(u, 0.72), 0x67a9d6);
                bar(s, ring(u, 1.), ring(u, 0.72), 0.05, 0xdfe3e4);
                panel(s, Mat::GLASS, ring(u, 0.72), ring(v, 0.72), peak, peak, 0x67a9d6);
            }
        }
    }
    for k in [-1., 1.] {
        let x = |o: f64| q(k, w + o);
        // White cladding with its joints, and the glazed flight behind it.
        panel(s, Mat::BASE, [from, x(0.04), UNDER], [to, x(0.04), UNDER], [to, x(0.04), -0.4], [from, x(0.04), -0.4], PANEL_PALE);
        for t in js::upto(from + 2.4, to, 2.4) {
            mass(s, Mat::STEEL, t, x(0.05), (UNDER - 0.4) / 2., 0.015, -0.4 - UNDER, 0.03, 0xa9afb1);
        }
        for y in [-2.3, -1.35] {
            mass(s, Mat::STEEL, mid, x(0.05), y, 0.015, 0.03, length, 0xa9afb1);
        }
        let p = from + length * 0.32;
        let r = p + 7.2;
        let band = [
            [p - 5., x(0.09), UNDER + 0.35],
            [p, x(0.09), UNDER + 0.35],
            [r, x(0.09), 0.6],
            [r, x(0.09), f + 0.3],
            [r - 3.4, x(0.09), f + 0.3],
            [p - 5., x(0.09), -1.3],
        ];
        panel(s, Mat::BASE, band[0], band[1], band[4], band[5], BLUE);
        panel(s, Mat::BASE, band[1], band[2], band[3], band[4], BLUE);
        for (i, &v) in band.iter().enumerate() {
            bar(s, v, band[(i + 1) % band.len()], 0.05, 0xf0f2f2);
        }
        for e in [0.33, 0.66] {
            bar(s, [p - 5. + (5. + 7.2) * e * 0.4, x(0.1), UNDER + 0.4], [r - 3.4 * (1. - e) - 1., x(0.1), f + 0.28], 0.03, 0xf0f2f2);
        }
        // Blue panes scattered over the cladding, with the name above them.
        if code == "103" || code == "104" {
            for i in (0..9).map(f64::from) {
                mass(
                    s,
                    Mat::PAINT,
                    r + 2.4 + i * 7. % 5. * 2.4,
                    x(0.06),
                    UNDER + 0.43 + i * 5. % 3. * 0.95,
                    0.03,
                    0.86,
                    2.2,
                    if i % 2. != 0. { 0x9cc6df } else { 0xb9cbd8 },
                );
            }
        }
        b.face(labels.exterior, along(s, r + 7.), c + k * (w + 0.1), -1.15, 6.4, 1.28, k * HALF, WHITE, 0.);
        // Giant V braces run from the piers to the eaves at Water Park.
        if code == "105" {
            for e in [-1., 1.] {
                for o in [0., 0.42] {
                    let foot = spot(s, [mid + e * 1.2, x(0.6 + o * 0.2), UNDER - 1.2]);
                    let head = spot(s, [mid + e * 13., x(1.9 + o * 0.2), edge(mid + e * 13.) - 0.05]);
                    b.rod(Mat::BASE, foot, head, 0.36, 0xdadddd, 0.);
                }
            }
        }
        street(s, &x, p - 6.5, labels.entrance);
    }
    // End walls of the glazed stair rooms, clear of the running lines.
    for [t, e] in [[from, -1.], [to, 1.]] {
        for k in [-1., 1.] {
            let o = q(k, w);
            let i = q(k, c + 2.35);
            let n = 4.;
            panel(s, Mat::BASE, [t, o, UNDER], [t, i, UNDER], [t, i, f + 0.3], [t, o, f + 0.3], PANEL_PALE);
            panel(s, Mat::GLASS, [t, o, f + 0.3], [t, i, f + 0.3], [t, i, f + base], [t, o, f + base], 0x4f93c4);
            // The panes are a deep blue: photos 55573 and 8822. More sheets of the
            // same thin glass, as one of them hardly tints what lies behind.
            for l in [0.02, 0.04, 0.06, 0.08, 0.1] {
                let t = t - e * l;
                panel(s, Mat::GLASS, [t, o, f + 0.3], [t, i, f + 0.3], [t, i, f + base], [t, o, f + base], 0x154a8c);
            }
            for j in js::range_to(0., n) {
                mass(s, Mat::PAINT, t + e * 0.03, o + (i - o) * j / n, (f + 0.3 + f + base) / 2., 0.09, base - 0.3, 0.1, 0xe4e6e4);
            }
            for y in [f + 0.3, f + 1.8, f + 3.3] {
                mass(s, Mat::PAINT, t + e * 0.03, (o + i) / 2., y, js::abs(i - o), 0.08, 0.1, 0xe4e6e4);
            }
            // Joints of the tiles below the glass: photo 8822.
            for y in js::upto(UNDER + 0.9, f, 0.9) {
                mass(s, Mat::STEEL, t + e * 0.02, (o + i) / 2., y, js::abs(i - o), 0.025, 0.02, 0xa9afb1);
            }
            for j in js::range(1., 6.) {
                mass(s, Mat::STEEL, t + e * 0.02, o + (i - o) * j / 6., (UNDER + f + 0.3) / 2., 0.025, f + 0.3 - UNDER, 0.02, 0xa9afb1);
            }
            // Room floor between the platform end and this wall.
            let end = if e < 0. { -18.6 } else { 18.6 };
            mass(s, Mat::CEMENT, (t + end) / 2., (o + i) / 2., f - 0.2, js::abs(o - i), 0.36, js::abs(t - end), 0xa7a9a7);
        }
    }
    panel(s, Mat::CEMENT, [from, q(-1., w), UNDER], [from, q(1., w), UNDER], [to, q(1., w), UNDER], [to, q(-1., w), UNDER], 0x9b9d9a);
    for t in js::upto(from + 5., to - 2., (length - 10.) / 3.) {
        for k in [-1., 1.] {
            let low = ground(s, t, q(k, w - 2.4)) - 1.;
            b.pole(Mat::BASE, along(s, t), c + k * (w - 2.4), (low + UNDER) / 2., 0.62, UNDER - low, 0xb3b4b0);
        }
    }
}

/// The covered steps down to the pavement under a blue name board.
fn street(s: &Shed, x: &dyn Fn(f64) -> f64, top: f64, sign: SignKey) {
    let &Shed { b, .. } = s;
    let low = ground(s, top - 7., x(1.6));
    let run = js::max(3., (UNDER - low) * 1.75);
    let n = js::max(2., js::round((UNDER - low) / 0.17));
    let h = |e: f64| UNDER + (low - UNDER) * e;
    let t = |e: f64| top - run * e;
    for i in js::range(0., n) {
        mass(s, Mat::CEMENT, t((i + 0.5) / n), x(1.6), h((i + 1.) / n) - 0.1, 2.5, 0.2, run / n + 0.02, 0xa9aba8);
    }
    for o in [0.3, 2.9] {
        panel(
            s,
            Mat::GLASS,
            [t(0.), x(o), h(0.) + 0.1],
            [t(1.), x(o), h(1.) + 0.1],
            [t(1.), x(o), h(1.) + 2.5],
            [t(0.), x(o), h(0.) + 2.5],
            0xa5cfc6,
        );
        for e in [0., 0.5, 1.] {
            bar(s, [t(e), x(o), h(e)], [t(e), x(o), h(e) + 2.6], 0.06, 0xe2e4e3);
        }
        bar(s, [t(0.), x(o), h(0.) + 2.6], [t(1.), x(o), h(1.) + 2.6], 0.07, 0xe2e4e3);
    }
    panel(
        s,
        Mat::BASE,
        [t(0.), x(0.1), h(0.) + 2.7],
        [t(1.12), x(0.1), h(1.12) + 2.7],
        [t(1.12), x(3.1), h(1.12) + 2.7],
        [t(0.), x(3.1), h(0.) + 2.7],
        0xe8eaea,
    );
    mass(s, Mat::PAINT, t(1.14), x(1.6), h(1.12) + 2.75, 3.4, 0.72, 0.24, 0x2f7fd0);
    let dir = b.course.dir;
    b.face(sign, along(s, t(1.14) - 0.14), across(s, x(1.6)), h(1.12) + 2.75, 3.2, 0.64, if dir > 0. { 0. } else { PI }, WHITE, 0.);
}

/// The roof at the car park: a flat oval disc with a thick rounded rim and a
/// band of blue glass rising from it to the flat top. Photos 55573 and 19373.
fn disc(s: &Shed, form: &Form) {
    let c = s.gap / 2.;
    let dir = s.b.course.dir;
    let low = s.f + form.base;
    let long = 29.;
    let m = 44.;
    let half = (form.half)(0.);
    let at = |i: f64, out: f64, y: f64| {
        let e = i / m * PI * 2.;
        let x = (half + out) * js::sin(e);
        [(long + out) * js::cos(e), if dir > 0. { c + x } else { s.gap - (c + x) }, low + y]
    };
    // The deck fills the walls below, as far as the disc reaches over them.
    let inner = |i: f64| {
        let e = i / m * PI * 2.;
        let u = long * js::cos(e);
        let v = half * js::sin(e);
        let k = js::min(js::min(0.97, 25. / js::max(0.01, js::abs(u))), 9.4 / js::max(0.01, js::abs(v)));
        [u * k, across(s, c + v * k), low]
    };
    const RIM: [(f64, f64, u32); 6] =
        [(-0.2, 0., 0xb4b8b9), (0.55, 0.3, 0xcfd3d4), (0.85, 0.85, 0xdfe2e2), (0.55, 1.35, 0xe4e7e7), (-0.5, 1.7, 0xd2d7d9), (-2.4, 1.9, 0)];
    let peak = [0., across(s, c), low + 3.25];
    let middle = [0., across(s, c), low];
    for i in js::range(0., m) {
        for pair in RIM.windows(2) {
            let ((u, y, color), (v, h, _)) = (pair[0], pair[1]);
            panel(s, Mat::BASE, at(i, u, y), at(i + 1., u, y), at(i + 1., v, h), at(i, v, h), color);
        }
        panel(s, Mat::BASE, at(i, -2.4, 1.9), at(i + 1., -2.4, 1.9), at(i + 1., -4.6, 3.1), at(i, -4.6, 3.1), 0x2b72b4);
        bar(s, at(i, -2.4, 1.93), at(i, -4.6, 3.13), 0.05, 0xe6eaeb);
        panel(s, Mat::BASE, at(i, -4.6, 3.1), at(i + 1., -4.6, 3.1), peak, peak, 0xc3c9cc);
        // Pale eaves, and the brown deck between the skylights over the platforms.
        panel(s, Mat::PAINT, at(i, -0.2, 0.), at(i + 1., -0.2, 0.), inner(i + 1.), inner(i), tint(LINING, 2.6));
        panel(s, Mat::PAINT, inner(i), inner(i + 1.), middle, middle, tint(SOFFIT, 1.7));
    }
    // The glazed rooms at the four corners stand out from under the disc.
    let w = js::max_of(s.aprons.iter().map(|p| p.right)) - c;
    for t in [form.from + 4., form.to - 4.] {
        for k in [-1., 1.] {
            mass(s, Mat::BASE, t, across(s, c + k * (w - 2.6)), low + 0.09, 5.4, 0.16, 8.2, 0xc9cdce);
        }
    }
}
