//! src/train/light-rail-interior.ts
#![allow(non_snake_case)]
use crate::js;
use crate::train::cushion_data::{BACK, PAN};
use crate::train::fleet::TrainSpec;
use crate::train::geometry::*;
use crate::train::printing::{PLACARD, SCREEN};
use crate::train::saloon_profile::{LightRail, has_long_bench, light_rail_profile};
use crate::train::shell::CarSpace;
use crate::train::util::*;

const SILVER: f64 = rgb(0xc8cccb);
const CREAM: f64 = rgb(0xe9e7df);
const BRUSHED: Finish = Finish::new([0.365, 0.74, 0.56, 2.]);

// The VAL, EverLine and airport maglev put their active displays on
// the end walls. There is no suspended TV across a light rail car.
pub fn light_rail_door(m: &CoachMesh, f: &TrainSpec, s: f64, z: f64) {
    let x = s * (f.width / 2. - 0.172);
    let y = f.floor + 2.061;
    m.box_(LINING, CREAM, [x + s * 0.025, y, z], [0.055, 0.359, f.door_width + 0.027]);
    if m.distant {
        return;
    }
    let show = matches!(f.code.as_bytes(), [b'K', b'l' | b'm' | b'n']);
    let map = f.code != "Km" && (f.code != "Kn" || s > 0.);
    let both = show && map;
    if show {
        let centre = if both { z - 0.374 } else { z };
        m.box_(RUBBER, rgb(0x31353b), [x, y, centre], [0.013, 0.262, 0.455]);
        m.sticker(MONITOR, SCREEN.door_lcd, &side_at(x - s * 0.008), centre, y, s * 0.431, 0.242);
    }
    if map {
        let width = if both { 0.708 } else { 1.19 };
        let centre = if both { z + 0.224 } else { z };
        m.box_(RAIL, SILVER, [x, y, centre], [0.011, width * 0.198 + 0.016, width + 0.016]);
        m.sticker(STICKER, PLACARD.strip, &side_at(x - s * 0.007), centre, y, s * width, width * 0.198);
    }
}

pub fn light_rail_ends(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, reverse: bool) {
    if !m.detailed {
        return;
    }
    let y = g.ceiling - 0.184;
    let code = &*f.code;
    let led = code == "Kj" || code == "Kk" || code == "Kn";
    let width = if led {
        if code == "Kk" {
            1.02
        } else {
            0.836
        }
    } else {
        0.403
    };
    let height = if led {
        if code == "Kk" {
            0.182
        } else {
            0.096
        }
    } else {
        0.227
    };
    let rect = if code == "Kj" || code == "Kk" {
        SCREEN.travel
    } else if code == "Kn" || code == "Kl" {
        SCREEN.door_ad
    } else {
        SCREEN.door_lcd
    };
    for s in SIDES {
        let z = if s > 0. { g.cab_back + 0.085 } else { g.back - 0.11 };
        m.box_(LINING, rgb(0xd5d9d3), [0., y, z], [width + 0.206, 0.328, 0.105]);
        m.box_(RUBBER, rgb(0x202729), [0., y, z + s * 0.054], [width + 0.041, height + 0.035, 0.015]);
        let face = flat_at(z + s * 0.063);
        m.sticker(MONITOR, rect, &face, 0., y, s * width, height);
        if code == "Kp" {
            for d in SIDES {
                let q = d * (width / 2. + 0.044);
                m.fill(if reverse { REAR_LAMP } else { DOOR_LAMP }, rgb(0xe69437), &face, &[[q, y - 0.044], [q + d * 0.036, y], [q, y + 0.044]]);
            }
        }
    }
}

const SHELL: [UV; 12] = [
    [0.123, 0.362],
    [0.572, 0.362],
    [0.603, 0.375],
    [0.623, 0.403],
    [0.619, 0.434],
    [0.598, 0.45],
    [0.538, 0.452],
    [0.3, 0.43],
    [0.244, 0.458],
    [0.212, 0.57],
    [0.168, 0.81],
    [0.122, 0.81],
];

