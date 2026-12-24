//! src/train/photo/Kp.ts
#![allow(non_snake_case)]
use crate::js;
use crate::train::fleet::TrainSpec;
use crate::train::geometry::*;
use crate::train::photo::km::{legend, moulding, window_band, wiper};
use crate::train::printing::PLACARD;
use crate::train::shell::CarSpace;
use crate::train::util::*;

// ECOBEE 1001B: bowed full-height windscreen, hooked lamp pockets and
// white cheeks either side of the coupler. Profile estimates from:
// https://cdn.hellodd.com/news/photo/201310/44071_craw1.jpg
// https://pic.pimg.tw/fermat/1558274609-439895403_n.jpg
// https://cdn.ilyoseoul.co.kr/news/photo/201712/215034_151295_2350.jpg
const HONEY: f64 = rgb(0xf8ae1d);
const SNOW: f64 = rgb(0xe1e3e2);
const BLACK: f64 = rgb(0x11161a);

fn emblem(m: &CoachMesh, P: Surface, x: f64, y: f64, w: f64, c: f64) {
    if m.distant && w < 0.2 {
        return;
    }
    let steps = if m.distant { 4. } else { 10. };
    for d in SIDES {
        let mut path: Vec<V> = vec![];
        for j in js::range_to(0., steps) {
            let t = j / steps;
            path.push(P(x + d * t * w, y + w * (0.11 - 0.39 * js::cos(js::PI * t))));
        }
        m.tube(PAINT, c, &path, w * 0.068, 5., false);
        m.tube(
            PAINT,
            c,
            &[P(x, y), P(x + d * w * 0.24, y + w * 0.23), P(x + d * w * 0.56, y + w * 0.36), P(x + d * w * 0.76, y + w * 0.36)],
            w * 0.056,
            5.,
            false,
        );
    }
}

