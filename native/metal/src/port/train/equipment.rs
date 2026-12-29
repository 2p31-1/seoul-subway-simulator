//! src/train/equipment.ts
#![allow(non_snake_case)]
use crate::js;
use crate::train::agt::rubber_equipment;
use crate::train::fleet::TrainSpec;
use crate::train::gangway::{bare_end, walk_through};
use crate::train::geometry::*;
use crate::train::metropolitan::korail_apron;
use crate::train::rooftop::{Unit, air_conditioner};
use crate::train::saloon_profile::saloon_profile;
use crate::train::shell::CarSpace;
use crate::train::util::*;
use crate::train::woojin::woojin_gear;

const FRAME: f64 = rgb(0x3d4446);

const DARK: f64 = rgb(0x1d2225);

const STEEL: f64 = rgb(0x62696b);

const LIGHT: f64 = rgb(0xb0b8b9);

fn coupler_detail(m: &CoachMesh, f: &TrainSpec, x: f64, y: f64, z: f64) {
    let front = flat_at(z);
    m.ring_with(ALLOY, rgb(0x9e9c93), &front, x, y, 0.317, 0.236, 0.023, 0.025, &flat_at(z - 0.008), js::max(0.001, 0.023 - 0.025), 5.);
    m.ring(TRIM, rgb(0x45494a), &flat_at(z - 0.009), x, y, 0.265, 0.187, 0.016, 0.009);
    for d in SIDES {
        for k in SIDES {
            m.rod(
                TRIM,
                rgb(0x171d1f),
                [x + d * 0.131, y + k * 0.085, z - 0.009],
                [x + d * 0.131, y + k * 0.085, z - 0.016],
                0.0145,
                10.,
                0.0145,
                true,
            );
            m.rod(ALLOY, rgb(0x90908b), [x + d * 0.131, y + k * 0.085, z - 0.016], [x + d * 0.131, y + k * 0.085, z - 0.02], 0.008, 6., 0.008, true);
        }
        let px = x + d * 0.251;
        m.housing(TRIM, rgb(0x64696a), [px, y - 0.029, z + 0.188], [0.077, 0.202, 0.126], 0.016, 'z', 4.);
        m.rod(TRIM, rgb(0x7c7c7a), [px, y - 0.03, z + 0.112], [px, y - 0.03, z + 0.096], 0.035, 9., 0.035, true);
        m.rod(ALLOY, rgb(0xa5a5a3), [px, y - 0.03, z + 0.098], [px, y - 0.03, z + 0.086], 0.019, 6., 0.019, true);
        m.rod(TRIM, rgb(0x6c797a), [x, y - 0.183, z + 0.149], [px, y - 0.183, z + 0.149], 0.024, 8., 0.024, true);
        let q = |a: f64, b: f64, c: f64| [d * a + x, y + b, z + c];
        // Compressed-air pipes, gladhands and the restrained jumper cables.
        m.tube(
            RUBBER,
            rgb(0x222624),
            &[
                q(0.292, 0.086, 0.366),
                q(0.319, -0.043, 0.31),
                q(0.374, -0.161, 0.29),
                q(0.459, -0.208, 0.28),
                q(0.556, -0.213, 0.29),
                q(0.623, -0.172, 0.306),
                q(0.651, -0.06, 0.318),
                q(0.66, 0.083, 0.26),
            ],
            0.017,
            7.,
            false,
        );
        m.rod(TRIM, rgb(0x86817b), q(0.669, 0.037, 0.261), q(0.666, -0.033, 0.295), 0.033, 8., 0.033, true);
        m.rod(ALLOY, rgb(0x585d5e), q(0.429, 0.087, 0.277), q(0.436, -0.131, 0.266), 0.025, 7., 0.025, true);
        m.rod(ENAMEL, if d > 0. { rgb(0x9e3321) } else { rgb(0x837b58) }, q(0.427, 0.037, 0.268), q(0.532, 0.013, 0.292), 0.012, 8., 0.012, true);
        let a = d * 0.775;
        m.housing(ALLOY, rgb(0x5c6569), [a, y - 0.041, z + 0.208], [0.223, 0.176, 0.117], 0.011, 'z', 4.);
        m.round(TRIM, rgb(0x292d2e), &flat_at(z + 0.141), a, y - 0.039, 0.173, 0.119, 0.012, 5.);
        for i in js::range(0., 3.) {
            m.box_(ALLOY, rgb(0x6f797b), [a, y - 0.067 + i * 0.03, z + 0.13], [0.151, 0.009, 0.011]);
        }
        for k in SIDES {
            for t in SIDES {
                m.rod(
                    ALLOY,
                    rgb(0x8c8c82),
                    [a + k * 0.096, y - 0.045 + t * 0.06, z + 0.141],
                    [a + k * 0.096, y - 0.045 + t * 0.06, z + 0.131],
                    0.007,
                    6.,
                    0.007,
                    true,
                );
            }
        }
        m.box_(TRIM, rgb(0x454d4a), [d * 0.551, y + 0.118, z + 0.284], [0.493, 0.044, 0.047]);
    }
    m.rod(ALLOY, rgb(0x98927f), [x + 0.011, y, z - 0.141], [x + 0.018, y, z - 0.159], 0.042, 10., 0.039, true);
    m.rod(RUBBER, rgb(0x15181a), [x + 0.018, y, z - 0.159], [x + 0.019, y, z - 0.16], 0.026, 10., 0.026, true);
    m.housing(TRIM, rgb(0x686f70), [x, y - 0.182, z + 0.053], [0.298, 0.094, 0.081], 0.013, 'z', 4.);
    m.housing(ALLOY, LIGHT, [x, y - 0.185, z + 0.009], [0.261, 0.068, 0.022], 0.009, 'z', 4.);
    for i in js::range(0., 9.) {
        m.box_(TRIM, rgb(0x333b3e), [x - 0.11 + i * 0.0275, y - 0.185, z - 0.003], [0.011, 0.035, 0.006]);
    }
    if f.code == "G" || f.code == "M" {
        for d in SIDES {
            m.box_(TRIM, rgb(0x494e4d), [d * 1.083, y - 0.041, z + 0.497], [0.168, 0.19, 0.313]);
            m.housing(ALLOY, rgb(0x9a9c98), [d * 1.083, y - 0.078, z + 0.32], [0.183, 0.132, 0.057], 0.009, 'z', 4.);
            m.ring(TRIM, rgb(0x515151), &flat_at(z + 0.287), d * 1.083, y - 0.078, 0.152, 0.112, 0.009, 0.007);
            for k in SIDES {
                for t in SIDES {
                    m.rod(
                        TRIM,
                        rgb(0x363939),
                        [d * 1.083 + k * 0.065, y - 0.078 + t * 0.042, z + 0.29],
                        [d * 1.083 + k * 0.065, y - 0.078 + t * 0.042, z + 0.283],
                        0.008,
                        6.,
                        0.008,
                        true,
                    );
                }
            }
        }
    }
}