// Reference carriages: https://2427junction.com/61a-8y110.jpg,
// 8u109.jpg, 8ui07.jpg, 8gp13.jpg, 8sl08.jpg and 8i111.jpg.
pub fn light_rail_bench(m: &CoachMesh, f: &TrainSpec, s: f64, mid: f64) {
    let LightRail { seat, count, pitch, .. } = light_rail_profile(&f.code).unwrap();
    let pt = |d: f64, y: f64, z: f64| [s * (f.width / 2. - d), f.floor + y, z];
    let val = f.code == "Kj";
    let ever = f.code == "Kk";
    let mag = f.code == "Kp";
    if !has_long_bench(&*f.code, s, mid, false) {
        if val {
            m.housing(GEL, seat, pt(0.185, 0.714, mid), [0.123, 0.134, 1.482], 0.046, 'x', 4.);
            for q in SIDES {
                m.rod(RAIL, SILVER, pt(0.236, 0.402, mid + q * 0.801), pt(0.236, 1.72, mid + q * 0.801), 0.017, 8., 0.017, true);
            }
        } else if mag {
            // Three double-sided transverse seats facing the ends of the maglev.
            for z in [mid - 1.18, mid, mid + 1.18] {
                m.housing(LINING, CREAM, pt(0.452, 0.193, z), [0.631, 0.37, 0.861], 0.112, 'y', 4.);
                m.housing(UPHOLSTERY, seat, pt(0.452, 0.406, z), [0.66, 0.105, 0.904], 0.103, 'y', 4.);
                m.housing(UPHOLSTERY, seat, pt(0.447, 0.658, z), [0.583, 0.486, 0.149], 0.056, 'z', 4.);
            }
        }
        return;
    }
    let width = count * pitch;
    let a = mid - width / 2.;
    let b = mid + width / 2.;
    let rack = f.width / 2. - 0.643;
    let handrail = js::min(0.571, f.width / 2. * 0.455) - 0.054;
    m.box_(RAIL, SILVER, pt(0.356, 0.312, mid), [0.458, 0.088, width]);
    if !m.detailed {
        m.box_(if ever { BRUSHED } else { UPHOLSTERY }, seat, pt(0.38, 0.409, mid), [0.467, 0.102, width]);
        m.box_(if ever { BRUSHED } else { UPHOLSTERY }, seat, pt(0.19, 0.623, mid), [0.134, 0.406, width]);
        return;
    }
    m.box_(RUBBER, rgb(0x414850), pt(0.306, 0.186, mid), [0.341, 0.234, width - 0.092]);
    for k in js::range(0., 6.) {
        m.box_(RAIL, SILVER, pt(0.485, 0.082 + k * 0.031, mid), [0.016, 0.019, width - 0.101]);
    }
    for k in js::range(0., count) {
        let z = a + (k + 0.5) * pitch;
        if ever || val {
            let material = if ever { BRUSHED } else { GEL };
            let section = |u: f64| {
                SHELL
                    .iter()
                    .copied()
                    .enumerate()
                    .map(|(i, [d, y])| {
                        let i = i as f64;
                        pt(d + (if i > 8. { 0.016 * u * u } else { 0. }), y + (if i > 4. && i < 9. { 0.021 * u * u } else { 0. }), z + u * pitch / 2.)
                    })
                    .collect::<Vec<_>>()
            };
            for j in js::range(-2., 2.) {
                m.loft(material, seat, &section(j / 2.), &section((j + 1.) / 2.), true);
            }
            if ever {
                m.round(BRUSHED, rgb(0x9ea6a8), &(|u: f64, v: f64| pt(0.201 - 0.184 * v, 0.64 + v, z + u)), 0., 0., pitch - 0.056, 0.322, 0.16, 5.);
            }
        } else {
            let pink = !mag && k == (if s == 1. { 0. } else { count - 1. });
            for pad in [PAN, BACK] {
                m.upholstered_pad(pad, if pink { rgb(0xcb4f82) } else { seat }, s, f.width / 2., f.floor, z - pitch / 2., z + pitch / 2.);
            }
            if pink {
                m.sticker(STICKER, PLACARD.maternity_floor, &(|u: f64, v: f64| pt(0.817 + v, 0.006, z - s * u)), 0., 0., 0.42, 0.36);
            }
        }
    }
    for q in SIDES {
        let z = if q < 0. { a } else { b };
        if !ever && !val && !mag {
            m.housing(LINING, CREAM, pt(0.356, 0.358, z + q * 0.024), [0.489, 0.365, 0.046], 0.055, 'z', 4.);
            m.rod(RAIL, SILVER, pt(0.119, 0.726, z), pt(0.584, 0.726, z), 0.014, 8., 0.014, true);
        }
        m.tube(
            RAIL,
            SILVER,
            &[
                pt(0.12, 0.674, z),
                pt(0.532, 0.674, z),
                pt(0.584, 0.717, z),
                pt(0.594, 1.462, z),
                pt(0.549, 1.657, z),
                pt(f.width / 2. - handrail, 1.89, z),
            ],
            0.015,
            8.,
            false,
        );
    }
    if !val && !mag {
        for z in (if ever { vec![a + 5. * pitch, b - 5. * pitch] } else { vec![mid] }).iter().copied() {
            m.tube(
                RAIL,
                SILVER,
                &[
                    pt(0.499, 0.319, z),
                    pt(0.638, 0.321, z),
                    [s * rack, f.floor + 0.371, z],
                    [s * rack, f.floor + 1.568, z],
                    pt(f.width / 2. - handrail, 1.89, z),
                ],
                0.015,
                6.,
                false,
            );
        }
    }
    if ever && s == 1. {
        for z in [a, mid, b] {
            m.rod(RAIL, SILVER, [0., f.floor, z], [0., f.floor + 2.212, z], 0.018, 9., 0.018, true);
            m.rod(RAIL, SILVER, [0., f.floor, z], [0., f.floor + 0.028, z], 0.049, 10., 0.049, true);
        }
    }
}
