//! K4 431, looking along the platform with the doors on the left:
//! https://commons.wikimedia.org/wiki/File:20250721_4호선_동작역_승강장.jpg
//! The exposed steel and services are visible; pitch, spacing and the
//! continuation behind the column line are estimates, not surveyed dimensions.
use super::{Frame, LIT, Mesh, block, circle_column, inscription};

const STEEL: u32 = 0x948b83;
const PIPE: u32 = 0x49464a;
const PIER: f32 = 3.37;

// Heights above rail. Keep the high, open lip over the screen doors.
fn height(t: f32) -> f32 {
    6.42 - 0.15 * t
}

/// One five-metre side-platform bay. `side` points away from the rails.
pub(super) fn bay(m: &mut Mesh, a: Frame, b: Frame, edge: f32, side: f32, post: bool, last: bool) {
    let x = |t: f32| edge + side * t;
    // Folded underside of the metal deck, with the ridges running down slope.
    let section = |u: f32, drop: f32, t: f32| {
        let y = height(t) - drop;
        a.at(x(t), y, 0.).lerp(b.at(x(t), y, 0.), u)
    };
    for i in 0..40 {
        let u = i as f32 / 40.;
        let v = (i + 1) as f32 / 40.;
        let (p, q) = if i % 2 == 0 { (0., 0.04) } else { (0.04, 0.) };
        m.quad(
            section(u, p, -0.4),
            section(u, p, 6.31),
            section(v, q, 6.31),
            section(v, q, -0.4),
            0x686561,
        );
    }
    let run = |m: &mut Mesh, t, y, w, h, color| {
        m.beam(a.at(x(t), y, 0.), b.at(x(t), y, 0.), w, h, color);
    };
    for t in [0., 1.55, PIER, 4.85, 6.18] {
        run(m, t, height(t) - 0.13, 0.14, 0.2, STEEL);
    }

    // Open fluorescent channel, parallel pipe and bundled dark conduits.
    run(m, 1.76, 5.38, 0.24, 0.1, 0xbeb9ae);
    for t in [1.69, 1.83] {
        run(m, t, 5.31, 0.045, 0.045, LIT | 0xfff9df);
    }
    run(m, 1.43, 5.38, 0.075, 0.075, PIPE);
    for t in [2.14, 2.21, 2.28, 2.35] {
        run(m, t, 5.38, 0.045, 0.05, 0x34383b);
    }
    // Second ladder tray above the passenger aisle, with separated cable runs.
    for t in [2.58, 3.04] {
        run(m, t, 5.24, 0.035, 0.11, 0x797875);
    }
    for t in [2.65, 2.72, 2.79, 2.86, 2.93] {
        run(m, t, 5.24, 0.052, 0.052, PIPE);
    }
    for i in 0..10 {
        let z = 0.25 + i as f32 * 0.5;
        block(m, a, [x(2.81), 5.2, z], [0.47, 0.035, 0.047], STEEL);
    }
    for z in [1.25, 3.75] {
        block(m, a, [x(2.22), 5.415, z], [1.76, 0.04, 0.055], STEEL);
        for t in [2.58, 3.04] {
            block(m, a, [x(t), 5.34, z], [0.035, 0.14, 0.035], PIPE);
        }
        for t in [1.4, 3.04] {
            let h = height(t) - 5.415;
            block(m, a, [x(t), 5.415 + h * 0.5, z], [0.024, h, 0.024], PIPE);
        }
    }
    if post {
        support(m, a, edge, side);
    }
    if last {
        support(m, b, edge, side);
    }
}

/// Replaces the generic hanging sign. Use station information rather than
/// freezing the photograph's clock and destination into both directions.
pub(super) fn display(m: &mut Mesh, f: Frame, x: f32) {
    let z = 1.64;
    for dx in [-0.94, 0.94] {
        block(m, f, [x + dx, 5.15, z], [0.065, 0.54, 0.065], PIPE);
    }
    block(m, f, [x, 5.44, z], [2.05, 0.065, 0.065], STEEL);
    block(m, f, [x, 5.79, z], [0.065, 0.7, 0.065], PIPE);
    block(m, f, [x, 4.92, z], [2.48, 0.08, 0.16], STEEL);
    block(m, f, [x, 4.33, z], [3.12, 1.12, 0.22], 0x202427);
    for side in [-1., 1.] {
        let right = f.r * side;
        let center = f.at(x, 4.33, z - side * 0.135);
        for (dx, color) in [(-0.745, 0x32393b), (0.745, 0x3b4952)] {
            block(
                m,
                f,
                [x + side * dx, 4.33, z - side * 0.115],
                [1.46, 0.99, 0.03],
                color,
            );
        }
        for (dx, dy, text, color) in [
            (-0.745, 0.18, "4호선", 0xffd483),
            (-0.745, -0.16, "431 동작", 0xffd483),
            (0.745, 0.18, "Dongjak", 0xc5e4ed),
            (0.745, -0.16, "9호선 환승", 0xe7e3ce),
        ] {
            let p = center + right * dx + f.up * dy;
            inscription(m, text, p, right, f.up, 1.23, 0.19, LIT | color);
        }
    }
}

fn support(m: &mut Mesh, f: Frame, edge: f32, side: f32) {
    // The white cylindrical jacket stops short of the narrower steel shaft.
    let x = edge + side * PIER;
    circle_column(m, f, x, 1.13, 0.46, 0.09, PIPE);
    circle_column(m, f, x, 1.22, 0.45, 2.12, 0xebe9e2);
    circle_column(m, f, x, 3.34, 0.17, height(PIER) - 3.34 - 0.6, STEEL);
    // Cap the exposed annulus (circle_column only builds the sides).
    let ring = |i: i32, r: f32| {
        let angle = i as f32 * std::f32::consts::TAU / 10.;
        f.at(x + r * angle.cos(), 3.34, r * angle.sin())
    };
    for i in 0..10 {
        m.quad(
            ring(i, 0.45),
            ring(i + 1, 0.45),
            ring(i + 1, 0.17),
            ring(i, 0.17),
            0xd4d1ca,
        );
    }
    // Separate flanges and recessed web on the sloping transverse girder.
    for (drop, width, depth) in [(0.24, 0.28, 0.04), (0.43, 0.06, 0.36), (0.62, 0.28, 0.04)] {
        let at = |t| f.at(edge + side * t, height(t) - drop, 0.);
        m.beam(at(-0.38), at(6.28), width, depth, STEEL);
    }
}