fn bogie(m: &CoachMesh, f: &TrainSpec, z: f64) {
    let r = if f.code == "E" {
        0.305
    } else if f.code == "Kk" {
        0.33
    } else {
        0.402
    };
    let width = f.gauge / 2. + 0.031;
    let spacing = if f.code == "E" { 0.953 } else { 1.052 };
    let y = f.floor - 0.326;
    let n = if m.detailed { 22. } else { 10. };
    m.box_(TRIM, FRAME, [0., y - 0.06, z], [1.701, 0.147, 0.388]);
    for end in SIDES {
        let zz = z + spacing * end;
        m.rod(TRIM, FRAME, [-width - 0.12, r, zz], [width + 0.12, r, zz], 0.101, 8., 0.101, true);
        for d in SIDES {
            let x = d * width;
            let p = |offset: f64| [x + d * offset, r, zz];
            m.rod(TRIM, rgb(0x353a3c), p(-0.072), p(0.07), r, n, r, true);
            m.rod(CHROME, STEEL, p(-0.047), p(0.076), r + 0.002, n, r + 0.002, false);
            m.rod(TRIM, STEEL, p(-0.078), p(-0.048), r + 0.017, n, r + 0.006, false);
            m.rod(RUBBER, rgb(0x252728), p(0.069), p(0.084), r * 0.778, n, r * 0.778, true);
            m.rod(TRIM, FRAME, p(0.077), p(0.198), r * 0.433, 10., r * 0.433, true);
            m.box_(ENAMEL, rgb(0x4c5051), [x + d * 0.167, r, zz], [0.196, 0.204, 0.349]);
            m.rod(TRIM, STEEL, p(0.225), p(0.278), 0.115, 9., 0.115, true);
            if m.detailed {
                for i in js::range(0., 6.) {
                    let a = i * js::PI / 3.;
                    m.rod(
                        ALLOY,
                        rgb(0x939a9a),
                        [x + d * 0.28, r + 0.074 * js::cos(a), zz + 0.074 * js::sin(a)],
                        [x + d * 0.293, r + 0.074 * js::cos(a), zz + 0.074 * js::sin(a)],
                        0.011,
                        6.,
                        0.011,
                        true,
                    );
                }
                let near = zz - end * 0.239;
                m.box_(TRIM, rgb(0x30393c), [x + d * 0.155, r + 0.077, near], [0.162, 0.196, 0.131]);
                m.tube(
                    TRIM,
                    rgb(0x515659),
                    &[
                        [x + d * 0.281, r, zz],
                        [x + d * 0.289, r - 0.11, zz - end * 0.048],
                        [x + d * 0.298, r - 0.137, near],
                        [x + d * 0.281, r + 0.014, near - end * 0.14],
                    ],
                    0.012,
                    5.,
                    false,
                );
            }
        }
    }
    for d in SIDES {
        let x = d * (width + 0.157);
        m.box_(ENAMEL, FRAME, [x, y - 0.092, z], [0.173, 0.152, 2. * spacing + 0.427]);
        m.rod(RUBBER, rgb(0x181a1b), [x, y - 0.063, z], [x, y + 0.103, z], 0.242, 11., 0.242, true);
        if m.detailed {
            for j in js::range(0., 4.) {
                m.rod(TRIM, STEEL, [x, y - 0.117 + j * 0.051, z], [x, y - 0.098 + j * 0.051, z], 0.249, 11., 0.249, false);
            }
            m.rod(TRIM, rgb(0x474847), [x + d * 0.127, y - 0.22, z - 0.623], [x + d * 0.127, y - 0.215, z + 0.617], 0.042, 7., 0.042, true);
            m.rod(TRIM, rgb(0x999c99), [x + d * 0.149, y - 0.21, z - 0.142], [x + d * 0.148, y - 0.205, z + 0.217], 0.059, 7., 0.059, true);
        }
        if f.wire == 0. {
            m.box_(TRIM, rgb(0x51595d), [d * (width + 0.248), r - 0.06, z], [0.328, 0.193, 0.446]);
            m.box_(CHROME, rgb(0xb1aea1), [d * (width + 0.447), r - 0.166, z], [0.144, 0.036, 0.523]);
        }
    }
}

