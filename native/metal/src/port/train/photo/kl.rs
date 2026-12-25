//! src/train/photo/Kl.ts
#![allow(non_snake_case)]
use crate::js;
use crate::train::fleet::TrainSpec;
use crate::train::geometry::*;
use crate::train::photo::km::{legend, moulding, window_band};
use crate::train::printing::PLACARD;
use crate::train::shell::CarSpace;
use crate::operators::{Operator, Slot, paint};
use crate::train::util::*;

// Ui-Sinseol LRT. The operator's UL102 has a centre escape leaf, a
// three-part view and a red service number. UL215 shows the side livery.
// https://www.ui-line.com/img/sub/car_front01.png
// https://ojsfile.ohmynews.com/PHT_IMG_FILE/2021/0908/IE002864150_PHT.jpg
// https://img.hani.co.kr/imgdb/resize/2017/0120/148483349152_20170120.JPG
// https://english.seoul.go.kr/wp-content/uploads/2017/08/Ui-Sinseol_6.jpg
const LEMON: f64 = rgb(0xdad919);
const TEAL: f64 = rgb(0x065e9c);
const MASK: f64 = rgb(0x171c24);
const SEAL: f64 = rgb(0x0c1118);

/// Whether the side of the front has one light as far as the first door.
pub fn long_light(code: &str) -> bool {
    matches!(code, "Kl" | "Km")
}
/// The light ahead of the first door is as long as the bench of three seats
/// below it. There is no crew room and no crew door. The length is read off a
/// photograph, and how far it begins behind the corner of the nose off
/// https://2427junction.com/61a-8ui03.jpg
pub const LIGHT: f64 = 1.6;
pub const POST: f64 = 0.58;
/// Where the dark band and the strip along the sill start.
const LEAD: f64 = 0.41;

pub fn face(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, rear: bool) {
    let S = moulding(
        m,
        f,
        g,
        &[
            [-0.225, 0., 0.],
            [0.259, 0., 0.],
            [0.26, 0.26, 0.],
            [0.303, 0.34, 0.],
            [0.42, 0.484, 0.],
            [0.585, 0.626, 0.],
            [0.814, 0.749, 0.],
            [0.824, 0.753, 0.637],
            [0.877, 0.774, 0.71],
            [1.026, 0.809, 0.748],
            [1.32, 0.835, 0.773],
            [1.61, 0.839, 0.773],
            [1.68, 0.831, 0.762],
            [1.7, 0.828, 0.737],
            [1.706, 0.827, 0.],
            [2.017, 0.814, 0.],
            [2.155, 0.771, 0.],
            [2.21, 0.684, 0.],
            [2.247, 0.566, 0.],
            [2.256, 0., 0.],
        ],
        LEMON,
        MASK,
        0.272,
        &(|y: f64| 0.027 * js::pow(y - 0.25, 2.)),
    );
    let P = S(0.016);
    for d in SIDES {
        // The central leaf includes its own window seal and a floor-height seam.
        m.sheet(PAINT, MASK, &P, d * 0.398, 0.809, d * 0.509, 1.736, None);
        for [lo, hi] in [[-0.225, 0.615], [0.615, 1.302], [1.302, 1.883]] {
            m.sheet(RUBBER, SEAL, &S(0.03), d * 0.435, lo, d * 0.452, hi, None);
        }
        m.ring(RUBBER, rgb(0x0b1015), &S(0.022), d * 0.744, 1.27, 0.51, 0.925, 0.061, 0.022);
        m.ring(TRIM, rgb(0x454950), &S(0.013), d * 0.746, 1.27, 0.545, 0.959, 0.068, 0.012);
        let brow = |x: f64| 2.241 - 0.073 * x * x;
        m.patch(
            PAINT,
            TEAL,
            &(|u: f64, v: f64| {
                let x = u * 0.959;
                P(d * x, brow(x) - v * 0.109)
            }),
            10.,
            1.,
        );
        // Droplet-shaped black lens surrounds with a round white projector.
        let shape = |x: f64, y: f64| S(0.024)(d * x, y);
        m.fill(
            RUBBER,
            SEAL,
            &shape,
            &[
                [0.53, 0.172],
                [0.561, 0.227],
                [1.058, 0.625],
                [1.105, 0.643],
                [1.132, 0.569],
                [1.074, 0.284],
                [1.026, 0.177],
                [0.965, 0.131],
                [0.668, 0.093],
            ],
        );
        m.fill(
            TRIM,
            rgb(0x2e313a),
            &(|x: f64, y: f64| S(0.029)(d * x, y)),
            &[[0.603, 0.186], [1.077, 0.551], [1.027, 0.237], [0.937, 0.166], [0.684, 0.126]],
        );
        let lamp = |depth: f64| S(depth)(d * 0.894, 0.305);
        m.rod(TRIM, rgb(0x555762), lamp(0.01), lamp(0.063), 0.111, 14., 0.106, true);
        m.rod(if rear { PAINT } else { LED }, if rear { rgb(0x51535c) } else { rgb(0xfffbe9) }, lamp(0.064), lamp(0.071), 0.075, 14., 0.075, true);
        m.rod(
            if rear { LED } else { PAINT },
            if rear { rgb(0xff3426) } else { rgb(0x62181d) },
            S(0.028)(d * 0.704, 0.208),
            S(0.053)(d * 0.704, 0.208),
            0.035,
            10.,
            0.035,
            true,
        );
    }
    m.ring(RUBBER, SEAL, &S(0.018), 0., 1.27, 0.823, 0.924, 0.056, 0.028);
    m.ring(TRIM, rgb(0x373c44), &S(0.02), 0., 1.273, 0.85, 0.958, 0.077, 0.013);
    m.sheet(RUBBER, SEAL, &P, -0.444, 1.802, 0.444, 1.817, None);
    m.patch(
        PAINT,
        MASK,
        &(|u: f64, v: f64| {
            let x = (2. * u - 1.) * 0.834;
            P(x, -0.223 + v * 0.316 * (1. - js::pow(x / 0.834, 2.)))
        }),
        18.,
        1.,
    );
    m.sheet(RUBBER, SEAL, &P, -0.437, -0.153, 0.437, -0.115, None);
    m.round(RUBBER, SEAL, &S(0.02), 0., 1.95, 0.798, 0.302, 0.021, 5.);
    m.ring(TRIM, rgb(0x53565d), &S(0.031), 0., 1.95, 0.794, 0.301, 0.022, 0.017);
    legend(m, &S, PLACARD.destination, 0., 1.95, 0.686, 0.214, false);
    legend(m, &S, if rear { PLACARD.tail_number } else { PLACARD.number }, 0.687, 1.925, 0.416, 0.112, true);
    paint(m, Operator::Ui, Slot::WordOnDark, &S(0.026), 0., 0.48, 0.58, 0.29);
    m.box_(RUBBER, rgb(0x1a2028), [0., f.floor - 0.248, -f.length / 2. + 0.33], [2.44, 0.067, 0.385]);
}

