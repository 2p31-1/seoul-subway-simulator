//! src/train/agt.ts
#![allow(non_snake_case)]
use crate::js;
use crate::train::fleet::TrainSpec;
use crate::train::geometry::*;
use crate::train::util::*;

// The running paths and vertical guide faces use the same datum as the track
// in way.ts. These are model clearances in metres, not engineering drawings.
pub const PATH_X: f64 = 0.83;
pub const GUIDE_X: f64 = 1.22;
pub const GUIDE_Y: f64 = 0.23;

const STEEL: f64 = rgb(0x52585a);
const TREAD: f64 = rgb(0x26292c);

// A single steering axle and two transverse guide beams per bogie.
// VAL has independent hub drives, K-AGT a central drive and an axle casing.
pub fn rubber_bogie(m: &CoachMesh, f: &TrainSpec, z: f64) {
    let val = f.code == "Kj";
    let r = if val { 0.377 } else { 0.392 };
    let n = if m.distant {
        8.
    } else if m.detailed {
        24.
    } else {
        16.
    };
    let arm = if val { 0.69 } else { 0.77 };
    let roller = if val { 0.153 } else { 0.165 };
    let chassis = if val { rgb(0x333a3e) } else { rgb(0x52575b) };
    let y = f.floor - 0.263;
    m.box_(TRIM, chassis, [0., y - 0.111, z], [1.243, 0.215, 1.212]);
    if !val {
        m.rod(TRIM, STEEL, [-PATH_X, r, z], [PATH_X, r, z], 0.112, 10., 0.112, true);
        m.housing(ALLOY, rgb(0x595a58), [0., r, z], [0.725, 0.358, 0.574], 0.047, 'z', 4.);
    }
    for d in SIDES {
        let point = |off: f64| [d * (PATH_X + off), r, z];
        // Rounded shoulders and a recessed stamped rim. The crown of the
        // tyre is tangent to the running surface, with no steel wheel flange.
        m.rod(RUBBER, TREAD, point(-0.104), point(0.104), r, n, r, true);
        if !m.distant {
            m.rod(RUBBER, rgb(0x292b2e), point(0.104), point(0.142), r, n, r - 0.041, true);
            m.rod(RUBBER, rgb(0x1d1f23), point(0.142), point(0.152), r - 0.041, n, r - 0.105, true);
            for u in [-0.054, 0.0, 0.054] {
                m.rod(RUBBER, rgb(0x0e1012), point(u - 0.005), point(u + 0.005), r + 0.0003, n, r + 0.0003, false);
            }
        }
        m.rod(ALLOY, rgb(0x878988), point(0.101), point(0.157), r * 0.56, n, r * 0.56, true);
        m.rod(TRIM, chassis, point(0.158), point(0.171), r * 0.47, n, r * 0.47, true);
        m.rod(TRIM, rgb(0x7d8181), point(0.173), point(0.203), r * 0.255, n, r * 0.255, true);
        // Exposed silver hub and outer tie rod visible below the Sillim skirt.
        // https://www.sillimlrt.com/kr/img/sub04/sub040301_img01.jpg
        if !val && !m.distant {
            m.rod(ALLOY, rgb(0xb7b9b7), point(0.197), point(0.215), r * 0.41, n, r * 0.41, true);
            m.rod(TRIM, STEEL, point(0.215), point(0.24), r * 0.224, n, r * 0.224, true);
            for end in SIDES {
                m.rod(TRIM, STEEL, [d * 1.066, r + 0.082, z + end * 0.068], [d * 1.068, 0.331, z + end * 0.551], 0.039, 8., 0.039, true);
                m.rod(ALLOY, rgb(0x94999b), [d * 1.062, 0.331, z + end * 0.551], [d * 1.111, 0.331, z + end * 0.551], 0.063, 10., 0.063, true);
            }
        }
        if val {
            m.rod(TRIM, STEEL, point(-0.382), point(-0.087), 0.198, 12., 0.198, true);
        }
        if m.detailed {
            for j in js::range(0., 8.) {
                let angle = js::PI * j / 4.;
                let cy = r + 0.137 * js::cos(angle);
                let cz = z + 0.137 * js::sin(angle);
                let x = PATH_X + (if val { 0.167 } else { 0.215 });
                m.rod(CHROME, rgb(0xa5a6a9), [d * x, cy, cz], [d * (x + 0.017), cy, cz], 0.017, 6., 0.017, true);
            }
            m.rod(RUBBER, TREAD, [d * 0.494, y - 0.125, z], [d * 0.494, y + 0.044, z], 0.153, 12., 0.153, true);
            m.box_(TRIM, STEEL, [d * 0.581, r - 0.066, z], [0.118, 0.094, arm * 2.]);
        }
        let zz = z + arm * d;
        m.box_(TRIM, chassis, [0., GUIDE_Y + 0.105, zz], [2.158, 0.109, 0.188]);
        for s in SIDES {
            let x = s * (GUIDE_X - roller);
            let joint = |h: f64| [x, GUIDE_Y + h, zz];
            m.rod(RUBBER, TREAD, joint(-0.061), joint(0.061), roller, if m.distant { 8. } else { 16. }, roller, true);
            m.rod(ALLOY, STEEL, joint(-0.086), joint(0.169), 0.074, 10., 0.074, true);
            if m.distant {
                continue;
            }
            m.box_(TRIM, rgb(0x5a6163), [s * 0.895, GUIDE_Y - 0.078, zz], [0.421, 0.036, 0.135]);
            m.rod(ALLOY, rgb(0x8b8982), joint(0.168), joint(0.19), 0.042, 7., 0.042, true);
            m.rod(TRIM, STEEL, [s * 0.492, r + 0.081, z + d * 0.24], [s * 0.784, GUIDE_Y + 0.116, zz], 0.045, 7., 0.045, true);
            m.rod(TRIM, chassis, [s * 0.747, GUIDE_Y - 0.083, zz], [s * 0.747, GUIDE_Y + 0.149, zz], 0.052, 8., 0.052, true);
            if m.detailed {
                m.tube(
                    RUBBER,
                    rgb(0x282728),
                    &[[s * 0.57, 0.52, z + d * 0.36], [s * 0.739, 0.531, zz], [s * 0.93, 0.447, zz], [x, 0.389, zz]],
                    0.013,
                    6.,
                    false,
                );
            }
        }
    }
}