pub fn face(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, rear: bool) {
    let S = moulding(
        m,
        f,
        g,
        &[
            [-0.225, 0., 0.],
            [0.04, 0., 0.],
            [0.054, 0.47, 0.],
            [0.082, 0.598, 0.],
            [0.132, 0.67, 0.],
            [0.21, 0.728, 0.],
            [0.444, 0.76, 0.],
            [0.735, 0.724, 0.],
            [0.744, 0.721, 0.639],
            [0.818, 0.726, 0.674],
            [1.31, 0.728, 0.687],
            [1.817, 0.683, 0.642],
            [1.938, 0.666, 0.612],
            [1.97, 0.661, 0.583],
            [1.98, 0.659, 0.],
            [2.092, 0.637, 0.],
            [2.184, 0.593, 0.],
            [2.25, 0.509, 0.],
            [2.276, 0., 0.],
        ],
        HONEY,
        BLACK,
        0.278,
        &(|y: f64| 0.037 * js::pow(y - 0.87, 2.) + 0.164 * js::pow(js::max(0., y - 1.06), 2.)),
    );
    let P = S(0.014);
    let h = g.half;
    let b = f.floor;
    let front = -f.length / 2.;
    m.patch(PAINT, SNOW, &(|u: f64, v: f64| P((2. * u - 1.) * h, mix(-0.225, 0.004, v))), 28., 2.);
    m.patch(
        PAINT,
        HONEY,
        &(|u: f64, v: f64| {
            let x = 2. * u - 1.;
            P(x * 0.888, 0.222 + 0.024 * v + 0.062 * js::pow(x, 6.))
        }),
        20.,
        1.,
    );
    for d in SIDES {
        // A row of diodes behind each tall, inclined black lens cover.
        let pocket = |x: f64, y: f64| S(0.017)(d * x, y);
        m.fill(
            RUBBER,
            BLACK,
            &pocket,
            &[[0.685, 0.062], [0.793, 0.084], [0.963, 0.187], [1.108, 0.99], [1.081, 1.19], [0.953, 0.802], [0.89, 0.562], [0.783, 0.295]],
        );
        let beam = |u: f64, z: f64| S(z)(d * (0.923 + 0.13 * u), 0.365 + 0.602 * u);
        m.rod(TRIM, rgb(0x495157), beam(0., 0.046), beam(1., 0.046), 0.056, 9., 0.039, true);
        if m.distant {
            m.rod(
                LED,
                if rear { rgb(0xf2362a) } else { rgb(0xfffee7) },
                beam(0., 0.092),
                beam(1., 0.092),
                0.03,
                6.,
                0.03,
                true,
            );
        } else {
            for j in js::range(0., 10.) {
                let u = j / 10.;
                m.rod(
                    LED,
                    if rear { rgb(0xf2362a) } else { rgb(0xfffee7) },
                    beam(u, 0.092),
                    beam(u + 0.082, 0.092),
                    0.03,
                    6.,
                    0.03,
                    true,
                );
            }
        }
        let eye = |z: f64| S(z)(d * 0.857, 0.237);
        m.rod(TRIM, rgb(0x6e757a), eye(0.006), eye(0.076), 0.083, 14., 0.072, true);
        m.rod(if rear { LED } else { LIGHT }, if rear { rgb(0xff241b) } else { rgb(0xfffbd7) }, eye(0.076), eye(0.082), 0.055, 14., 0.055, true);
        m.tube(
            RUBBER,
            rgb(0x090d11),
            &[
                P(0., 0.739),
                P(d * 0.837, 0.739),
                P(d * 0.89, 0.816),
                P(d * 0.91, 1.303),
                P(d * 0.852, 1.81),
                P(d * 0.81, 1.942),
                P(d * 0.767, 1.974),
                P(0., 1.974),
            ],
            0.014,
            6.,
            false,
        );
        // Return the white moulding back to the suspended magnet beam.
        m.patch(
            PAINT,
            SNOW,
            &(|u: f64, v: f64| {
                let x = mix(mix(0.451, 0.331, v), h * (0.898 + 0.102 * v), u);
                let z = mix(front + 0.236 + 0.208 * u * u, S(0.)(x, -0.225)[2], v);
                [x * d, mix(0.152, b - 0.225, v), z]
            }),
            12.,
            4.,
        );
        m.quad(
            PAINT,
            SNOW,
            [d * h * 0.898, 0.152, front + 0.444],
            [d * h, b - 0.225, front + 0.36],
            [d * h, b - 0.225, g.front + 0.376],
            [d * h * 0.898, 0.152, g.front + 0.376],
            None,
            None,
            None,
        );
        m.sheet(PAINT, SNOW, &side_at(d * (h + 0.002)), front + 0.363, b - 0.225, g.front, b + 0.004, None);
        m.patch(
            PAINT,
            BLACK,
            &(|u: f64, v: f64| {
                let y = mix(0.006, 0.677, v);
                [d * (h + 0.002), b + y, mix(S(0.)(h, y)[2], g.front, u)]
            }),
            1.,
            5.,
        );
        m.patch(PAINT, BLACK, &(|u: f64, v: f64| S(0.012)(d * h * mix(1., 0.94 + 0.06 * v, u), mix(0.006, 0.677, v))), 5., 6.);
    }
    emblem(m, &S(0.029), 0., 0.431, 0.318, rgb(0xe8e9de));
    legend(m, &S, if rear { PLACARD.tail_number } else { PLACARD.number }, 0., 0.137, 0.46, 0.112, true);
    legend(m, &S, PLACARD.service, -0.372, 2.112, 0.437, 0.184, false);
    legend(m, &S, PLACARD.destination, 0.217, 2.112, 0.702, 0.193, false);
    wiper(m, &S, [-0.435, 0.729], [0.087, 0.799], [0.661, 0.863]);
    // A recessed central box spans the gap in the white skirt.
    m.box_(RUBBER, rgb(0x14191e), [0., 0.448, front + 0.303], [0.833, 0.601, 0.33]);
    m.box_(TRIM, rgb(0x353b40), [0., 0.476, front + 0.042], [0.342, 0.226, 0.472]);
    m.housing(TRIM, rgb(0x24272b), [0., 0.469, front - 0.193], [0.417, 0.261, 0.129], 0.041, 'z', 3.);
    m.rod(CHROME, rgb(0x7f8082), [0., 0.477, front - 0.248], [0., 0.477, front - 0.299], 0.072, 10., 0.072, true);
}

pub fn stripe(m: &CoachMesh, f: &TrainSpec, x: f64, z0: f64, z1: f64, _cab: bool) {
    let side = js::sign(x);
    let P = side_at(x + side * 0.004);
    let b = f.floor;
    let door = js::abs(x) < f.width / 2. - 0.02;
    let cab = js::abs(z0 + f.length / 2. - 0.48) < 0.001;
    window_band(m, f, x, z0, z1, BLACK, 0.676, 1.889);
    if door {
        return;
    }
    m.sheet(PAINT, SNOW, &P, z0, b - 0.111, z1, b + 0.005, None);
    // Streamlined side window corner dives toward the front skirt.
    if cab {
        m.patch(PAINT, BLACK, &(|u: f64, v: f64| {
            // Upright at the skirt, level where it meets the window band.
            let edge = 0.35 + (1. - js::sqrt(js::max(0., 1. - v * v)));
            P(z0 + edge * u, b + mix(0.009, 0.677, v))
        }), 1., 14.);
        emblem(m, &P, z0 + 1.1, b + 0.336, 0.178, rgb(0x414952));
    }
    let end = if f.doors.iter().copied().any(|d| js::abs(z1 - d + f.door_width / 2.) < 0.01) { z1 + f.door_width } else { z1 };
    m.sheet(PAINT, rgb(0x805326), &P, z0, b + 2.087, end, b + 2.112, None);
}
