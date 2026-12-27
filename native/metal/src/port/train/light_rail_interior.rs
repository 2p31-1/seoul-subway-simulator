//! src/train/light-rail-interior.ts
#![allow(non_snake_case)]
use crate::js;
use crate::train::cushion_data::{BACK, PAN};
use crate::train::fleet::TrainSpec;
use crate::train::geometry::*;
use crate::train::light_ceiling::{SEAT_END, end_pole};
use crate::train::partition::driverless;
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
        let z = if s < 0. {
            g.back - 0.11
        } else if driverless(code) && !led && g.front < g.cab_back - 0.5 {
            // No wall behind the desk: the display hangs just inside the windscreen.
            // https://2427junction.com/61a-8gp20.jpg, 8ui13.jpg, 8i116.jpg.
            g.front + 0.75
        } else {
            super::partition::ceiling_start(f, g).max(g.cab_back) + 0.085
        };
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

/// The seats between the first doors and the windscreen of a driverless set:
/// three priority seats a side on the Ui-Sinseol cars, five on the Gimpo cars,
/// and a pair of transverse seats on the maglev.
/// https://2427junction.com/61a-8ui13.jpg, 61a-8gp20.jpg, 61a-8i116.jpg
pub fn front_seats(m: &CoachMesh, f: &TrainSpec) {
    let door = f.doors[0] - f.door_width / 2. - 0.16;
    for s in SIDES {
        match &*f.code {
            "Kl" => bench_row(m, f, s, door - 0.675, 3., rgb(0x86a45c), Pink::None),
            "Km" => bench_row(m, f, s, door - 1.04, 5., light_rail_profile("Km").unwrap().seat, Pink::None),
            "Kp" => {
                let seat = light_rail_profile("Kp").unwrap().seat;
                let pt = |d: f64, y: f64, z: f64| [s * (f.width / 2. - d), f.floor + y, z];
                let z = door - 1.25;
                m.housing(LINING, CREAM, pt(0.452, 0.193, z), [0.631, 0.37, 0.861], 0.112, 'y', 4.);
                m.housing(UPHOLSTERY, seat, pt(0.452, 0.406, z), [0.66, 0.105, 0.904], 0.103, 'y', 4.);
                m.housing(UPHOLSTERY, seat, pt(0.447, 0.658, z), [0.583, 0.486, 0.149], 0.056, 'z', 4.);
            }
            _ => {}
        }
    }
}

/// One moulded seat, `z` being its centre.
fn shell_seat(m: &CoachMesh, f: &TrainSpec, s: f64, material: Finish, color: f64, pitch: f64, z: f64) {
    let section = |u: f64| {
        SHELL
            .iter()
            .copied()
            .enumerate()
            .map(|(i, [d, y])| {
                let deep = if i > 8 { 0.016 * u * u } else { 0. };
                let dish = if i > 4 && i < 9 { 0.021 * u * u } else { 0. };
                [s * (f.width / 2. - (d + deep)), f.floor + (y + dish), z + u * pitch / 2.]
            })
            .collect::<Vec<_>>()
    };
    for j in js::range(-2., 2.) {
        m.loft(material, color, &section(j / 2.), &section((j + 1.) / 2.), true);
    }
}

