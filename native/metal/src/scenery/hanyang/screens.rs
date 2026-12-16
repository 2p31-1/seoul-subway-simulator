//! Enclosed east and half-height west screens, after LERK's Commons photo
//! Seoul-metro-209-Hanyang-university-station-platform-20180916-095226.jpg.

use super::super::{LIT, REFLECT, STEEL, block, inscription, level, strip};
use super::{Mesh, Route, Stop};

pub(super) fn screens(m: &mut Mesh, route: &Route, stop: &Stop) {
    for inner in [false, true] {
        run(m, route, stop, inner, None);
    }
}

pub(super) fn leaves(m: &mut Mesh, route: &Route, stop: &Stop, opening: f32) {
    run(m, route, stop, route.dir == 1, Some(opening.clamp(0., 1.)));
}

// Local +z always points to the passenger's left when facing the track.
fn run(m: &mut Mesh, route: &Route, stop: &Stop, inner: bool, opening: Option<f32>) {
    let dir = if inner { -route.dir } else { route.dir } as f32;
    let rail = if dir > 0. { -3.86 } else { 0. };
    let x = |distance: f32| rail - dir * distance;
    let sample = |z: f32| route.sample(stop.d + z * dir);
    let white = 0xf5f7ff;
    let seal = 0x1c1a1b;
    let post = 0x302c34;
    let green = 0x51988a;
    let floor = 1.13;
    let lip = 2.10;

    // Forty pairs of leaves with an extra fixed bay beyond each cab.
    for bay in 0..42 {
        let d = -102.5 + 5. * bay as f32;
        let a = sample(d - 2.5);
        let b = sample(d + 2.5);
        let f = sample(super::door_position(route, bay));
        let point = |r, h: f32, z: f32| f.at(x(r), floor + h, dir * z);
        let panel = |m: &mut Mesh, r, h: f32, height, c| {
            strip(m, b, a, x(r), x(r), floor + h, floor + h, 0., height, c);
        };
        let part = |m: &mut Mesh, r, h: f32, z: f32, size, c| {
            block(m, f, [x(r), floor + h, z * dir], size, c);
        };
        let label = |m: &mut Mesh, r, h: f32, z: f32, w: f32, height: f32, c| {
            let p = |i: f32, j: f32| point(r, h + j * height, z + i * w);
            m.quad(p(-0.5, -0.5), p(0.5, -0.5), p(0.5, 0.5), p(-0.5, 0.5), c);
        };
        let disc = |m: &mut Mesh, r, h: f32, z: f32, radius: f32, c| {
            let p = |i: f32, j: f32| point(r, h + j * radius, z + i * radius);
            for (y, w, top, width) in [
                (-1., 0.414, -0.414, 1.),
                (-0.414, 1., 0.414, 1.),
                (0.414, 1., 1., 0.414),
            ] {
                m.quad(p(-w, y), p(w, y), p(width, top), p(-width, top), c);
            }
        };

        let fixed = bay == 0 || bay == 41;
        let glass = crate::mesh::PLATFORM_GLASS | 0xabc9c6;
        if !fixed && (opening.is_some() || rail < 0.) {
            // The active rail is drawn by the door pass. The opposite
            // platform uses identical closed leaves in the static mesh.
            for side in [-1., 1.] {
                let edge = side * opening.unwrap_or(0.);
                let leaf = edge + side * 0.5;
                let p = |z, h| point(1.705, h, z);
                m.quad(
                    p(leaf + 0.5, 0.11),
                    p(leaf - 0.5, 0.11),
                    p(leaf - 0.5, 2.1),
                    p(leaf + 0.5, 2.1),
                    glass,
                );
                part(m, 1.705, 0.06, leaf, [0.045, 0.12, 1.], REFLECT | STEEL);
                part(
                    m,
                    1.705,
                    1.05,
                    edge + side * 0.01,
                    [0.036, 2.1, 0.02],
                    0x312d36,
                );
                part(m, 1.705, 1.05, edge + side * 0.99, [0.036, 2.1, 0.02], post);
                for i in 0..12 {
                    let z = leaf + 0.42 - i as f32 * 0.046;
                    label(m, 1.709, 0.914, z, 0.038, 0.013, 0xc9c6c8);
                    label(m, 1.709, 0.895, z, 0.032, 0.011, 0xb2b1b6);
                }
                for z in [leaf - 0.19, leaf - 0.28] {
                    disc(m, 1.709, 0.91, z, 0.038, 0x9b3935);
                    disc(m, 1.713, 0.91, z, 0.029, white);
                    label(m, 1.717, 0.91, z, 0.017, 0.044, seal);
                    m.quad(
                        point(1.721, 0.94, z + 0.027),
                        point(1.721, 0.938, z + 0.015),
                        point(1.721, 0.88, z - 0.027),
                        point(1.721, 0.882, z - 0.015),
                        0x9b3935,
                    );
                }
                let z = leaf - 0.37;
                m.quad(
                    point(1.709, 0.87, z - 0.041),
                    point(1.709, 0.87, z + 0.041),
                    point(1.709, 0.95, z + 0.003),
                    point(1.709, 0.95, z - 0.003),
                    0xd5b633,
                );
                label(m, 1.713, 0.913, z, 0.009, 0.027, seal);
                label(m, 1.713, 0.888, z, 0.009, 0.009, seal);
            }
        }
        if opening.is_some() {
            continue;
        }
        // Fixed pockets stop at the guides. No opaque or transparent
        // geometry spans the opening below the stationary door gear.
        let pocket = |m: &mut Mesh, from: crate::Frame, to: crate::Frame| {
            for (r, height, h, c) in [
                (1.77, 0.11, 2.09, glass),
                (1.735, 0., 0.12, STEEL),
                (1.795, 0., 0.12, REFLECT | STEEL),
                (1.795, 0.12, 0.018, seal),
            ] {
                strip(
                    m,
                    to,
                    from,
                    x(r),
                    x(r),
                    floor + height,
                    floor + height,
                    0.,
                    h,
                    c,
                );
            }
            level(m, from, to, x(1.735), x(1.795), floor + 0.12, STEEL);
        };
        if fixed {
            pocket(m, a, b);
        } else {
            let centre = super::door_position(route, bay);
            pocket(m, a, sample(centre - 1.));
            pocket(m, sample(centre + 1.), b);
        }
        // The apron hangs below the 2.2 m door gear on the platform side.
        panel(m, 1.795, lip - 0.04, 0.04, seal);
        level(m, a, b, x(1.68), x(1.795), floor + 2.2, STEEL);
        panel(m, 1.795, lip, 2.2 - lip, STEEL);
        level(m, a, b, x(1.795), x(1.94), floor + lip, STEEL);
        panel(m, 1.68, 2.2, 0.76, STEEL);
        level(m, a, b, x(1.68), x(1.93), floor + 2.96, 0x74797c);
        if !inner {
            // Close the plenum above the low platform soffit on the rail face.
            panel(m, 1.69, 2.96, 6.57 - floor - 2.96, 0x686b69);
        }
        part(m, 1.672, 2.67, 0., [0.02, 0.065, 4.65], green);
        part(m, 1.672, 2.43, 0., [0.025, 0.105, 0.32], LIT | 0xffbb42);
        // Folded enamel cover: round the lip out towards the platform and
        // turn it back into the shadow gap below the upper access panel.
        let mut edge = (x(1.94), floor + lip);
        for (r, h, bottom, top) in [
            (1.951, lip + 0.012, 0x928d94, 0xe4ded9),
            (1.951, lip + 0.037, 0xfffcf6, white),
            (1.94, lip + 0.044, white, 0xc5ccdb),
            (1.94, lip + 0.079, green, 0x62a798),
            (1.94, lip + 0.209, 0xd7e0ed, 0xffffff),
            (1.94, lip + 0.548, 0xffffff, 0xdde5f5),
            (1.93, lip + 0.555, 0x717588, 0xa2a7b4),
            (1.93, 2.945, 0xf7faff, 0xc6c7d3),
            (1.93, 2.96, 0x929199, 0x73727c),
        ] {
            let (u, y) = edge;
            let (v, t) = (x(r), floor + h);
            m.tinted_quad(
                [
                    b.at(u, y, 0.),
                    a.at(u, y, 0.),
                    a.at(v, t, 0.),
                    b.at(v, t, 0.),
                ],
                [bottom, bottom, top, top],
            );
            edge = (v, t);
        }
        for side in [-1., 1.] {
            // The narrow leaf guide and load-bearing fixed jamb are separate.
            part(m, 1.778, 1.1, side * 1.01, [0.028, 2.2, 0.022], post);
            let jamb = side * 1.48;
            part(m, 1.79, 1.1, jamb, [0.14, 2.2, 0.122], post);
            // Satin navy coating, including the eased edges. Only the
            // exposed hardware gets the polished steel reflection.
            let mut last = (1.86, -0.061, post);
            for (r, z, color) in [
                (1.878, -0.054, 0x62616b),
                (1.884, -0.043, 0x484450),
                (1.884, 0.043, 0x424052),
                (1.878, 0.054, 0x4f4d59),
                (1.86, 0.061, post),
            ] {
                let (u, w, shade) = last;
                m.tinted_quad(
                    [
                        point(u, 0., jamb + w),
                        point(r, 0., jamb + z),
                        point(r, 2.2, jamb + z),
                        point(u, 2.2, jamb + w),
                    ],
                    [shade, color, color, shade],
                );
                last = (r, z, color);
            }
            label(m, 1.945, lip + 0.278, jamb, 0.005, 0.554, 0xb9bbca);
            let latch = jamb - side * 0.09;
            label(m, 1.953, lip + 0.022, latch, 0.046, 0.012, STEEL);

            // Small two-tone release placard on the fixed glass.
            let z = side * 1.11;
            label(m, 1.78, 1.56, z, 0.092, 0.135, white);
            label(m, 1.784, 1.585, z, 0.092, 0.085, 0x209c70);
            label(m, 1.788, 1.596, z, 0.047, 0.009, white);
            label(m, 1.788, 1.574, z, 0.033, 0.008, white);
        }
        if bay > 0 {
            // Slim fixed-glass channel behind the paired keeper plates.
            block(m, a, [x(1.77), floor + 1.1, 0.], [0.064, 2.2, 0.029], post);
            block(
                m,
                a,
                [x(1.804), floor + 1.1, 0.],
                [0.004, 2.2, 0.012],
                REFLECT | 0x858795,
            );
            // One pair of interlocking keeper plates per shared panel joint.
            for side in [-1., 1.] {
                block(
                    m,
                    a,
                    [x(1.805), floor + 0.94, side * 0.055],
                    [0.057, 0.105, 0.068],
                    REFLECT | STEEL,
                );
                block(
                    m,
                    a,
                    [x(1.836), floor + 0.94 + side * 0.023, side * 0.023],
                    [0.025, 0.036, 0.091],
                    0x474752,
                );
            }
        }
        if fixed {
            let end = if bay == 0 { a } else { b };
            // The common platform starts on a rounded 5 m route grid.
            // Bridge only its uncovered end below the screen.
            let z = if bay == 0 { -105. } else { 105. };
            let boundary = stop.d + dir * z;
            let delta = ((boundary / 5.).round() * 5. - boundary) * dir;
            if delta * z < 0. {
                let joint = sample(z + delta);
                level(m, end, joint, x(1.61), x(7.62), floor, 0xeee9dc);
                strip(
                    m,
                    end,
                    joint,
                    x(1.61),
                    x(1.61),
                    -0.46,
                    -0.46,
                    0.,
                    1.59,
                    0x908980,
                );
            }
            block(m, end, [x(1.8), floor + 1.1, 0.], [0.18, 2.2, 0.16], post);
            block(
                m,
                end,
                [x(1.81), floor + 2.58, 0.],
                [0.26, 0.76, 0.025],
                white,
            );
            continue;
        }

        // Three dark, proud lenses just above the line stripe.
        let lamps = lip + 0.124;
        for z in [0.14, 0.28, 0.42] {
            part(m, 1.953, lamps, z, [0.03, 0.046, 0.046], seal);
            disc(m, 1.97, lamps, z, 0.035, seal);
            disc(m, 1.973, lamps, z, 0.026, 0x363139);
            label(m, 1.976, lamps + 0.012, z, 0.021, 0.008, LIT | 0x9598a0);
        }
        // Both services board on the right: onward is reading-right.
        let text = |m: &mut Mesh, s: &str, z, h, w, height, c| {
            inscription(m, s, point(1.953, h, z), -dir * f.f, f.up, w, height, c);
        };
        let door = bay - 1;
        let number = format!("{}-{}", door / 4 + 1, door % 4 + 1);
        let ink = LIT | 0x59616a;
        let row = lip + 0.222;
        text(m, &number, 1.19, row, 0.26, 0.105, ink);
        if door % 4 == 3 {
            // Next stop above the lamps; the larger station name starts
            // just to the right of the meeting edges of the leaves.
            let row = lip + 0.267;
            disc(m, 1.947, row, 0.75, 0.048, green);
            text(
                m,
                if inner { "208" } else { "210" },
                0.75,
                row,
                0.078,
                0.045,
                white,
            );
            text(
                m,
                if inner { "왕십리" } else { "뚝 섬" },
                0.53,
                row,
                0.23,
                0.087,
                ink,
            );
            text(
                m,
                if inner { "Wangsimni" } else { "Ttukseom" },
                0.18,
                row,
                0.34,
                0.065,
                ink,
            );
            disc(m, 1.947, row, -0.26, 0.073, 0x368c72);
            text(m, "209", -0.26, row, 0.115, 0.064, white);
            text(m, "한양대", -0.65, row, 0.48, 0.15, ink);
            text(m, "Hanyang", -1.22, row, 0.45, 0.098, ink);
            text(m, "Univ.", -1.65, row, 0.26, 0.098, ink);
        } else {
            text(
                m,
                if inner { "뚝섬 →" } else { "왕십리 →" },
                0.44,
                row,
                0.38,
                0.093,
                ink,
            );
            text(
                m,
                if inner { "Ttukseom" } else { "Wangsimni" },
                0.04,
                row,
                0.34,
                0.065,
                ink,
            );
        }
    }
}
