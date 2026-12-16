//! Returns and access around the web shell. The two paid areas remain
//! separate. Flight dimensions and the exterior landings are estimates.
use super::super::{CAST, GRANITE, LIT, STEEL, block, inscription, level, strip};
use super::{Frame, Mesh, Route, Stop};

const STONE: u32 = GRANITE | 0xbcb9ae;
const BAND: u32 = 0x157b59;
const SLAB: f32 = 7.42;

pub(super) fn build(m: &mut Mesh, route: &Route, stop: &Stop) {
    let sample = |d: f32| route.sample(stop.d + d);
    let dir = route.dir as f32;
    for side in [-1., 1.] {
        // Rebase at the platform edge, with x increasing towards the street
        // or campus. Both openings in the exported slab use route chainage.
        let frame = |d| {
            let f = sample(d);
            Frame {
                p: f.at(-1.93 + side * 3.54, 0., 0.),
                r: f.r * side,
                ..f
            }
        };
        let west = side == dir;
        for i in -21..21 {
            let d = 5. * i as f32;
            let (a, b) = (frame(d), frame(d + 5.));
            level(m, a, b, 0., 6.01, -0.46, 0x817e76);
            strip(m, a, b, 0., 0., -0.66, -0.66, 0., 0.21, 0x817e76);
            level(m, a, b, -3.54, 6.01, -1.56, 0x756f67);
            level(m, a, b, -3.54, 6.24, -5., 0x8c8983);
            block(m, a, [3., -1.73, 0.], [6.02, 0.36, 0.42], 0x868279);
            // Deepened spandrel on the blind elevation and downpipes on
            // the window mullions. Keep the upper panes clear.
            if !west {
                strip(m, a, b, 6.035, 6.035, 4.45, 4.45, 0., 0.24, BAND);
                if i % 2 == 0 {
                    block(m, a, [6.18, 0.82, 0.], [0.29, 11.57, 0.52], 0xaca99f);
                }
            } else if i % 3 == 0 && d.abs() >= 30. {
                block(m, a, [6.32, 1.31, 0.], [0.16, 12.6, 0.15], STEEL);
                for y in [-2., 1., 4.5, 6.46] {
                    block(m, a, [6.2, y, 0.], [0.42, 0.11, 0.19], 0x505854);
                }
            }
            if west && i % 4 == 1 && d.abs() > 10. {
                let f = frame(d + 2.5);
                block(m, f, [5.76, 2.93, 0.], [0.13, 0.77, 2.64], BAND);
                block(m, f, [5.68, 2.93, 0.], [0.05, 0.66, 2.51], 0xf5f4ed);
                for z in [-1., 1.] {
                    block(m, f, [5.79, 2.36, z], [0.085, 1.59, 0.08], STEEL);
                }
                for (text, y, w, h) in [
                    ("209   한양대", 3.04, 1.49, 0.25),
                    ("Hanyang Univ.", 2.79, 1.24, 0.15),
                ] {
                    inscription(m, text, f.at(5.64, y, 0.), -dir * f.f, f.up, w, h, 0x192932);
                }
            }
        }
        for sign in [-1., 1.] {
            let end = frame(105. * sign);
            // Return the full retaining wall to the abutment, not just
            // the thickness of the running deck above the road cut.
            block(m, end, [1.35, -3.25, 0.], [9.78, 3.5, 0.35], 0x817f78);
            block(m, end, [3., -0.92, 0.], [6.02, 1.28, 0.35], 0x938e84);
            block(m, end, [3., 0.32, 0.], [6.02, 1.61, 0.34], STONE);
            block(m, end, [1.4, 3.74, 0.], [2.8, 5.25, 0.27], STONE);
            block(
                m,
                end,
                [1.36, 2.34, -sign * 0.16],
                [1.21, 2.42, 0.08],
                0x50595c,
            );
            block(
                m,
                end,
                [1.36, 2.31, -sign * 0.21],
                [1.07, 2.34, 0.05],
                STEEL,
            );
            block(
                m,
                end,
                [1.36, 2.82, -sign * 0.25],
                [0.76, 0.57, 0.05],
                0x334446,
            );
            block(
                m,
                end,
                [1.36, 2.12, -sign * 0.28],
                [0.87, 0.07, 0.12],
                0x383f42,
            );
            block(
                m,
                end,
                [1.36, 3.7, -sign * 0.22],
                [0.59, 0.09, 0.13],
                LIT | 0xffcd67,
            );
            // The web sweep has no cap on the 850 mm roof slab.
            block(
                m,
                end,
                [1.395, 6.995, 0.],
                [9.87, 0.85, 0.12],
                CAST | 0xb9b4a8,
            );
            if sign == dir {
                block(m, end, [1.395, 7.17, sign * 0.08], [9.87, 0.15, 0.08], BAND);
                block(m, end, [3.6, 1., sign * 0.51], [3.2, 0.25, 0.87], STONE);
                block(m, end, [3.6, -1.97, sign * 0.42], [3., 5.9, 0.72], 0xa6a399);
                for x in [2.03, 5.17] {
                    for z in [0.31, 0.88] {
                        block(m, end, [x, 1.65, sign * z], [0.06, 1.1, 0.06], STEEL);
                    }
                    block(m, end, [x, 2.2, sign * 0.59], [0.07, 0.07, 0.64], STEEL);
                }
            } else {
                // The common tunnel starts on the rounded route grid.
                // Lap its lining behind the square portal, clear of both wires.
                let throat = frame(sign * 110.);
                level(m, end, throat, -3.54, 1.52, 6.77, 0x87857e);
                strip(m, end, throat, 1.52, 1.52, -0.72, -0.72, 0., 7.5, 0x98958a);
                strip(m, end, throat, 1.48, 1.48, 1.51, 1.51, 0., 0.12, 0x494641);
                block(
                    m,
                    end,
                    [1.45, 2.81, sign * 0.23],
                    [0.16, 0.14, 0.44],
                    LIT | 0xfff3d4,
                );
            }
        }
        flight(m, frame, side, west);
        // Raised intake hoods on the exposed deck south of the hall.
        for d in [32., 72., 96.] {
            let f = frame(d * dir);
            block(m, f, [3.05, 7.59, 0.], [2.36, 0.34, 3.18], 0x9a9890);
            block(m, f, [3.05, 8.09, 0.], [2.1, 0.68, 2.95], 0x535c5b);
            for i in 0..5 {
                block(
                    m,
                    f,
                    [3.05, 7.83 + i as f32 * 0.12, 0.],
                    [2.22, 0.04, 3.06],
                    STEEL,
                );
            }
            block(m, f, [3.05, 8.49, 0.], [2.42, 0.14, 3.21], 0xdad7cd);
        }
    }
    // Partition and plinth separate the two access halls.
    let f = sample(2.);
    block(m, f, [-1.93, 7.85, 0.], [0.18, 0.86, 10.94], STONE);
    block(m, f, [-1.93, 9.28, 0.], [0.08, 2., 10.94], 0x769396);
    for z in [-4., -2., 0., 2., 4.] {
        block(m, f, [-1.93, 9.28, z], [0.17, 2., 0.09], STEEL);
    }
}

