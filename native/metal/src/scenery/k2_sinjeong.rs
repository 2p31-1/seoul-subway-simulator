//! K2D side platforms, after LERK's 2018-11-21 views (Wikimedia Commons):
//! Seoul-metro-234-1-Dorimcheon-station-platform-20181121-095504.jpg
//! Seoul-metro-234-3-Sinjeongnegeori-station-platform-20181121-102204.jpg
//! The finishes and light orientations are visible; dimensions, repeats and
//! the matching treatment of the other boarding face are estimates.

use super::{Frame, GRANITE, LIT, Mesh, STEEL, Stop, block, level, seated, strip};

pub(super) const HEIGHT: f32 = 3.24;
const GREEN: u32 = 0x13845f;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Hall {
    Dorimcheon,
    Sinjeongnegeori,
}

impl Hall {
    pub(super) fn at(route: &str, code: &str) -> Option<Self> {
        match (route, code) {
            ("K2D", "234-1") => Some(Self::Dorimcheon),
            ("K2D", "234-3") => Some(Self::Sinjeongnegeori),
            _ => None,
        }
    }

    pub(super) fn bay(
        self,
        m: &mut Mesh,
        stop: &Stop,
        a: Frame,
        b: Frame,
        edge: f32,
        s: f32,
        deck: f32,
        floor: f32,
        bay: i32,
    ) {
        let dorim = self == Self::Dorimcheon;
        let x = |inset| edge + s * inset;
        let wall = x(deck - 0.09);
        let ceiling = floor + HEIGHT;
        // Follow the slab chord, including the curved approach. Draw only
        // the grout lines, not hundreds of individual tile boxes per bay.
        let band = |m: &mut Mesh, depth, y, h, color| {
            let p = wall - s * depth;
            strip(m, a, b, p, p, floor + y, floor + y, 0., h, color);
        };
        band(m, 0., 0., HEIGHT, if dorim { 0xf5f5f2 } else { 0xcfe49e });
        if dorim {
            for y in [0.36, 2.7] {
                band(m, 0.006, y, 0.18, 0xabc991);
            }
        }
        band(m, 0.022, 0., 0.1, 0x322d34);
        band(m, 0.024, 1.48, 0.22, GREEN);
        for row in 1..18 {
            band(m, 0.012, row as f32 * 0.18, 0.007, 0x989d91);
        }
        let cols = if dorim { 16 } else { 28 };
        let point = |t, y| {
            let p = wall - s * 0.012;
            a.at(p, y, 0.).lerp(b.at(p, y, 0.), t)
        };
        for i in 0..cols {
            let t = i as f32 / cols as f32;
            m.quad(
                point(t, floor),
                point(t, ceiling),
                point(t + 0.002, ceiling),
                point(t + 0.002, floor),
                0x989d91,
            );
        }

        level(
            m,
            a,
            b,
            x(0.24),
            wall,
            ceiling,
            if dorim { 0xbebaaa } else { 0xd5d6b9 },
        );
        strip(
            m,
            a,
            b,
            x(0.27),
            x(0.27),
            3.45,
            3.45,
            0.,
            ceiling - 3.45,
            0xf7f8f5,
        );
        strip(m, a, b, x(0.28), x(0.28), 3.48, 3.48, 0., 0.035, GREEN);
        if dorim {
            for z in [0.7, 3.2] {
                block(
                    m,
                    a,
                    [x(1.75), ceiling - 0.04, z],
                    [2.28, 0.08, 0.23],
                    STEEL,
                );
                block(
                    m,
                    a,
                    [x(1.75), ceiling - 0.09, z],
                    [2.14, 0.03, 0.15],
                    LIT | 0xfff9ef,
                );
            }
        } else {
            for inset in [1.25, 3.65] {
                block(
                    m,
                    a,
                    [x(inset), ceiling - 0.04, 2.5],
                    [0.34, 0.08, 4.98],
                    STEEL,
                );
                for shift in [-0.07, 0.07] {
                    block(
                        m,
                        a,
                        [x(inset + shift), ceiling - 0.09, 2.5],
                        [0.09, 0.03, 4.8],
                        LIT | 0xf4fbff,
                    );
                }
            }
            // Pink stone wall piers continue across the paving below the tactile strips.
            block(
                m,
                a,
                [wall - s * 0.055, floor + HEIGHT * 0.5, 0.],
                [0.14, HEIGHT, 0.32],
                0xd5aaa5,
            );
            level(
                m,
                a,
                b,
                wall,
                wall - s * 0.36,
                floor + 0.006,
                GRANITE | 0xd5aaa5,
            );
            block(
                m,
                a,
                [x(deck * 0.5), floor + 0.005, 0.],
                [deck - 0.56, 0.009, 0.32],
                GRANITE | 0xd5aaa5,
            );
        }

        if bay % 4 == 1 {
            let mid = Frame {
                p: a.p.lerp(b.p, 0.5),
                ..a
            };
            plaque(m, stop, mid, wall, s, floor);
            bench(m, mid, wall, s, floor, dorim);
        } else if dorim && bay % 4 == 2 {
            // Stainless display case next to the seats.
            block(
                m,
                a,
                [wall - s * 0.09, floor + 1.54, 2.5],
                [0.13, 1.55, 3.65],
                STEEL,
            );
            for z in [1.35, 2.5, 3.65] {
                block(
                    m,
                    a,
                    [wall - s * 0.17, floor + 1.54, z],
                    [0.04, 1.42, 1.09],
                    0xacc2be,
                );
            }
        }
    }
}