pub fn rubber_equipment(m: &CoachMesh, f: &TrainSpec) {
    let val = f.code == "Kj";
    let x = f.width / 2.;
    let b = f.floor;
    let axis = f.length / 2. - (if val { 2.195 } else { 1.755 });
    for d in SIDES {
        rubber_bogie(m, f, d * axis);
        // Cabinets are confined to the free space between guide beams.
        let packs = if val { 4. } else { 2. };
        let step = (axis - 1.04) * 2. / packs;
        for i in js::range(0., packs) {
            let z = step * (i - (packs - 1.) * 0.5);
            m.box_(TRIM, if js::truthy(i % 2.) { STEEL } else { rgb(0x606265) }, [d * (x - 0.386), b - 0.502, z], [0.556, 0.455, step - 0.038]);
            if m.distant {
                continue;
            }
            m.box_(ALLOY, if val { rgb(0x777979) } else { rgb(0x929490) }, [d * (x - 0.093), b - 0.472, z], [0.032, 0.314, step - 0.084]);
            for k in js::range(0., 6.) {
                m.box_(TRIM, rgb(0x414747), [d * (x - 0.071), b - 0.556 + k * 0.035, z], [0.016, 0.019, step * 0.68]);
            }
        }
        let xx = d * (x - 0.057);
        m.box_(
            if val { PAINT } else { TRIM },
            if val { rgb(0x2b323a) } else { rgb(0x4a4a47) },
            [xx, b - 0.278, 0.],
            [0.094, 0.157, f.length - 0.857],
        );
        if val {
            m.housing(PAINT, rgb(0xe4e5e1), [0., f.height - 0.024, 2.57 * d], [1.739, 0.438, 4.62], 0.146, 'z', 4.);
            for s in SIDES {
                for v in SIDES {
                    let z = 2.57 * d + v * 0.421;
                    m.box_(TRIM, rgb(0x757f80), [s * 0.869, f.height + 0.013, z], [0.017, 0.132, 0.688]);
                    if !m.distant {
                        for j in js::range(0., 4.) {
                            m.box_(ALLOY, rgb(0xbcbdba), [s * 0.88, f.height - 0.03 + j * 0.029, z], [0.011, 0.013, 0.692]);
                        }
                    }
                }
            }
        }
    }
}
