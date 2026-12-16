//! East platform, after LERK's 2018-09-16 view south at Hanyang (Commons).
use super::super::{LIT, REFLECT, STEEL, block, inscription, level, strip};
use super::{Mesh, Route, Stop};
use crate::Frame;

const SOFFIT: f32 = 2.96;
const WHITE: u32 = LIT | 0xfafaff;
const YELLOW: u32 = LIT | 0xffda17;
const INK: u32 = 0x231f25;
const SILVER: u32 = REFLECT | 0xc3c5cc;
const TROUGH: f32 = 3.43;

pub(super) fn ceiling(m: &mut Mesh, route: &Route, stop: &Stop) {
    // Rebase once: local right goes from the tiled wall to the doors,
    // forward is physical south, and heights are above the platform.
    let dir = route.dir as f32;
    let track = if route.dir == 1 { -3.86 } else { 0. };
    let sample = |d: f32| {
        let f = route.sample(stop.d + dir * d);
        Frame {
            p: f.at(track - dir * 5.95, 1.13, 0.),
            r: f.r * dir,
            f: f.f * dir,
            ..f
        }
    };

    // Eight 600 mm panels per service bay. Clip the grid at both ends of
    // the stairwell without shifting the lamp phase on the other side.
    // The exported slab opening is -3..7 along the running direction.
    let opening = (-3. * dir, 7. * dir);
    for i in -22..=22 {
        let panel_edge = |j: i32| (8 * i + j) as f32 * 0.6;
        let d = panel_edge(0);
        for (lo, hi) in [
            (-105., opening.0.min(opening.1)),
            (opening.0.max(opening.1), 105.),
        ] {
            let start = panel_edge(-4).max(lo);
            let end = panel_edge(4).min(hi);
            if start >= end {
                continue;
            }
            let a = sample(start);
            let b = sample(end);
            // Warm shadow at the masonry edge, cool bounce at the light trough.
            for (l, r, wall, door) in [
                (0., 1.04, 0xc8beaf, 0xece7db),
                (1.04, 2.24, 0xeee9df, 0xf5f2ef),
                (2.24, TROUGH - 0.15, 0xf5f2ef, 0xffffff),
                (TROUGH + 0.15, 4.18, 0xffffff, 0xe0e0e5),
            ] {
                m.tinted_quad(
                    [
                        a.at(l, SOFFIT, 0.),
                        b.at(l, SOFFIT, 0.),
                        b.at(r, SOFFIT, 0.),
                        a.at(r, SOFFIT, 0.),
                    ],
                    [wall, wall, door, door],
                );
            }
            for x in [0., 1.04, 2.24, 4.16] {
                level(m, a, b, x, x + 0.009, 2.955, 0x888585);
            }
            for j in -4..4 {
                let z = panel_edge(j);
                if z >= start && z + 0.009 <= end {
                    for (l, r) in [(0., TROUGH - 0.15), (TROUGH + 0.15, 4.18)] {
                        level(m, sample(z), sample(z + 0.009), l, r, 2.957, 0xb5b1ab);
                    }
                }
            }
            level(m, a, b, TROUGH - 0.15, TROUGH + 0.15, 3.005, 0xdbdce1);
            for x in [TROUGH - 0.15, TROUGH + 0.15] {
                strip(m, a, b, x, x, 2.95, 2.95, 0., 0.055, SILVER);
                level(m, a, b, x - 0.012, x + 0.012, 2.95, SILVER);
            }
            // The opal lens sits just below the lips, extending toward the vent.
            let lens_start = (d - 0.14).max(start);
            let lens_end = (d + 1.36).min(end);
            if lens_start < lens_end {
                block(
                    m,
                    sample((lens_start + lens_end) * 0.5),
                    [TROUGH, 2.974, 0.],
                    [0.284, 0.06, lens_end - lens_start],
                    WHITE,
                );
            }
            if d - 0.6 >= start && d + 0.6 <= end {
                return_grille(m, sample(d - 0.12));
                if i % 2 == 0 {
                    service_fittings(m, sample(d));
                }
            }
            if d + 1.5 <= end && d + 0.9 >= start {
                diffuser(m, sample(d + 1.05));
            }
            // One panel north of the bay joint, just beyond the round vent.
            let lamp = panel_edge(3);
            if i % 2 != 0 && lamp - 0.125 >= lo && lamp + 0.125 <= hi {
                let f = sample(lamp);
                block(m, f, [2.19, 2.938, 0.], [1.24, 0.044, 0.22], SILVER);
                block(m, f, [2.19, 2.902, 0.], [1.18, 0.028, 0.18], WHITE);
                block(m, f, [1.66, 2.9, 0.], [0.028, 0.038, 0.19], SILVER);
            }
        }
    }
    for d in [-53.5, -24.7, 24.7, 53.5] {
        let mut f = sample(d);
        f.p = f.at(-0.36, 0.25, 0.);
        exit_sign(m, f, d < 0.);
        emergency_exit(m, sample(d + d.signum() * 2.4));
    }
}