fn plaque(m: &mut Mesh, stop: &Stop, f: Frame, wall: f32, s: f32, floor: f32) {
    let y = floor + 1.59;
    let face = crate::fonts::station("K2D", true);
    let right = -f.f * s;
    let center = f.at(wall - s * 0.06, y, 0.);
    // Keep the line-colour border concentric around both rounded ends.
    for (radius, depth, color) in [(0.32, 0., GREEN), (0.27, 0.012, 0xfafafa)] {
        let row = |i: i32| {
            let (sin, cos) = ((i - 6) as f32 * std::f32::consts::PI / 12.).sin_cos();
            let mid = center - f.r * (s * depth) + f.up * (sin * radius);
            let span = right * (0.94 + cos * radius);
            (mid - span, mid + span)
        };
        for i in 0..12 {
            let (l, r) = row(i);
            let (u, v) = row(i + 1);
            m.quad(l, r, v, u, color);
        }
    }
    let center = center - f.r * (s * 0.025);
    let at = |offset: f32| center + right * offset;
    // Only the name has baked artwork; the number keeps the installed face.
    crate::fonts::lettering(
        m,
        face,
        &stop.code,
        at(-0.79),
        right,
        f.up,
        0.56,
        0.25,
        0x172333,
        24.,
    );
    let style = crate::fonts::station_style("K2D", true);
    crate::fonts::name(
        m,
        style,
        &stop.name,
        at(0.31),
        right,
        f.up,
        1.54,
        0.25,
        0x172333,
        24.,
    );
}

fn bench(m: &mut Mesh, f: Frame, wall: f32, s: f32, floor: f32, dorim: bool) {
    let x = wall - s * 0.44;
    let top = floor + 0.46;
    block(m, f, [x, top - 0.11, 0.], [0.59, 0.13, 2.85], STEEL);
    for z in [-0.98, 0.98] {
        block(m, f, [x, floor + 0.145, z], [0.46, 0.29, 0.08], STEEL);
    }
    let colors = if dorim {
        [0x438be1, 0x1eae65, 0xff7022, 0xda2036, 0xf9cc19]
    } else {
        [0xdc3340, 0x43a8d7, 0x43a8d7, 0x43a8d7, 0x43a8d7]
    };
    for (i, color) in colors.into_iter().enumerate() {
        let z = (2. - i as f32) * 0.56 * s;
        block(m, f, [x, top - 0.025, z], [0.51, 0.05, 0.52], color);
        block(
            m,
            f,
            [x + s * 0.23, top + 0.21, z],
            [0.05, 0.43, 0.52],
            color,
        );
    }
    seated::bench(m, f, s, [x, top, 0.], floor, 0.56);
}

#[test]
fn wall_seats_clear_the_aisle_on_both_roads() {
    let mut checked = 0;
    for route in crate::Route::catalog() {
        for stop in &route.stops {
            if Hall::at(&route.code, &stop.code).is_none() {
                continue;
            }
            let mut mesh = Mesh::default();
            assert!(super::station(&mut mesh, &route, stop));
            let mut faces = [0; 2];
            for (_, transform) in mesh.seated {
                let seat = transform.w_axis.truncate();
                let mut d = stop.d;
                for _ in 0..3 {
                    let f = route.sample(d);
                    d += (seat - f.p).dot(f.f);
                }
                let f = route.sample(d);
                let x = (seat - f.p).dot(f.r);
                let opposite = x < 0.;
                let inset = x.abs() - 1.61 - if opposite { f.gap } else { 0. };
                assert!((5.35..5.55).contains(&inset));
                assert!(transform.z_axis.truncate().dot(f.r) * x.signum() < -0.99);
                faces[usize::from(opposite)] += 1;
            }
            assert_eq!(faces, [28, 28]); // seven banks of five, one empty seat each
            checked += 1;
        }
    }
    assert_eq!(checked, 4);
}
