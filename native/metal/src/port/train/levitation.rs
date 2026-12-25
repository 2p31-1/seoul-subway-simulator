//! Running gear of the airport maglev. Four levitation modules hang from each
//! side of a car and reach round the rail. Layout and colours are read from
//! https://2427junction.com/61a-8i106.jpg and 61a-8i102.jpg, which show other
//! cars of the same type. Lengths and depths are estimates.
use crate::js;
use crate::train::fleet::TrainSpec;
use crate::train::geometry::*;
use crate::train::shell::CarSpace;
use crate::train::util::*;

const SNOW: f64 = rgb(0xe1e3e2);
const CASE: f64 = rgb(0x56626b);
const DARK: f64 = rgb(0x24292d);
/// Bottom of the white skirt above the rail head.
const HEM: f64 = 0.43;
/// Distance between the middles of two modules.
const PITCH: f64 = 3.2;
const MODULE: f64 = 3.02;

fn module(m: &CoachMesh, side: f64, z: f64) {
    let at = |x: f64, y: f64, dz: f64| [side * x, y, z + dz];
    // The frame between the car and the magnets.
    m.box_(TRIM, DARK, at(1.125, 0.07, 0.), [0.05, 0.68, MODULE - 0.1]);
    let end = MODULE / 2. - 0.24;
    if m.distant {
        for q in SIDES {
            m.box_(PAINT, CASE, at(1.2, 0.08, q * end), [0.16, 0.6, 0.46]);
        }
        return;
    }
    for q in SIDES {
        // Bevelled covers over the ends of the magnets.
        let ring = |x: f64, y0: f64, y1: f64, w: f64| {
            [at(x, y0, q * end - w), at(x, y0, q * end + w), at(x, y1, q * end + w), at(x, y1, q * end - w)]
        };
        let back = ring(1.12, -0.24, 0.42, 0.235);
        let brim = ring(1.235, -0.22, 0.27, 0.225);
        let face = ring(1.285, -0.15, 0.19, 0.18);
        m.loft(PAINT, CASE, &back, &brim, true);
        m.loft(PAINT, tint(CASE, 1.1), &brim, &face, true);
        m.quad(PAINT, CASE, face[0], face[1], face[2], face[3], None, None, None);
        m.box_(PAINT, rgb(0xd6d8d2), at(1.262, 0.345, q * (end - 0.36)), [0.004, 0.04, 0.12]);
        // The leads of the coil loop round the cover.
        let lead = |x: f64, y: f64, d: f64| at(x, y, q * (end - d));
        m.tube(
            RUBBER,
            rgb(0x15181a),
            &[lead(1.17, 0.4, 0.26), lead(1.235, 0.29, 0.31), lead(1.25, 0.12, 0.29), lead(1.235, -0.04, 0.33), lead(1.17, -0.1, 0.42)],
            0.017,
            6.,
            false,
        );
    }
    // Red windings above a worn shoe, over the lower beam.
    let half = end - 0.27;
    m.box_(TRIM, rgb(0x7d3a30), at(1.17, 0.265, 0.), [0.06, 0.035, 2. * half]);
    m.rod(PAINT, rgb(0x93392f), at(1.185, 0.165, -half), at(1.185, 0.165, half), 0.052, 8., 0.052, true);
    for i in js::range(0., 22.) {
        let dz = mix(-half + 0.05, half - 0.05, i / 21.);
        m.rod(PAINT, rgb(0xb04a3c), at(1.185, 0.165, dz - 0.016), at(1.185, 0.165, dz + 0.016), 0.063, 8., 0.063, true);
    }
    m.box_(ALLOY, rgb(0x8f8577), at(1.18, 0.065, 0.), [0.1, 0.04, 2. * half]);
    m.box_(TRIM, rgb(0x3b4348), at(1.18, -0.07, 0.), [0.1, 0.19, 2. * half]);
    for dz in [-0.42, 0.35] {
        m.box_(PAINT, rgb(0xd8d3bd), at(1.185, -0.19, dz), [0.1, 0.05, 0.2]);
    }
}

pub fn levitation(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, cab: bool) {
    let b = f.floor;
    let front = if cab { g.front + 0.37 } else { g.front };
    for d in SIDES {
        // Machinery between the rails and the floor.
        m.box_(ALLOY, rgb(0x33383c), [d * 0.8, 0.39, 0.], [0.56, 0.66, f.length - 1.24]);
        for k in js::range(0., 4.) {
            module(m, d, (k - 1.5) * PITCH);
        }
        let x = d * (g.half + 0.006);
        let skirt = side_at(x);
        let top = b - 0.118;
        m.sheet(PAINT, SNOW, &skirt, front, HEM, g.back, top, None);
        m.sheet(PAINT, rgb(0x868d90), &skirt, front, top, g.back, b - 0.108, None);
        m.quad(
            TRIM, DARK, [x, HEM, front], [x, HEM, g.back], [d * 1.1, HEM, g.back], [d * 1.1, HEM, front], None, None, None,
        );
        if m.distant {
            continue;
        }
        // Panels held by two screws at each end.
        let count = 8.;
        let step = (g.back - front) / count;
        let line = side_at(x + d * 0.002);
        for i in js::range(0., count) {
            let z = front + i * step;
            if i > 0. {
                m.sheet(RUBBER, rgb(0x4a5054), &line, z - 0.005, HEM, z + 0.005, top, None);
            }
            for q in [z + 0.07, z + step - 0.07] {
                m.rod(TRIM, rgb(0x747a7c), [x, top - 0.07, q], [x + d * 0.004, top - 0.07, q], 0.014, 8., 0.014, true);
            }
        }
    }
}