// White service cap and dark sensor one panel on.
fn service_fittings(m: &mut Mesh, f: Frame) {
    for (x, z, radius, tip, y, color) in [
        (1.55, -0.3, 0.098, 0.025, 2.84, 0xf2eee6),
        (1.68, 0.3, 0.066, 0.032, 2.9, 0x726d68),
    ] {
        let p = |i: i32, r, h| {
            let (s, c) = (std::f32::consts::TAU * i as f32 / 8.).sin_cos();
            f.at(x + c * r, h, z + s * r)
        };
        for i in 0..8 {
            m.quad(
                p(i, radius, SOFFIT),
                p(i + 1, radius, SOFFIT),
                p(i + 1, tip, y),
                p(i, tip, y),
                color,
            );
            m.quad(
                p(i, tip, y),
                p(i + 1, tip, y),
                p(i + 1, 0., y),
                p(i, 0., y),
                color,
            );
        }
    }
}

// Nested square louvres above the wall and a round supply cone just
// inboard of the light trough. Only the faces visible from below are needed.
fn return_grille(m: &mut Mesh, f: Frame) {
    let square = |m: &mut Mesh, r: f32, y, c| {
        let p = |x, z| f.at(0.72 + x, y, z);
        m.quad(p(-r, -r), p(-r, r), p(r, r), p(r, -r), c);
    };
    square(m, 0.3, 2.95, 0xb2b0aa);
    for i in 0..5 {
        let r = 0.28 - i as f32 * 0.045;
        let y = 2.945 - i as f32 * 0.008;
        square(m, r, y, 0x747172);
        square(m, r - 0.018, y - 0.004, 0xaaa8a5);
    }
    square(m, 0.075, 2.902, 0x413f42);
}

fn diffuser(m: &mut Mesh, f: Frame) {
    let p = |i: i32, r, y| {
        let (s, c) = (std::f32::consts::TAU * i as f32 / 16.).sin_cos();
        f.at(2.96 + c * r, y, s * r)
    };
    block(m, f, [2.96, 2.95, 0.], [0.6, 0.02, 0.6], 0xf1efec);
    for i in 0..16 {
        for (outer, inner, y, z, color) in [
            (0.283, 0.246, 2.94, 2.913, REFLECT | STEEL),
            (0.246, 0.193, 2.913, 2.936, 0x45424a),
            (0.193, 0.147, 2.936, 2.895, 0xbababe),
            (0.147, 0.105, 2.895, 2.924, 0x514f55),
            (0.105, 0., 2.924, 2.88, 0xb4b2ad),
        ] {
            m.quad(
                p(i, outer, y),
                p(i + 1, outer, y),
                p(i + 1, inner, z),
                p(i, inner, z),
                color,
            );
        }
    }
}

