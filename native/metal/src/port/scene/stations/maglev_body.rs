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
    let &Form { from, to, base, rise, dome, half } = form;
    let mid = (from + to) / 2.;
    let length = to - from;
    let edge = |t: f64| f + base + rise * (1. - js::pow(js::min(1., js::abs(half(t) / 12.)), 2.));
    // Weather skin, soffit and the rounded rim between them.
    let rows = if code == "104" { 2. } else { 22. };
    let over = if code == "102" {
        3.4
    } else if code == "106" {
        3.6
    } else {
        3.8
    };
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
    for i in js::range(0., rows) {
        for j in js::range(0., cols) {
            panel(
                s,
                Mat::BASE,
                at(i, j, 0.34),
                at(i, j + 1., 0.34),
                at(i + 1., j + 1., 0.34),
                at(i + 1., j, 0.34),
                if code == "105" { 0xd7dad9 } else { 0xb9c0c5 },
            );
            panel(s, Mat::PAINT, at(i, j, 0.), at(i + 1., j, 0.), at(i + 1., j + 1., 0.), at(i, j + 1., 0.), lining);
        }
        for j in [0., cols] {
            panel(s, Mat::PAINT, at(i, j, -0.02), at(i + 1., j, -0.02), at(i + 1., j, 0.36), at(i, j, 0.36), 0xdfe2e2);
        }
    }
    for i in [0., rows] {
        for j in js::range(0., cols) {
            panel(s, Mat::PAINT, at(i, j, -0.02), at(i, j + 1., -0.02), at(i, j + 1., 0.36), at(i, j, 0.36), 0xdfe2e2);
        }
    }
    // Glazed ridge seen from outside: a ring at the car park, an oval elsewhere.
    if dome || code == "102" {
        let r = if code == "102" { 6.2 } else { 3.8 };
        let l = if code == "102" { 17. } else { 12. };
        let m = 16.;
        for i in js::range(0., m) {
            let u = i / m * PI * 2.;
            let v = (i + 1.) / m * PI * 2.;
            let rim = |e: f64, k: f64| [l * k * js::cos(e), q(1., r * k * js::sin(e)), f + base + rise + (if k < 1. { 1.05 } else { 0.2 })];
            panel(s, Mat::GLASS, rim(u, 1.), rim(v, 1.), rim(v, 0.72), rim(u, 0.72), 0x67a9d6);
            bar(s, rim(u, 1.), rim(u, 0.72), 0.05, 0xdfe3e4);
            panel(
                s,
                Mat::GLASS,
                rim(u, 0.72),
                rim(v, 0.72),
                [0., q(1., 0.), f + base + rise + 1.3],
                [0., q(1., 0.), f + base + rise + 1.3],
                0x67a9d6,
            );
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
            for j in js::range_to(0., n) {
                mass(s, Mat::PAINT, t + e * 0.03, o + (i - o) * j / n, (f + 0.3 + f + base) / 2., 0.09, base - 0.3, 0.1, 0xe4e6e4);
            }
            for y in [f + 0.3, f + 1.8, f + 3.3] {
                mass(s, Mat::PAINT, t + e * 0.03, (o + i) / 2., y, js::abs(i - o), 0.08, 0.1, 0xe4e6e4);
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
