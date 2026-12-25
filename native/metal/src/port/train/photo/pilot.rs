//! The white pilot below the cabs of Lines 6 and 8 and the coupler head that these
//! share with Line 7.
#![allow(non_snake_case)]
use crate::js;
use crate::train::fleet::TrainSpec;
use crate::train::geometry::*;
use crate::train::util::*;

const WHITE: f64 = rgb(0xe4e4df);
const BLACK: f64 = rgb(0x0c0f12);

/// Bottom of the pilot and of the well in it, above the rail.
const LOW: f64 = 0.18;
const LIP: f64 = 0.52;
/// The well is 1.33 m wide at the top and narrows to 1.17 m, with round lower corners.
const BEND: f64 = 0.06;

/// Read against the 3.12 m body from set 603 in its depot and a second batch 8000,
/// which wear the same pilot. The depth of the well is a guess.
/// https://2427junction.com/1601koreaseoul.jpg
/// https://2427junction.com/1802koreaseoul.jpg
///
/// `face` is a surface just before the front of the body. Its lower edge is notched
/// above the coupler.
pub fn pilot(m: &CoachMesh, f: &TrainSpec, face: Surface) {
    let z = -f.length / 2.;
    let b = f.floor - 0.225;
    let at = |x: f64, y: f64| [x, y, z + 0.15 + 0.05 * x * x + 0.08 * (b - y)];
    let well = |y: f64| {
        let t = clamp((LIP + BEND - y) / BEND, 0., 1.);
        mix(0.585, 0.665, clamp((y - LIP - BEND) / (b - LIP - BEND), 0., 1.)) - BEND * (1. - js::sqrt(1. - t * t))
    };
    let edge = |y: f64| mix(1.26, 1.4, (y - LOW) / (b - LOW));
    let n = if m.distant { 4. } else { 10. };
    m.patch(PAINT, WHITE, &(|u: f64, v: f64| {
        let y = mix(LOW, LIP, v);
        at((2. * u - 1.) * edge(y), y)
    }), 2. * n, 1.);
    // Strips that follow the bend of the front, or the front would come through the middle.
    let notch = |u: f64| {
        let x = 0.385 * js::sin((u - 0.5) * js::PI);
        let t = clamp((js::abs(x) - 0.34) / 0.045, 0., 1.);
        (x, 0.005 + 0.045 * js::sqrt(1. - t * t))
    };
    m.patch(RUBBER, BLACK, &(|u: f64, v: f64| {
        let (x, half) = notch(u);
        face(x, b + 0.038 + half * (2. * v - 1.))
    }), if m.distant { 10. } else { 24. }, 1.);
    for s in SIDES {
        // Closer steps in the round corner.
        let rise = |v: f64| mix(LIP, b, v * v);
        m.patch(PAINT, WHITE, &(|u: f64, v: f64| {
            let y = rise(v);
            at(s * mix(well(y), edge(y), u), y)
        }), 4., n);
        m.patch(TRIM, rgb(0x3a3d40), &(|u: f64, v: f64| {
            let y = rise(v);
            let p = at(s * well(y), y);
            [p[0], y, p[2] + 0.13 * u]
        }), 1., n);
        // The plate turns back along the side.
        m.patch(PAINT, rgb(0xcdcec9), &(|u: f64, v: f64| {
            let y = mix(LOW, b, v);
            let p = at(s * (edge(y) + 0.06 * js::sin(u * js::PI / 2.)), y);
            [p[0], y, p[2] + 0.5 * u * u]
        }), 4., 1.);
        let x = s * 0.942;
        let hole = |u: f64, v: f64| {
            let p = at(u, v);
            [p[0], p[1], p[2] - 0.006]
        };
        m.round(RUBBER, BLACK, &hole, x, b - 0.1, 0.195, 0.2, 0.022, 4.);
        if !m.distant {
            let [_, y, front] = hole(x, b - 0.115);
            m.rod(TRIM, rgb(0x33383c), [x, y, front], [x, y, front - 0.012], 0.056, 10., 0.048, true);
        }
    }
    let foot = at(0.525, LIP);
    m.quad(TRIM, rgb(0x3a3d40), foot, [-foot[0], LIP, foot[2]], [-foot[0], LIP, foot[2] + 0.13], [foot[0], LIP, foot[2] + 0.13], None, None, None);
    m.box_(RUBBER, BLACK, [0., (b + LOW) / 2. + 0.03, z + 0.68], [2.7, b - LOW - 0.02, 0.1]);
    coupler(m, z + 0.42, b - 0.105);
}

/// The head of the coupler with its two jumpers. The mouth is 0.17 m before `z`.
pub fn coupler(m: &CoachMesh, z: f64, y: f64) {
    let seal = rgb(0x191e21);
    m.box_(TRIM, rgb(0x3b3e3e), [0., y, z + 0.028], [0.447, 0.261, 0.397]);
    m.housing(ALLOY, rgb(0x5d605e), [0., y, z - 0.123], [0.43, 0.301, 0.096], 0.022, 'z', 4.);
    m.round(RUBBER, rgb(0x111517), &flat_at(z - 0.172), 0., y, 0.361, 0.215, 0.012, 5.);
    m.ring(TRIM, rgb(0x62645e), &flat_at(z - 0.175), 0., y, 0.396, 0.246, 0.019, 0.019);
    m.rod(TRIM, rgb(0x64625a), [-0.096, y, z - 0.155], [0.014, y - 0.004, z - 0.28], 0.073, 8., 0.046, true);
    m.box_(TRIM, rgb(0x565854), [0.102, y - 0.011, z - 0.193], [0.085, 0.116, 0.089]);
    m.rod(RUBBER, seal, [0.013, y - 0.004, z - 0.28], [0.013, y - 0.004, z - 0.284], 0.024, 10., 0.024, true);
    m.box_(TRIM, rgb(0x383c3c), [0., y - 0.177, z - 0.012], [0.404, 0.068, 0.132]);
    if !m.detailed {
        return;
    }
    for s in SIDES {
        for j in SIDES {
            m.rod(ALLOY, rgb(0x797b72), [s * 0.183, y + j * 0.106, z - 0.174], [s * 0.183, y + j * 0.106, z - 0.19], 0.011, 6., 0.011, true);
        }
        m.housing(TRIM, rgb(0x5b605c), [s * 0.438, y - 0.021, z + 0.183], [0.111, 0.206, 0.104], 0.013, 'z', 4.);
        for i in js::range(0., 4.) {
            m.box_(RUBBER, seal, [s * 0.438, y + 0.024 - i * 0.026, z + 0.125], [0.064, 0.012, 0.019]);
        }
        let hose = [
            [s * 0.24, y - 0.01, z + 0.034],
            [s * 0.312, y - 0.17, z + 0.026],
            [s * 0.48, y - 0.171, z + 0.107],
            [s * 0.544, y - 0.129, z + 0.211],
            [s * 0.56, y + 0.01, z + 0.231],
        ];
        m.tube(RUBBER, rgb(0x242729), &hose, 0.017, 6., false);
    }
}