// Independently suspended in front of the bilingual board. The arrow and
// runner point to the wall on both faces, so they share local coordinates.
fn emergency_exit(m: &mut Mesh, f: Frame) {
    for x in [2.25, 2.53] {
        block(m, f, [x, 2.85, 0.], [0.016, 0.22, 0.016], STEEL);
    }
    block(m, f, [2.39, 2.7, 0.], [0.67, 0.088, 0.115], SILVER);
    block(m, f, [2.53, 2.51, 0.], [0.306, 0.302, 0.08], SILVER);
    for side in [-1_f32, 1.] {
        let p = |x, y, depth| f.at(2.53 + x, 2.51 + y, side * depth);
        m.quad(
            p(-0.14, -0.14, 0.044),
            p(0.14, -0.14, 0.044),
            p(0.14, 0.14, 0.044),
            p(-0.14, 0.14, 0.044),
            LIT | 0x00d7c5,
        );
        for (x, y, depth, radius, color) in [
            (0., 0.19, 0.06, 0.041, INK),
            (0., 0.19, 0.064, 0.034, LIT | 0xffb31a),
            (0.026, 0.057, 0.048, 0.019, WHITE),
        ] {
            let rim = |i: i32| {
                let (s, c) = (std::f32::consts::TAU * i as f32 / 12.).sin_cos();
                p(x + radius * c, y + radius * s, depth)
            };
            for i in (0..12).step_by(2) {
                m.quad(p(x, y, depth), rim(i), rim(i + 1), rim(i + 2), color);
            }
        }
        // Left arrow, door lintel and jambs, bent limbs and torso.
        for (x, y, u, v, width) in [
            (-0.118, 0., -0.038, 0., 0.024),
            (-0.118, 0., -0.078, 0.04, 0.018),
            (-0.118, 0., -0.078, -0.04, 0.018),
            (-0.013, 0.096, 0.114, 0.096, 0.015),
            (-0.006, 0.096, -0.006, 0.041, 0.015),
            (0.106, 0.096, 0.106, -0.047, 0.015),
            (0.036, 0.032, 0.058, -0.024, 0.035),
            (0.036, 0.026, -0.013, -0.006, 0.017),
            (0.036, 0.026, 0.078, 0.026, 0.016),
            (0.078, 0.026, 0.086, -0.009, 0.016),
            (0.058, -0.024, 0.019, -0.05, 0.022),
            (0.019, -0.05, 0.006, -0.1, 0.022),
            (0.058, -0.024, 0.077, -0.082, 0.022),
            (0.077, -0.082, 0.119, -0.082, 0.022),
        ] {
            let a = p(x, y, 0.048);
            let b = p(u, v, 0.048);
            let w = (b - a).normalize().cross(f.f) * (0.5 * width);
            m.quad(a - w, a + w, b + w, b - w, WHITE);
        }
    }
}

fn exit_sign(m: &mut Mesh, f: Frame, north: bool) {
    for x in [1.25, 3.03] {
        block(m, f, [x, 2.7, 0.], [0.024, 0.02, 0.024], STEEL);
    }
    block(m, f, [2.14, 2.54, 0.], [2.62, 0.31, 0.125], INK);
    for side in [1., -1.] {
        let right = f.r * side;
        let at = |x: f32, y: f32, depth: f32| f.at(2.14 + side * x, 2.54 + y, -side * depth);
        let panel = |m: &mut Mesh, x, y, w: f32, h: f32, color| {
            let p = at(x, y, 0.067);
            let u = right * (w * 0.5);
            let v = f.up * (h * 0.5);
            m.quad(p - u - v, p + u - v, p + u + v, p - u + v, color);
        };
        panel(m, 0.68, 0., 1.21, 0.265, YELLOW);
        inscription(
            m,
            "나가는 곳",
            at(0.57, 0.026, 0.073),
            right,
            f.up,
            0.94,
            0.185,
            INK,
        );
        inscription(
            m,
            "Exit",
            at(0.57, -0.09, 0.073),
            right,
            f.up,
            0.31,
            0.074,
            INK,
        );
        for (i, number) in ["1", "2", "3", "4"].iter().enumerate() {
            let x = -0.97 + i as f32 * 0.146;
            panel(m, x, 0., 0.124, 0.133, YELLOW);
            inscription(m, number, at(x, 0., 0.073), right, f.up, 0.11, 0.15, INK);
        }
        // Arrow towards the wall and the stairwell. Reverse the longitudinal
        // component on the opposite face, not the lettering.
        let forward = north == (side > 0.);
        let arrow = at(-1.17, 0., 0.07);
        let u = (right * -side + f.up * if forward { 1. } else { -1. }) * 0.071;
        let v = u.cross(f.f);
        let tip = arrow + u;
        for a in [arrow - u, arrow + v, arrow - v] {
            let w = (tip - a).normalize().cross(f.f) * 0.014;
            m.quad(a - w, a + w, tip + w, tip - w, WHITE);
        }
        // White restroom pictograms and the divided lift car.
        for x in [-0.322, -0.234] {
            panel(m, x, 0.082, 0.04, 0.04, WHITE);
            panel(m, x, 0.015, 0.057, 0.084, WHITE);
            for dx in [-0.016, 0.016] {
                panel(m, x + dx, -0.052, 0.021, 0.052, WHITE);
            }
        }
        for x in [-0.127, -0.066, -0.005] {
            panel(m, x, 0., 0.015, 0.135, WHITE);
        }
        for y in [-0.067, 0.067] {
            panel(m, -0.066, y, 0.135, 0.015, WHITE);
        }
        inscription(
            m,
            "화장실",
            at(-0.278, -0.105, 0.073),
            right,
            f.up,
            0.18,
            0.047,
            WHITE,
        );
        inscription(
            m,
            "승강기",
            at(-0.066, -0.105, 0.073),
            right,
            f.up,
            0.16,
            0.047,
            WHITE,
        );
    }
}