pub fn stripe(m: &CoachMesh, f: &TrainSpec, x: f64, z0: f64, z1: f64, _cab: bool) {
    let side = js::sign(x);
    let P = side_at(x + side * 0.004);
    let b = f.floor;
    window_band(m, f, x, z0, z1, MASK, 0.718, 1.973);
    let door = js::abs(x) < f.width / 2. - 0.02;
    let cab = js::abs(z0 + f.length / 2. - 0.48) < 0.001;
    // Narrow blue cantrail, deep charcoal kick strip with a curved leading corner.
    if !door {
        let end = if f.doors.iter().copied().any(|d| js::abs(z1 - d + f.door_width / 2.) < 0.01) { z1 + f.door_width } else { z1 };
        if cab {
            // One dark shape with the band below, its upper corner rounded.
            m.patch(PAINT, TEAL, &(|u: f64, v: f64| P(mix(z0 + LEAD + 0.2 * js::pow(v, 3.), end, u), b + mix(1.973, 2.13, v))), 1., 10.);
        } else {
            m.sheet(PAINT, TEAL, &P, z0, b + 1.973, end, b + 2.13, None);
        }
        if cab {
            paint(m, Operator::Ui, Slot::Word, &P, z0 + 0.444, b + 0.437, -side * 0.5, 0.25);
            m.sheet(PAINT, rgb(0x174278), &P, z0 + 0.154, b + 0.252, z0 + 1.191, b + 0.269, None);
        }
    }
    let lo = if door { 0.015 } else { -0.218 };
    if cab {
        m.patch(PAINT, MASK, &(|u: f64, v: f64| P(mix(z0 + LEAD, z1, u), b + lo + v * (0.074 - lo) * js::sqrt(js::min(1., u * 9.)))), 24., 1.);
    } else {
        m.sheet(PAINT, MASK, &P, z0, b + lo, z1, b + 0.074, None);
    }
    // The dark strip runs on below the doors.
    if !door && f.doors.iter().any(|d| js::abs(z1 - d + f.door_width / 2.) < 0.01) {
        m.sheet(PAINT, MASK, &P, z1, b + lo, z1 + f.door_width, b - 0.012, None);
    }
}