// Low-floor 12-600: two independent cheek mouldings and an exposed,
// unpainted drawhead. The nose tip and rail clearances retain their envelope.
fn oedo_gear(m: &CoachMesh, f: &TrainSpec, g: &CarSpace) {
    let z = -f.length / 2.;
    let base = f.floor - 0.225;
    let y = base - 0.066;
    let lip = Finish::new([0.27, 0.14, 0.72, 1.]);
    let lacquer = Finish::new([0.24, 0.12, 0.55, 1.]);
    let casting = Finish::new([0.35, 0.46, 0.72, 2.]);
    let machined = Finish::new([0.29, 0.43, 0.89, 2.]);
    let grey = rgb(0xaaa99e);
    let bright = rgb(0xe6e3d7);
    let width = g.half - 0.026;
    let metal = flat_at(z - 0.15);
    // The recessed transom is behind the painted pieces and does not bridge
    // their lower edges. Keep the central underside open to the track.
    m.box_(TRIM, rgb(0x23272a), [0., base - 0.043, z + 0.458], [2.16, 0.184, 0.323]);
    m.box_(RUBBER, rgb(0x17181b), [0., base - 0.078, z + 0.302], [0.84, 0.146, 0.183]);
    for d in SIDES {
        // Cross sections along the curved front, folded over the top shelf and
        // closed on the inner edge. The inboard cut is visibly raked in front view.
        let row = |height: f64, inboard: f64, sweep: f64, shrink: f64| {
            vec![
                [d * inboard, height, z + sweep + 0.022],
                [d * (inboard + 0.019), height, z + sweep + 0.003],
                [d * 0.721, height, z + sweep + 0.025],
                [d * (0.965 - shrink * 0.5), height, z + sweep + 0.061],
                [d * (1.062 - shrink), height, z + sweep + 0.106],
                [d * (1.152 - shrink), height, z + sweep + 0.184],
                [d * (1.194 - shrink), height, z + sweep + 0.289],
                [d * (width - shrink), height, z + sweep + 0.476],
            ]
        };
        let shelf = row(base - 0.06, 0.512, 0.145, 0.012);
        let top = row(base - 0.059, 0.495, 0.038, 0.);
        let bevel = row(base - 0.08, 0.474, 0.018, 0.);
        let foot = row(0.202, 0.401, 0.072, 0.043);
        let bottom = row(0.177, 0.419, 0.086, 0.049);
        let bottom_back = row(0.177, 0.448, 0.232, 0.06);
        m.loft(lip, rgb(0xe95591), &shelf, &top, false);
        m.loft(lip, rgb(0xf769a2), &top, &bevel, false);
        m.loft(lacquer, rgb(0xd13976), &bevel, &foot, false);
        m.loft(lacquer, rgb(0xa6255b), &foot, &bottom, false);
        m.loft(PAINT, rgb(0x67203f), &bottom, &bottom_back, false);
        m.loft(TRIM, rgb(0x372336), &bottom_back, &shelf, false);
        let edges = [shelf, top, bevel, foot, bottom, bottom_back];
        for index in [0., 7.] {
            let outer = edges.iter().map(|s| s[index as usize]).collect::<Vec<_>>();
            for k in js::range(1., outer.len() as f64 - 1.) {
                m.tri(lacquer, rgb(0x8a2147), outer[0], outer[k as usize], outer[(k + 1.) as usize]);
            }
        }
        // Thin black expansion joint below the cab's body-colour chin.
        let gasket = row(base - 0.046, 0.463, 0.139, 0.011);
        m.loft(
            RUBBER,
            rgb(0x141517),
            &gasket,
            &gasket.iter().copied().map(|[x, _, depth]| [x, base + 0.006, depth - 0.002]).collect::<Vec<_>>(),
            false,
        );
        m.rod(casting, rgb(0x938f82), [d * 0.168, y - 0.088, z + 0.086], [d * 0.428, y - 0.046, z + 0.226], 0.022, 8., 0.022, true);
        m.rod(TRIM, rgb(0x393b3a), [d * 0.363, y + 0.018, z + 0.223], [d * 0.403, y + 0.096, z + 0.296], 0.026, 8., 0.026, true);
    }
    // Rectangular cast shell, open mouth and a bright tapered locking horn.
    m.housing(casting, grey, [0., y, z + 0.085], [0.348, 0.234, 0.459], 0.022, 'z', 4.);
    m.housing(machined, rgb(0xd5d2c6), [0., y + 0.107, z + 0.061], [0.379, 0.041, 0.393], 0.015, 'y', 4.);
    m.box_(RUBBER, rgb(0x1b1e20), [0., y, z - 0.142], [0.281, 0.174, 0.017]);
    m.ring_with(machined, bright, &metal, 0., y, 0.349, 0.242, 0.024, 0.027, &flat_at(z - 0.159), 0.017, 6.);
    m.ring(TRIM, rgb(0x535454), &flat_at(z - 0.16), 0., y, 0.291, 0.185, 0.014, 0.009);
    m.rod(casting, rgb(0xb6b3a6), [0.041, y, z - 0.14], [0.038, y, z - 0.196], 0.091, 16., 0.081, true);
    m.rod(machined, bright, [0.038, y, z - 0.196], [-0.014, y - 0.011, z - 0.303], 0.081, 18., 0.043, true);
    m.rod(casting, rgb(0xafa99d), [-0.014, y - 0.011, z - 0.303], [-0.014, y - 0.011, z - 0.31], 0.043, 16., 0.037, true);
    m.rod(RUBBER, DARK, [-0.014, y - 0.011, z - 0.309], [-0.014, y - 0.011, z - 0.31], 0.022, 12., 0.022, true);
    m.housing(TRIM, rgb(0x3a3a38), [0., y - 0.134, z + 0.027], [0.291, 0.099, 0.33], 0.013, 'z', 4.);
    m.housing(casting, rgb(0xb2afa6), [0., y - 0.211, z + 0.013], [0.478, 0.147, 0.327], 0.014, 'z', 4.);
    m.ring(machined, rgb(0xd9d6ce), &flat_at(z - 0.154), 0., y - 0.211, 0.471, 0.145, 0.009, 0.013);
    m.round(casting, rgb(0x9e9c94), &flat_at(z - 0.152), 0., y - 0.211, 0.44, 0.114, 0.007, 5.);
    if !m.detailed {
        return;
    }
    for d in SIDES {
        m.rod(machined, rgb(0xd3cdc1), [d * 0.204, y - 0.139, z - 0.113], [d * 0.204, y - 0.102, z - 0.113], 0.021, 8., 0.021, true);
        m.rod(TRIM, rgb(0x454545), [d * 0.204, y - 0.101, z - 0.113], [d * 0.204, y - 0.093, z - 0.113], 0.011, 6., 0.011, true);
        m.box_(casting, rgb(0xc4c2b8), [d * 0.123, y + 0.135, z + 0.059], [0.024, 0.018, 0.38]);
        for t in SIDES {
            m.rod(TRIM, rgb(0x64625b), [d * 0.147, y + t * 0.095, z - 0.156], [d * 0.147, y + t * 0.095, z - 0.166], 0.011, 7., 0.011, true);
            m.rod(
                TRIM,
                rgb(0x51514e),
                [d * 0.202, y - 0.211 + t * 0.048, z - 0.147],
                [d * 0.202, y - 0.211 + t * 0.048, z - 0.16],
                0.008,
                6.,
                0.008,
                true,
            );
        }
    }
    m.rod(TRIM, rgb(0x323633), [0.032, y + 0.069, z - 0.206], [0.018, y + 0.051, z - 0.274], 0.011, 7., 0.011, true);
    m.rod(TRIM, rgb(0x323633), [-0.038, y - 0.028, z - 0.23], [-0.051, y - 0.015, z - 0.265], 0.013, 7., 0.013, true);
    for i in js::range(0., 6.) {
        let x = -0.147 + i * 0.06;
        m.box_(casting, rgb(0x8b8981), [x, y - 0.212, z - 0.154], [0.041, 0.035, 0.005]);
    }
}