/// A pressed steel seat of the EverLine: a dished pan and a separate back with
/// a round top, a little narrower than its place.
/// https://2427junction.com/61a-8y109.jpg, 61a-8y110.jpg
fn steel_bucket(m: &CoachMesh, f: &TrainSpec, s: f64, color: f64, pitch: f64, z: f64) {
    const PAN_EDGE: [UV; 8] = [[0.575, 0.352], [0.603, 0.375], [0.622, 0.405], [0.612, 0.437], [0.575, 0.452], [0.43, 0.437], [0.3, 0.43], [0.235, 0.452]];
    let at = |d: f64, y: f64, u: f64| [s * (f.width / 2. - d), f.floor + y, z + s * u];
    let last = PAN_EDGE.len() as f64 - 1.;
    let pan = |u: f64, v: f64| {
        let u = 2. * u - 1.;
        let k = js::min(js::floor(v * last), last - 1.);
        let [a, b] = [PAN_EDGE[k as usize], PAN_EDGE[k as usize + 1]];
        let t = v * last - k;
        at(mix(a[0], b[0], t), mix(a[1], b[1], t) + 0.024 * u * u * js::min(1., v * 3.), u * pitch * 0.495)
    };
    m.patch(BRUSHED, color, &pan, 6., 14.);
    // The sides close in above two thirds of the height, as a quarter of an ellipse.
    let arch = |v: f64| js::max(0.12, js::pow(1. - js::pow(js::max(0., (v - 0.55) / 0.45), 2.4), 0.5));
    let back = |u: f64, v: f64| {
        let u = 2. * u - 1.;
        let wide = arch(v);
        let dish = 0.03 * (1. - u * u) * js::sin(js::PI * js::min(1., v + 0.12));
        at(0.235 - 0.1 * v - dish, 0.452 + 0.46 * v, u * wide * (pitch * 0.495 - 0.012))
    };
    m.patch(BRUSHED, color, &back, 8., 12.);
    // The backs are pressed into one plate, which runs on between and above them.
    let flat = |x: f64, v: f64| at(0.235 - 0.1 * v, 0.452 + 0.46 * v, x);
    for q in SIDES {
        let plate = |u: f64, v: f64| {
            let edge = arch(v) * (pitch * 0.495 - 0.012);
            flat(if q > 0. { mix(edge, pitch / 2., u) } else { mix(-pitch / 2., -edge, u) }, v)
        };
        m.patch(BRUSHED, color, &plate, 1., 12.);
    }
    m.patch(BRUSHED, color, &(|u: f64, v: f64| flat((u - 0.5) * pitch, 1. + 0.09 * v)), 1., 1.);
}

/// The seats over the wheels at both ends of a VAL 208: three on each side at
/// the windscreen, three and two at the coupled end, where a cabinet takes the
/// place of the last one.
/// https://2427junction.com/61a-8u107.jpg, 61a-8u108.jpg
pub fn wheel_seats(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, s: f64) {
    const PITCH: f64 = 0.42;
    let LightRail { seat, .. } = light_rail_profile(&f.code).unwrap();
    let pt = |d: f64, y: f64, z: f64| [s * (f.width / 2. - d), f.floor + y, z];
    let edge = f.doors[f.doors.len() - 1] + f.door_width / 2. + 0.12;
    for end in SIDES {
        let count = if end > 0. && s < 0. { 2. } else { 3. };
        let long = count * PITCH;
        let mid = end * (edge + long / 2.);
        m.box_(LINING, CREAM, pt(0.33, 0.185, mid), [0.43, 0.37, long]);
        m.box_(RUBBER, rgb(0x33383d), pt(0.335, 0.025, mid), [0.436, 0.05, long + 0.008]);
        if count < 3. {
            let from = edge + long + 0.02;
            let deep = 0.56;
            let tall = g.ceiling - f.floor;
            m.box_(LINING, CREAM, pt(0.1 + deep / 2., tall / 2., (from + g.back - 0.03) / 2.), [deep, tall, g.back - 0.03 - from]);
        }
        if !m.detailed {
            m.box_(GEL, seat, pt(0.36, 0.41, mid), [0.47, 0.09, long]);
            m.box_(GEL, seat, pt(0.17, 0.62, mid), [0.1, 0.4, long]);
            continue;
        }
        for k in js::range(0., count) {
            shell_seat(m, f, s, GEL, seat, PITCH, end * (edge + (k + 0.5) * PITCH));
        }
        // The side of the first seat with its arm rest, the grille under it
        // and the pole beside the door.
        let z = end * edge;
        m.housing(GEL, rgb(0x2f5f9a), pt(0.36, 0.5, z), [0.47, 0.27, 0.035], 0.06, 'z', 4.);
        m.box_(GEL, rgb(0x2f5f9a), pt(0.39, 0.655, z), [0.4, 0.035, 0.05]);
        m.round(RAIL, rgb(0xb5b6b0), &flat_at(z - end * 0.004), s * (f.width / 2. - 0.33), f.floor + 0.2, 0.33, 0.24, 0.01, 3.);
        let rail = js::min(0.571, f.width / 2. * 0.455) - 0.054;
        m.tube(
            RAIL,
            SILVER,
            &[pt(0.585, 0.4, z), pt(0.6, 0.72, z), pt(0.56, 0.9, z), pt(0.56, 1.6, z), pt(f.width / 2. - rail, 1.89, z)],
            0.016,
            8.,
            false,
        );
    }
}