fn flight(m: &mut Mesh, frame: impl Fn(f32) -> Frame, side: f32, west: bool) {
    const COUNT: usize = 37;
    let step = |i: usize| {
        let t = i as f32 / COUNT as f32;
        (frame(-4.9 + t * 9.8), 1.13 + t * (SLAB - 1.13))
    };
    // Keep the road-side flight inside the existing 3.37 m column line.
    // The rest of the slab opening becomes a ledge around the column.
    let outer = if west { 2.99 } else { 4.1 };
    let centre = (1.91 + outer) * 0.5;
    if west {
        block(m, frame(2.), [3.63, 6.995, 0.], [1.11, 0.85, 10.], STONE);
    }
    for i in 0..COUNT {
        let (a, low) = step(i);
        let (b, high) = step(i + 1);
        block(
            m,
            a,
            [centre, high - 0.23, 0.1325],
            [outer - 1.91, 0.46, 0.268],
            STONE,
        );
        block(
            m,
            a,
            [centre, high, 0.018],
            [outer - 1.94, 0.015, 0.042],
            0xddb354,
        );
        for x in [1.91, outer] {
            m.beam(
                a.at(x, low - 0.25, 0.),
                b.at(x, high - 0.25, 0.),
                0.13,
                0.54,
                0x767775,
            );
            m.beam(
                a.at(x, low + 1., 0.),
                b.at(x, high + 1., 0.),
                0.064,
                0.064,
                STEEL,
            );
            if i % 3 == 0 {
                block(m, a, [x, low + 0.5, 0.], [0.06, 1., 0.06], STEEL);
            }
        }
    }
    let f = frame(5.95);
    block(
        m,
        f,
        [centre, SLAB - 0.24, 0.],
        [outer - 1.74, 0.48, 2.1],
        STONE,
    );
    for x in [1.825, outer + 0.085] {
        block(
            m,
            frame(0.95),
            [x, SLAB + 0.53, 0.],
            [0.08, 1.06, 7.9],
            0x75898c,
        );
        block(
            m,
            frame(0.95),
            [x, SLAB + 1.08, 0.],
            [0.12, 0.06, 7.92],
            STEEL,
        );
    }
    block(
        m,
        frame(-3.),
        [3.005, SLAB + 0.55, 0.],
        [2.38, 1.1, 0.11],
        0x75898c,
    );
    for d in [-2., 1., 4., 6.] {
        block(
            m,
            frame(d),
            [3., 10.24, 0.],
            [2.73, 0.09, 0.19],
            LIT | 0xfff8dd,
        );
    }
    block(m, f, [6.01, 9.96, 0.], [0.28, 0.49, 2.04], BAND);
    for face in [-1., 1.] {
        inscription(
            m,
            if west {
                "한양대  1 · 3 · 4"
            } else {
                "한양대  2"
            },
            f.at(6.01 + face * 0.16, 9.96, 0.),
            side * face * f.f,
            f.up,
            1.62,
            0.22,
            LIT | 0xffffff,
        );
    }
    block(m, f, [6.94, SLAB - 0.21, 0.], [1.92, 0.42, 2.1], STONE);
    block(m, f, [7., 10.32, 0.], [2.25, 0.21, 2.53], CAST | 0xd0cfc5);
    for z in [-1., 1.] {
        block(m, f, [7.83, 8.85, z], [0.14, 2.94, 0.14], STEEL);
    }
    // Road-side descent and short rise into the campus terrace.
    let n = if west { 60 } else { 10 };
    let rise = if west { -0.169 } else { 0.17 };
    for i in 0..n {
        let d = 7. + 0.29 * i as f32;
        let y = SLAB + rise * (i + 1) as f32;
        let a = frame(d);
        block(m, a, [7., y - 0.22, 0.145], [1.8, 0.44, 0.296], STONE);
        for x in [6.15, 7.85] {
            m.beam(
                a.at(x, y - rise + 1., 0.),
                frame(d + 0.29).at(x, y + 1., 0.),
                0.07,
                0.07,
                STEEL,
            );
            if i % 3 == 0 || i + 1 == n {
                block(m, a, [x, y + 0.5, 0.145], [0.07, 1.13, 0.07], STEEL);
            }
        }
        if i % 9 == 0 {
            block(
                m,
                a,
                [6.92, (y - 5.) * 0.5, 0.],
                [1.39, y + 5., 0.38],
                0x999589,
            );
        }
    }
    let landing = frame(7. + 0.29 * n as f32 + 0.99);
    let y = SLAB + rise * n as f32;
    let width = if west { 3.9 } else { 4.8 };
    block(
        m,
        landing,
        [6.1 + width * 0.5, (y - 5.) * 0.5, 0.],
        [width, y + 5., 2.],
        STONE,
    );
    for z in [-0.93, 0.93] {
        block(
            m,
            landing,
            [6.12 + width, y + 1.43, z],
            [0.13, 2.88, 0.13],
            STEEL,
        );
    }
    block(
        m,
        landing,
        [6.12 + width, y + 2.77, 0.],
        [0.49, 0.38, 2.19],
        BAND,
    );
    inscription(
        m,
        if west {
            "209  한양대"
        } else {
            "2  한양대"
        },
        landing.at(6.38 + width, y + 2.77, 0.),
        side * landing.f,
        landing.up,
        1.57,
        0.23,
        LIT | 0xffffff,
    );
}