fn end_gear(m: &CoachMesh, f: &TrainSpec, g: &CarSpace) {
    // These cab ends include their own exposed or recessed coupling equipment.
    if matches!(&*f.code, "K2" | "K3" | "K4" | "K6" | "K7" | "K8" | "K9" | "Kc" | "Kd" | "Kf" | "Kg" | "Kh" | "Ki" | "Ke" | "KeX") {
        return;
    }
    if f.code == "E" {
        oedo_gear(m, f, g);
        return;
    }
    let base = f.floor - 0.225;
    let front = -f.length / 2.;
    // The head of Incheon Line 1 is inside its well.
    let (front, y) = if f.code == "Ka" { (front + 0.26, base - 0.02) } else { (front, base - 0.107) };
    if f.code == "K1" {
        return korail_apron(m, f, front, y);
    }
    m.box_(TRIM, DARK, [0., y + 0.013, front + 0.321], [if f.code == "Ka" || f.code == "Kb" { 0.59 } else { 1.574 }, 0.26, 0.521]);
    if !"GME".contains(&*f.code) && f.code != "Ka" && f.code != "Kb" && f.code != "Kl" && f.code != "Km" {
        m.box_(RUBBER, rgb(0x090e13), [0., y - 0.186, front + 0.528], [1.841, 0.59, 0.128]);
    }
    m.box_(TRIM, FRAME, [0., y, front + 0.066], [0.417, 0.302, 0.241]);
    m.box_(TRIM, rgb(0x777d7c), [0., y, front - 0.025], [0.332, 0.265, 0.231]);
    let near = front - 0.15;
    if m.detailed && f.code != "K5" {
        coupler_detail(m, f, 0., y, near);
    }
    m.ring(ALLOY, rgb(0x9f9e96), &flat_at(near), 0., y, 0.334, 0.255, 0.029, 0.037);
    m.round(RUBBER, rgb(0x161719), &flat_at(near + 0.005), 0., y, 0.279, 0.196, 0.019, 5.);
    m.rod(TRIM, rgb(0x888780), [-0.062, y, near], [0.018, y, near - 0.149], 0.077, 8., 0.041, true);
    m.box_(CHROME, STEEL, [0.086, y - 0.033, near - 0.028], [0.085, 0.086, 0.089]);
    m.box_(TRIM, rgb(0x6a7175), [0., y - 0.196, front - 0.037], [0.331, 0.099, 0.157]);
    if f.code == "K5" {
        return woojin_gear(m, f, front, y);
    }
    if f.code == "Ka" || f.code == "Kb" {
        return;
    }
    let width = g.half - 0.044;
    for d in SIDES {
        for k in SIDES {
            m.rod(TRIM, DARK, [0.13 * d, y + k * 0.087, near], [0.13 * d, y + k * 0.087, near - 0.013], 0.018, 6., 0.018, true);
        }
        m.box_(TRIM, STEEL, [d * 0.455, y + 0.036, front + 0.23], [0.14, 0.188, 0.12]);
        m.tube(
            TRIM,
            rgb(0x555e5e),
            &[
                [d * 0.423, y + 0.112, front + 0.232],
                [d * 0.435, y - 0.133, front + 0.198],
                [d * 0.404, y - 0.166, front + 0.187],
                [d * 0.344, y - 0.17, front + 0.184],
            ],
            0.021,
            7.,
            false,
        );
        m.box_(ENAMEL, rgb(0x848b87), [d * 0.791, y - 0.023, front + 0.209], [0.219, 0.197, 0.164]);
        if f.code == "G" || f.code == "M" {
            m.box_(TRIM, FRAME, [d * (width - 0.168), base - 0.147, front + 0.397], [0.241, 0.226, 0.212]);
            m.box_(ENAMEL, rgb(0x737c81), [d * (width - 0.168), base - 0.185, front + 0.304], [0.186, 0.13, 0.064]);
            if f.code == "M" {
                m.box_(PAINT, f.body, [d * 0.788, base - 0.047, front + 0.237], [0.896, 0.096, 0.167]);
                m.box_(TRIM, rgb(0x1b2221), [d * 0.781, base + 0.028, front + 0.127], [0.931, 0.019, 0.016]);
            }
            continue;
        }
        if f.code == "Km" {
            // Open steps below each corner (61a-8gp01.jpg).
            for q in SIDES {
                m.box_(TRIM, DARK, [d * (0.86 + q * 0.17), base - 0.27, front + 0.5], [0.025, 0.54, 0.24]);
            }
            for k in [0.17, 0.35, 0.53] {
                m.box_(TRIM, rgb(0x4a4d50), [d * 0.86, base - k, front + 0.5], [0.34, 0.02, 0.24]);
            }
        }
        if f.code == "Kl" || f.code == "Km" {
            continue;
        }
        // Plow/skirt is open at the coupler and follows the front corner taper.
        let bottom = if f.code == "E" { 0.206 } else { 0.185 };
        let top = base - 0.051;
        let shape = [
            [d * 0.575, top, front + 0.184],
            [d * (width - 0.125), top, front + 0.272],
            [d * width, top, front + 0.451],
            [d * (width - 0.011), top, front + 0.988],
        ];
        let end = [
            [d * 0.407, bottom + 0.145, front + 0.281],
            [d * (width - 0.219), bottom + 0.139, front + 0.352],
            [d * (width - 0.051), bottom + 0.157, front + 0.55],
            [d * (width - 0.028), bottom + 0.194, front + 0.988],
        ];
        let lower = end.iter().copied().map(|[x, _, z]| [x, bottom, z + 0.01]).collect::<Vec<_>>();
        let color = if f.code == "E" {
            f.band
        } else if f.code == "C" {
            rgb(0x797e81)
        } else {
            rgb(0xb0b9bd)
        };
        m.loft(if f.code == "E" { PAINT } else { ALLOY }, color, &shape, &end, false);
        m.loft(if f.code == "E" { PAINT } else { ALLOY }, tint(color, 0.904), &end, &lower, false);
        m.loft(TRIM, rgb(0x373f42), &lower, &lower.iter().copied().map(|[x, y, z]| [x, y - 0.029, z + 0.005]).collect::<Vec<_>>(), false);
        m.quad(ALLOY, color, end[0], [0., bottom + 0.145, front + 0.281], [0., bottom, front + 0.291], lower[0], None, None, None);
        m.box_(TRIM, rgb(0x41494e), [d * 0.689, top - 0.141, front + 0.229], [0.014, 0.226, 0.013]);
        if m.detailed {
            // Access covers on the sheet-metal skirt follow the taper of each side.
            let cover = |u: f64, v: f64| [d * (0.871 + u + 0.136 * v), bottom + 0.331 + v, front + 0.260 + u * 0.118 - v * 0.245];
            m.ring(TRIM, rgb(0x484f54), &cover, 0., 0., 0.188, 0.195, 0.008, 0.006);
            for a in SIDES {
                for b in SIDES {
                    let p = cover(0.073 * a, 0.077 * b);
                    m.rod(TRIM, rgb(0x3c4345), p, [p[0], p[1], p[2] - 0.009], 0.0065, 7., 0.0065, true);
                }
            }
            m.ring(TRIM, rgb(0x3b4447), &side_at(d * (width - 0.03)), front + 0.747, top - 0.208, 0.211, 0.229, 0.014, 0.011);
        }
    }
}