// Reference carriages: https://2427junction.com/61a-8y110.jpg,
// 8u109.jpg, 8ui07.jpg, 8gp13.jpg, 8sl08.jpg and 8i111.jpg.
///
/// `both` is for the middle car of the Sillim line, where either end of the row
/// is for expectant mothers (SL209, 61a-8sl08.jpg). The end cars have one seat a row.
pub fn light_rail_bench(m: &CoachMesh, f: &TrainSpec, s: f64, mid: f64, both: bool) {
    let LightRail { seat, count, .. } = light_rail_profile(&f.code).unwrap();
    let pt = |d: f64, y: f64, z: f64| [s * (f.width / 2. - d), f.floor + y, z];
    let val = f.code == "Kj";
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
    bench_row(m, f, s, mid, count, seat, if mag { Pink::None } else if both { Pink::Both } else { Pink::One });
}

/// Which ends of a row are seats for expectant mothers.
#[derive(Clone, Copy, PartialEq)]
enum Pink {
    None,
    One,
    Both,
}

/// A row of seats along the side, with its panels, rails and poles.
fn bench_row(m: &CoachMesh, f: &TrainSpec, s: f64, mid: f64, count: f64, seat: f64, maternity: Pink) {
    let LightRail { pitch, .. } = light_rail_profile(&f.code).unwrap();
    let pt = |d: f64, y: f64, z: f64| [s * (f.width / 2. - d), f.floor + y, z];
    let val = f.code == "Kj";
    let ever = f.code == "Kk";
    let mag = f.code == "Kp";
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
        if ever {
            steel_bucket(m, f, s, seat, pitch, z);
        } else if val {
            shell_seat(m, f, s, GEL, seat, pitch, z);
        } else {
            let pink = match maternity {
                Pink::None => false,
                Pink::One => k == (if s == 1. { 0. } else { count - 1. }),
                Pink::Both => k == 0. || k == count - 1.,
            };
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
        if f.code == "Km" && q < 0. && mid < f.doors[0] {
            // Towards the windscreen the row ends without a panel. A pole rises from
            // the corner of the seat and sweeps back to the rail overhead, and a bar
            // joins it to the side. https://2427junction.com/61a-8gp20.jpg
            // The one on the side of the desk would cross its gauges, so it is left out.
            if s > 0. {
                continue;
            }
            let foot = z + 0.06;
            let pole: Vec<_> = js::range(0., 13.)
                .map(|i| {
                    let bend = js::pow(js::max(0., (i - 2.) / 10.), 1.6);
                    pt(0.66 + (f.width / 2. - handrail - 0.66) * bend, 0.36 + i * 0.1275, foot + 0.6 * bend)
                })
                .collect();
            m.tube(RAIL, SILVER, &pole, 0.016, 8., false);
            m.rod(RAIL, SILVER, pt(0.118, 0.7, foot), pt(0.665, 0.7, foot), 0.015, 8., 0.015, true);
            continue;
        }
        let top = f.width / 2. - handrail;
        let tube = |points: &[UV]| {
            m.tube(RAIL, SILVER, &points.iter().map(|[d, y]| pt(*d, *y, z)).collect::<Vec<_>>(), 0.015, 8., false);
        };
        if mag {
            // A straight pole beside the door, with glass between it and the side.
            m.rod(RAIL, SILVER, pt(0.7, 0., z), pt(0.7, 1.89, z), 0.016, 9., 0.016, true);
            m.rod(RAIL, SILVER, pt(0.7, 1.89, z), pt(top, 1.89, z), 0.015, 8., 0.015, true);
            m.fill(PANE, rgb(0xb4c0c2), &(|d: f64, y: f64| pt(d, y, z)), &[[0.13, 0.36], [0.66, 0.36], [0.66, 1.72], [0.13, 1.72]]);
            for y in [0.5, 1.56] {
                m.box_(RAIL, SILVER, pt(0.68, y, z), [0.07, 0.035, 0.02]);
            }
            continue;
        }
        if val {
            // Moulded arm rests. https://2427junction.com/61a-8u105.jpg
            let arm = [[0.2, 0.71], [0.34, 0.72], [0.5, 0.715], [0.565, 0.69], [0.585, 0.63], [0.575, 0.5], [0.55, 0.42]];
            m.tube(GEL, rgb(0x2f5f9a), &arm.map(|[d, y]| pt(d, y, z + q * 0.02)), 0.026, 8., false);
            continue;
        }
        if f.code == "Kl" {
            // The panel is open below its rim. https://2427junction.com/61a-8ui07.jpg
            m.housing(LINING, CREAM, pt(0.375, 0.345, z + q * 0.024), [0.51, 0.33, 0.046], 0.075, 'z', 4.);
            let rim = [[0.125, 0.8], [0.2, 0.745], [0.32, 0.705], [0.46, 0.68], [0.565, 0.64], [0.612, 0.57], [0.615, 0.47]];
            m.tube(LINING, CREAM, &rim.map(|[d, y]| pt(d, y, z + q * 0.024)), 0.024, 8., false);
        } else if !ever {
            let color = if f.code == "Kn" { rgb(0xcdd0d7) } else { CREAM };
            let side = |u: f64| move |d: f64, y: f64| pt(d, y, z + q * u);
            for u in [0., 0.048] {
                m.fill(LINING, color, &side(u), &SEAT_END);
            }
            let rim = |u: f64| SEAT_END.map(|[d, y]| side(u)(d, y));
            m.loft(LINING, color, &rim(0.), &rim(0.048), true);
            m.tube(LINING, color, &rim(0.024), 0.02, 6., true);
        }
        if f.code == "Kl" && q < 0. && s > 0. && mid < f.doors[0] {
            // The desk is right in front of this end, and a pole here would hide it
            // from whoever drives.
            continue;
        }
        tube(&end_pole([0.6, 0.5], [top, 1.89]));
        let bar = if ever { 0.78 } else { 0.87 };
        m.rod(RAIL, SILVER, pt(0.119, bar, z), pt(0.615, bar, z), 0.014, 8., 0.014, true);
        if f.code == "Km" {
            // The pole goes on to a black socket in the cove.
            tube(&[[top, 1.89], [top - 0.05, 1.94], [top - 0.13, 1.965], [0.3, 1.975]]);
            m.rod(RUBBER, rgb(0x222426), pt(0.32, 1.975, z), pt(0.27, 1.975, z), 0.036, 12., 0.036, true);
        }
    }
    if !val && !mag {
        for z in (if ever { vec![a + width / 4., mid, b - width / 4.] } else { vec![mid] }).iter().copied() {
            m.tube(
                RAIL,
                SILVER,
                &[
                    pt(0.499, 0.319, z),
                    pt(0.6, 0.32, z),
                    pt(0.634, 0.337, z),
                    [s * rack, f.floor + 0.381, z],
                    [s * (rack - 0.01), f.floor + 1.2, z],
                    [s * (rack - 0.04), f.floor + 1.5, z],
                    [s * (rack - 0.09), f.floor + 1.72, z],
                    pt(f.width / 2. - handrail, 1.89, z),
                ],
                0.015,
                6.,
                false,
            );
        }
    }
    if ever {
        // The bench is made of plates of four, five and four shells. A thin arm rest
        // stands on each joint (61a-8y110.jpg).
        for z in [a + 4. * pitch, b - 4. * pitch] {
            let arm = [[0.17, 0.665], [0.25, 0.66], [0.33, 0.635], [0.385, 0.59], [0.405, 0.53], [0.41, 0.43]];
            m.tube(RAIL, SILVER, &arm.map(|[d, y]| pt(d, y, z)), 0.009, 6., false);
        }
    }
    if ever && s == 1. {
        for z in [a, mid, b] {
            m.rod(RAIL, SILVER, [0., f.floor, z], [0., f.floor + 2.212, z], 0.018, 9., 0.018, true);
            m.rod(RAIL, SILVER, [0., f.floor, z], [0., f.floor + 0.028, z], 0.049, 10., 0.049, true);
        }
    }
}