fn connector(m: &CoachMesh, f: &TrainSpec, z: f64, sign: f64) {
    if f.code == "Kj" {
        return bare_end(m, f, z, sign);
    }
    let b = f.floor;
    let y = b + 0.96;
    // Keep the adjacent car visible through both open and glazed gangways.
    let open = f.code == "Ke" || walk_through(&f.code) || !saloon_profile(f).is_none();
    let fold = |mat: Finish, col: f64, at: f64, width: f64, height: f64, depth: f64| {
        if !open {
            return m.box_(mat, col, [0., y, at], [width, height, depth]);
        }
        let jamb = (width - 1.) / 2.;
        let head = y + height / 2.;
        let foot = y - height / 2.;
        for d in SIDES {
            m.box_(mat, col, [d * (0.5 + jamb / 2.), y, at], [jamb, height, depth]);
        }
        m.box_(mat, col, [0., (head + b + 1.97) / 2., at], [1., head - b - 1.97, depth]);
        m.box_(mat, col, [0., (foot + b + 0.02) / 2., at], [1., b + 0.02 - foot, depth]);
    };
    fold(RUBBER, rgb(0x202528), z + sign * 0.139, 1.303, 2.04, 0.284);
    for i in js::range(0., 4.) {
        fold(TRIM, rgb(0x353b3e), z + sign * (0.033 + i * 0.049), 1.321, 2.087, 0.023);
    }
    m.box_(TRIM, FRAME, [0., b - 0.211, z + sign * 0.18], [0.333, 0.242, 0.4]);
    for d in SIDES {
        m.box_(RUBBER, rgb(0x1b2225), [d * (f.width / 2. - 0.067), b + 0.733, z + sign * 0.093], [0.069, 1.841, 0.23]);
    }
}

pub fn equipment(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, cab: bool) {
    let b = f.floor;
    let L = f.length;
    // The tall tyres of the U Line pass beside its frame.
    let wide = if f.code == "Kj" { 1.3 } else { f.width - 0.106 };
    m.box_(TRIM, FRAME, [0., b - 0.198, (g.shoulder + g.back) / 2.], [wide, 0.182, g.back - g.shoulder]);
    if f.code == "Kj" || f.code == "Kn" {
        rubber_equipment(m, f);
        connector(m, f, g.back, 1.);
        if !cab {
            connector(m, f, g.front, -1.);
        }
        return;
    }
    if f.code == "Kk" {
        // A single ART car has an outward-facing end on both sides, no gangway.
        for d in SIDES {
            let z = d * (L / 2. - 2.75);
            bogie(m, f, z);
            m.box_(TRIM, rgb(0x373d41), [0., 0.191, z], [0.692, 0.342, 1.634]);
            m.box_(ALLOY, rgb(0x686963), [0., 0.003, z], [0.591, 0.038, 1.518]);
            m.housing(ALLOY, rgb(0xc9cdcd), [0., f.height + 0.063, d * 4.12], [1.85, 0.21, 3.844], 0.103, 'z', 4.);
            m.box_(TRIM, rgb(0x626767), [d * 0.979, f.height + 0.03, d * 4.12], [0.124, 0.098, 3.205]);
        }
        m.box_(TRIM, STEEL, [0., 0.523, 0.], [2.691, 0.305, L - 8.807]);
        return;
    }
    if m.distant {
        m.box_(TRIM, rgb(0x40474b), [0., b - 0.411, 0.], [f.width - 0.419, 0.372, L - 7.5]);
        let radius = if f.code == "E" { 0.305 } else { 0.398 };
        for d in SIDES {
            let center = d * (L / 2. - 2.87);
            m.box_(TRIM, rgb(0x383c40), [0., b - 0.386, center], [1.83, 0.277, 2.847]);
            for v in SIDES {
                for s in SIDES {
                    let x = s * (f.gauge / 2. + 0.023);
                    let z = center + v * 0.998;
                    m.rod(TRIM, rgb(0x272a2b), [x - 0.078, radius, z], [x + 0.078, radius, z], radius, 8., radius, true);
                }
            }
        }
        if f.code == "Ke" {
            connector(m, f, g.back, 1.);
        } else {
            m.box_(RUBBER, DARK, [0., b + 0.876, g.back + 0.18], [1.408, 2.196, 0.44]);
        }
        if cab {
            end_gear(m, f, g);
        }
        if js::truthy(f.wire) && f.code != "E" {
            m.box_(TRIM, STEEL, [0., f.height + 0.111, 0.], [1.492, 0.337, 5.432]);
        }
        return;
    }
    for d in SIDES {
        bogie(m, f, (L / 2. - (if L < 18. { 2.627 } else { 3.036 })) * d);
        let end = L / 2. - if f.number == "311047" { 0.52 } else { 0.3355 };
        let start = if g.shoulder > g.front { g.shoulder } else { -end };
        m.box_(TRIM, DARK, [(g.half - 0.16) * d, b - 0.221, (start + end) / 2.], [0.19, 0.143, end - start]);
    }
    let packs = if L < 18. { 4. } else { 5. };
    for j in js::range(0., packs) {
        let z = (j - (packs - 1.) / 2.) * 1.62;
        for d in SIDES {
            let x = d * (g.half - 0.463);
            let hh = if f.code == "E" { 0.263 } else { 0.409 };
            let color = vec![rgb(0x74797c), rgb(0x454c52), rgb(0x989b98), rgb(0x666e71)][((j + (if d > 0. { 0. } else { 2. })) % 4.) as usize];
            m.box_(ENAMEL, color, [x, b - 0.255 - hh / 2., z], [0.668, hh, 1.495]);
            let outside = d * (g.half - 0.119);
            m.box_(TRIM, tint(color, 0.826), [outside, b - 0.244 - hh / 2., z], [0.032, hh * 0.809, 1.392]);
            if !m.detailed {
                continue;
            }
            if j % 2. == 0. {
                for k in js::range(0., 17.) {
                    m.box_(TRIM, rgb(0x22292e), [outside + d * 0.023, b - 0.251 - hh / 2., z - 0.429 + k * 0.055], [0.023, hh * 0.56, 0.021]);
                }
            } else {
                m.box_(TRIM, rgb(0x282e30), [outside + d * 0.024, b - 0.223 - hh / 2., z + 0.281], [0.019, 0.042, 0.165]);
                for e in SIDES {
                    m.box_(ALLOY, rgb(0xa1a9a9), [outside + d * 0.019, b - 0.205 - hh / 2., z + e * 0.571], [0.029, 0.082, 0.074]);
                }
            }
        }
    }
    connector(m, f, g.back, 1.);
    if cab {
        end_gear(m, f, g);
    } else {
        connector(m, f, g.front, -1.);
    }
    if js::truthy(f.wire) {
        if f.code == "K1" {
            let legacy = f.number == "5111" || f.number == "311047";
            let first = if legacy { -6.83 } else { -7.78 };
            for z in (if cab { vec![first, -1.01, 5.96] } else { vec![-4.67, 4.67] }).iter().copied() {
                let height = if legacy { 0.382 } else { 0.515 };
                let unit = if legacy { rgb(0x9e9d99) } else { rgb(0xe3e4e2) };
                // The one behind the cab is lower than the others.
                let (height, half) = if z == first { (height - 0.07, 1.12) } else { (height, 1.3735) };
                let kit = Unit { cover: unit, ribs: if legacy { rgb(0x8f8f8b) } else { rgb(0xa3a6a8) }, width: if f.number == "5111" { 1.645 } else if legacy { 1.9 } else { 2. }, height };
                air_conditioner(m, &kit, f.height - 0.074, [z - half, z + half], false);
                if z == first {
                    m.rod(TRIM, rgb(0xa99d85), [0., f.height - 0.065, z - 1.591], [0., f.height + 0.102, z - 1.591], 0.085, 16., 0.085, true);
                    m.rod(ALLOY, rgb(0x9c9994), [0., f.height + 0.102, z - 1.591], [0., f.height + 0.124, z - 1.591], 0.067, 10., 0.067, true);
                    if f.number == "312025" && !m.distant {
                        // White aerials at the front corners of the roof.
                        for d in SIDES {
                            for (x, at) in [(0.72, -L / 2. + 0.62), (1.12, -L / 2. + 1.55)] {
                                let foot = f.height - if x > 1. { 0.1 } else { 0.05 };
                                m.box_(PAINT, rgb(0xd9dbd8), [d * x, foot + 0.035, at], [0.2, 0.07, 0.24]);
                                m.rod(PAINT, rgb(0xe3e4e1), [d * x, foot + 0.07, at], [d * x, foot + 0.22, at], 0.055, 12., 0.02, true);
                            }
                        }
                    }
                }
            }
            return;
        }
        // The six-car sets of the Sinjeong branch are of another make.
        if f.code == "K2" && f.count != 6. {
            return super::rooftop::line_two_roof(m, f, cab);
        }
        if f.code == "K5" {
            for s in SIDES {
                let z = 3.27 * s;
                m.housing(ALLOY, rgb(0xd8d9d5), [0., f.height + 0.087, z], [1.77, 0.291, 3.257], 0.107, 'x', 4.);
                for d in SIDES {
                    let x = 0.89 * d;
                    m.box_(TRIM, rgb(0x373e43), [x, f.height + 0.111, z], [0.018, 0.13, 1.719]);
                    for k in js::range(0., 5.) {
                        m.box_(ALLOY, rgb(0xb1b4b3), [x * 1.012, f.height + 0.056 + k * 0.028, z], [0.018, 0.012, 1.73]);
                    }
                }
                if cab {
                    m.rod(
                        ALLOY,
                        rgb(0xb8b9b6),
                        [s * 0.68, f.height - 0.04, g.front + 0.424],
                        [s * 0.68, f.height + 0.107, g.front + 0.424],
                        0.043,
                        10.,
                        0.043,
                        true,
                    );
                }
            }
            return;
        }
        let low = f.code == "E";
        let y = f.height;
        for d in SIDES {
            let h = if low { 0.091 } else { 0.324 };
            if f.code == "K4" && cab {
                // Wider and nearer the cab than on the other cars, behind the small unit of the cab.
                let kit = Unit { cover: rgb(0xb9bfc2), ribs: rgb(0x8d827a), width: 2., height: 0.4 };
                air_conditioner(m, &kit, y - 0.05, [d * 3.65 - 1.85, d * 3.65 + 1.85], d > 0.);
                continue;
            }
            let z = d * 2.412;
            if f.code.starts_with('K') {
                let kit = Unit { cover: rgb(0xb9bcbc), ribs: rgb(0x8d9293), width: 1.6, height: h + 0.02 };
                air_conditioner(m, &kit, y - 0.05, [z - 1.63, z + 1.63], d > 0.);
                continue;
            }
            m.box_(TRIM, rgb(0x828687), [0., y + h / 2. - 0.031, z], [1.561, h, 3.261]);
            for s in SIDES {
                m.box_(TRIM, FRAME, [s * 0.781, y + h / 2. - 0.027, z], [0.021, h * 0.611, 2.813]);
            }
            for j in js::range(0., 2.) {
                let a = z + (j - 0.5) * 1.36;
                m.rod(RUBBER, DARK, [0., y + h - 0.022, a], [0., y + h - 0.006, a], 0.55, 15., 0.55, true);
                if m.detailed {
                    for k in js::range_to(-6., 6.) {
                        m.box_(TRIM, rgb(0x858a8b), [k * 0.083, y + h + 0.002, a], [0.026, 0.016, 1.07]);
                    }
                }
            }
        }
        if f.code == "K4" && cab {
            // Read from 4058 and from above on 4954.
            let kit = Unit { cover: rgb(0xa9afb2), ribs: rgb(0x8d827a), width: 1.23, height: 0.42 };
            air_conditioner(m, &kit, y - 0.04, [g.shoulder + 0.45, g.shoulder + 2.2], false);
            for d in SIDES {
                let at = [d * 0.64, g.shoulder + 0.2];
                m.box_(TRIM, rgb(0x8f9294), [at[0], y - 0.01, at[1]], [0.27, 0.05, 0.2]);
                m.rod(RUBBER, DARK, [at[0], y + 0.01, at[1]], [at[0], y + 0.11, at[1]], 0.075, 12., 0.05, true);
            }
        } else if cab {
            m.rod(ALLOY, rgb(0x909493), [0., y - 0.036, g.front + 0.735], [0., y + 0.16, g.front + 0.735], 0.05, 9., 0.05, true);
            m.box_(TRIM, rgb(0x737b7c), [0., y + 0.173, g.front + 0.735], [0.099, 0.06, 0.198]);
        }
    }
}

// Single-arm current collector. Supply shoe lines use bogie-mounted gear instead.
pub fn pantograph(m: &CoachMesh, f: &TrainSpec) {
    pantograph_parts([m; 4], f);
}

pub(super) fn pantograph_parts([m, lower, upper, shoe]: [&CoachMesh; 4], f: &TrainSpec) {
    let y = f.height;
    let z = -(f.length / 2. - 2.63);
    let top = f.wire;
    let [[_, by, bz], [_, ky, kz], [_, hy, hz]] = super::collector::hinges(f);
    for d in SIDES {
        for a in SIDES {
            m.rod(ENAMEL, rgb(0xe3ddd1), [d * 0.407, y - 0.032, z + a * 0.651], [d * 0.407, y + 0.145, z + a * 0.651], 0.064, 7., 0.064, true);
        }
        m.box_(TRIM, STEEL, [d * 0.407, y + 0.163, z], [0.066, 0.07, 1.669]);
        lower.rod(TRIM, FRAME, [d * 0.22, by, bz], [d * 0.22, ky, kz], 0.031, 7., 0.031, true);
        upper.rod(TRIM, STEEL, [d * 0.22, ky, kz], [d * 0.263, hy, hz], 0.022, 7., 0.022, true);
        let contact = -super::collector::shoe_offset(f.length) + d * 0.14;
        shoe.box_(TRIM, rgb(0x484342), [0., top - 0.023, contact], [1.511, 0.046, 0.066]);
        for k in SIDES {
            shoe.rod(TRIM, FRAME, [k * 0.75, top - 0.025, contact], [k * 0.925, top - 0.128, contact], 0.019, 6., 0.019, true);
        }
    }
    shoe.box_(ALLOY, STEEL, [0., top - 0.089, z + 0.173], [0.756, 0.069, 0.361]);
    m.rod(TRIM, FRAME, [-0.431, y + 0.201, z + 0.48], [0.431, y + 0.201, z + 0.48], 0.048, 8., 0.048, true);
}
