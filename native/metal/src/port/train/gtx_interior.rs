//! src/train/gtx-interior.ts
#![allow(non_snake_case)]
use crate::js;
use crate::train::fleet::TrainSpec;
use crate::train::geometry::*;
use crate::train::printing::{PLACARD, SCREEN};
use crate::train::saloon_profile::{maternity_seat, saloon_profile};
use crate::train::saloon_seats::maternity_mark;
use crate::train::shell::CarSpace;
use crate::train::util::*;

// Hyundai Rotem passenger hall, wide screens and individually divided seats.
// https://tech.hyundai-rotem.com/wp-content/uploads/2024/07/11-3.jpg
// https://tech.hyundai-rotem.com/wp-content/uploads/2024/07/13-3.jpg
// https://commons.wikimedia.org/wiki/File:Inside_of_GTX-A_Car.jpg
const SILVER: f64 = rgb(0xb4bdba);
const IVORY: f64 = rgb(0xe6e2d9);
const BLUE: f64 = rgb(0x7bacc6);

const SECTION: [UV; 14] = [
    [0.135, 0.349],
    [0.601, 0.349],
    [0.637, 0.364],
    [0.645, 0.401],
    [0.63, 0.434],
    [0.611, 0.442],
    [0.56, 0.442],
    [0.297, 0.419],
    [0.263, 0.427],
    [0.241, 0.462],
    [0.197, 0.723],
    [0.177, 0.768],
    [0.159, 0.776],
    [0.135, 0.771],
];

const TRAVEL: Rect = SCREEN.travel;

const ROUTE: Rect = [TRAVEL[0], TRAVEL[1], TRAVEL[2], TRAVEL[3] * 5. / 6.];
const LED: Rect = [TRAVEL[0], TRAVEL[1] + TRAVEL[3] * 5. / 6., TRAVEL[2], TRAVEL[3] / 6.];

pub fn gtx_display(m: &CoachMesh, f: &TrainSpec, s: f64, z: f64, over_door: bool) {
    let x = s * (f.width / 2. - 0.263);
    let y = f.floor + (if over_door { 2.06 } else { 2.015 });
    let tilt = |depth: f64| move |u: f64, v: f64| [x - s * (depth + 0.23 * v), y + v, z + u * s];
    m.box_(LINING, IVORY, [x + s * 0.079, y, z], [0.156, 0.355, if over_door { f.door_width + 0.02 } else { 1.05 }]);
    m.sheet(RUBBER, rgb(0x242b36), &tilt(0.043), -0.46, -0.161, 0.46, 0.161, None);
    if !m.distant {
        m.sticker(MONITOR, ROUTE, &tilt(0.044), 0., 0., 0.878, 0.292);
    }
    for q in SIDES {
        let back = [tilt(-0.042)(-0.46, q * 0.161), tilt(-0.042)(0.46, q * 0.161)];
        let face = [tilt(0.043)(-0.46, q * 0.161), tilt(0.043)(0.46, q * 0.161)];
        m.loft(LINING, IVORY, &back, &face, false);
        m.quad(
            LINING,
            IVORY,
            tilt(-0.042)(q * 0.46, -0.161),
            tilt(0.043)(q * 0.46, -0.161),
            tilt(0.043)(q * 0.46, 0.161),
            tilt(-0.042)(q * 0.46, 0.161),
            None,
            None,
            None,
        );
    }
}

pub fn gtx_end_led(m: &CoachMesh, f: &TrainSpec, s: f64, z: f64) {
    m.box_(LINING, rgb(0xa6bcca), [0., f.floor + 2.098, z + s * 0.038], [1.217, 0.313, 0.074]);
    m.box_(RUBBER, rgb(0x313538), [0., f.floor + 2.098, z + s * 0.077], [0.901, 0.149, 0.009]);
    if m.detailed {
        m.sticker(MONITOR, LED, &flat_at(z + s * 0.083), 0., f.floor + 2.1, s * 0.856, 0.111);
    }
}

pub fn gtx_seats(m: &CoachMesh, f: &TrainSpec, s: f64, mid: f64, priority: bool) {
    let plan = saloon_profile(f).unwrap();
    let pitch = plan.pitch;
    let count = if priority { 3. } else { plan.count };
    let width = pitch * count;
    let start = mid - width / 2.;
    let pt = |d: f64, y: f64, z: f64| [s * (f.width / 2. - d), f.floor + y, z];
    m.box_(RAIL, rgb(0x787f83), pt(0.354, 0.282, mid), [0.452, 0.135, width]);
    if !priority {
        gtx_display(m, f, s, mid, false);
    } else if m.detailed {
        m.sticker(STICKER, PLACARD.access_bar, &side_at(s * (f.width / 2. - 0.124)), mid, f.floor + 1.463, s * 0.457, 0.102);
    }
    if !m.detailed {
        m.box_(GEL, BLUE, pt(0.383, 0.399, mid), [0.501, 0.105, width]);
        m.box_(LINING, IVORY, pt(0.178, 0.593, mid), [0.106, 0.353, width]);
        return;
    }
    for i in js::range(0., 5.) {
        m.box_(RUBBER, rgb(0x4c575b), pt(0.582, 0.228 + i * 0.023, mid), [0.013, 0.014, width - 0.072]);
    }
    for i in js::range(0., count) {
        let z = start + (i + 0.5) * pitch;
        let pink = !priority && maternity_seat(&plan, s, mid, i);
        let end = i == 0. || i == count - 1.;
        let color = if pink {
            rgb(0xc45d84)
        } else if priority {
            plan.priority
        } else {
            plan.seat
        };
        let edge = |q: f64| SECTION.iter().copied().map(|[d, y]| pt(d, y, z + q * (pitch / 2. - 0.003))).collect::<Vec<_>>();
        m.loft(GEL, color, &edge(-1.), &edge(1.), true);
        for q in SIDES {
            m.fill(GEL, color, &(|d: f64, y: f64| pt(d, y, z + q * (pitch / 2. - 0.003))), &SECTION);
        }
        let pad = |u: f64, v: f64| pt(0.226 - 0.172 * v, 0.642 + v, z + s * u);
        m.round(
            LINING,
            if pink {
                rgb(0xffc2d6)
            } else if priority {
                rgb(0xf2c420)
            } else if end {
                rgb(0xb6c6cc)
            } else {
                IVORY
            },
            &pad,
            0.,
            0.,
            0.436,
            0.231,
            0.026,
            5.,
        );
        if pink {
            maternity_mark(m, f, s, z);
        }
        // The priority seats have no arm rests between them.
        if i == 0. || priority {
            continue;
        }
        let arm = |d: f64, y: f64| pt(d, y, z - pitch / 2.);
        m.tube(RAIL, SILVER, &[arm(0.218, 0.578), arm(0.526, 0.578), arm(0.549, 0.57), arm(0.564, 0.551), arm(0.564, 0.432)], 0.023, 8., false);
    }
    if priority {
        return;
    }
    for q in SIDES {
        let at = |d: f64, y: f64| pt(d, y, mid + q * 1.5 * pitch);
        m.tube(
            RAIL,
            SILVER,
            &[at(0.46, 0.313), at(0.647, 0.313), at(0.686, 0.348), at(0.691, 1.58), at(0.729, 1.677), at(0.834, 1.762), at(0.834, 1.91)],
            0.016,
            9.,
            false,
        );
    }
}

// Hyundai confirms 296 seats, 3–12 protected places per car and a wheelchair
// position by the cab car's third door. The distribution between the inner
// cars is an estimate. All middles keep one common body and three end banks.
// https://tech.hyundai-rotem.com/innovative-gtx-electric-train-technology-offering-passengers-a-safer-and-more-pleasant-travel-experience/
// https://tech.hyundai-rotem.com/wp-content/uploads/2024/07/6-3.jpg
pub fn gtx_end_bay(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, car: f64) {
    let mid = (f.doors[2] + f.door_width / 2. + 0.088 + g.back - 0.14) / 2.;
    if car >= 2. && car < f.count - 2. {
        gtx_seats(m, f, -1., mid, true);
        return;
    }
    let pt = |d: f64, h: f64, z: f64| [d - g.half, f.floor + h, mid + z];
    let pad = |z: f64, h: f64| pt(0.127, h, z);
    m.round(RUBBER, rgb(0x484b4e), &pad, 0., 0.537, 1.425, 0.317, 0.046, 5.);
    m.box_(GEL, rgb(0x8db5ca), pt(0.147, 0.537, 0.), [0.04, 0.269, 1.37]);
    m.tube(
        RAIL,
        SILVER,
        &[
            pt(0.116, 0.751, -0.731),
            pt(0.212, 0.751, -0.731),
            pt(0.246, 0.751, -0.694),
            pt(0.246, 0.751, 0.694),
            pt(0.212, 0.751, 0.731),
            pt(0.116, 0.751, 0.731),
        ],
        0.016,
        9.,
        false,
    );
    m.sticker(STICKER, PLACARD.access, &side_at(0.126 - g.half), mid, f.floor + 1.344, -0.338, 0.169);
    m.sticker(STICKER, PLACARD.call, &side_at(0.126 - g.half), mid + 0.891, f.floor + 1.147, -0.122, 0.174);
    m.rod(RAIL, SILVER, pt(0.116, 0.945, 0.891), pt(0.156, 0.945, 0.891), 0.046, 10., 0.046, true);
    m.rod(GEL, rgb(0xc92e2d), pt(0.156, 0.945, 0.891), pt(0.163, 0.945, 0.891), 0.034, 10., 0.034, true);
    // Pink accessibility symbol in the lower corner of that bay's plug leaf.
    let sign = |u: f64, v: f64| [-g.half - 0.001, f.floor + 0.179 + v, f.doors[2] + 0.46 + u];
    let rose = rgb(0xc92877);
    m.slide.set(if car == f.count - 1. { [0., -1.] } else { [-1., 0.] });
    m.tube(
        PAINT,
        rose,
        &js::range(0., 13.)
            .map(|n| {
                let a = 0.69 + n * 0.31;
                sign(-0.02 + 0.063 * js::cos(a), 0.063 * js::sin(a))
            })
            .collect::<Vec<_>>(),
        0.007,
        5.,
        false,
    );
    m.tube(PAINT, rose, &[sign(-0.031, 0.067), sign(-0.015, 0.007), sign(0.041, 0.007), sign(0.062, -0.041), sign(0.082, -0.033)], 0.009, 6., false);
    m.rod(PAINT, rose, sign(-0.021, 0.039), sign(0.026, 0.039), 0.007, 6., 0.007, true);
    m.round(PAINT, rose, &sign, -0.037, 0.089, 0.034, 0.034, 0.017, 5.);
    m.slide.set([0., 0.]);
}

// Recessed fire extinguishers and a full-height handrail in the cream
// mouldings beside the doors. Keep the clear width free of projections.
pub fn gtx_vestibule(m: &CoachMesh, f: &TrainSpec, s: f64, z: f64, index: f64) {
    if m.distant {
        return;
    }
    for q in SIDES {
        let x = s * (f.width / 2. - 0.423);
        let cz = z + q * (f.door_width / 2. + 0.13);
        m.housing(LINING, rgb(0xc9c7bb), [s * (f.width / 2. - 0.263), f.floor + 0.941, cz], [0.322, 1.865, 0.242], 0.036, 'x', 4.);
        m.box_(LINING, IVORY, [s * (f.width / 2. - 0.265), f.floor + 1.797, cz], [0.325, 0.163, 0.243]);
        m.box_(RAIL, SILVER, [s * (f.width / 2. - 0.265), f.floor + 0.058, cz], [0.325, 0.109, 0.243]);
        if !m.detailed {
            continue;
        }
        let rail_at = |d: f64, y: f64| [x - s * d, f.floor + y, cz + q * 0.073];
        m.tube(RAIL, SILVER, &[rail_at(-0.005, 0.355), rail_at(0.057, 0.392), rail_at(0.057, 1.5), rail_at(-0.005, 1.536)], 0.016, 9., false);
        // Four extinguishers per car. Model a pair at each central vestibule.
        // https://youtu.be/OYyCnkGYrw4
        if index != 1. {
            continue;
        }
        let mount = side_at(x - s * 0.006);
        m.round(RUBBER, rgb(0x45464b), &mount, cz - q * 0.025, f.floor + 0.653, 0.153, 0.665, 0.019, 5.);
        let can = |y: f64| [x - s * 0.045, f.floor + y, cz - q * 0.025];
        m.rod(GEL, rgb(0xbb242c), can(0.341), can(0.815), 0.061, 10., 0.061, true);
        m.box_(RAIL, SILVER, can(0.612), [0.132, 0.036, 0.137]);
        m.box_(RUBBER, rgb(0x22242a), can(0.838), [0.077, 0.044, 0.131]);
        m.sticker(STICKER, PLACARD.call, &mount, cz - q * 0.029, f.floor + 1.121, s * 0.103, 0.159);
        m.rod(LIGHT, rgb(0x4ea480), rail_at(0.001, 1.698), rail_at(0.007, 1.698), 0.006, 7., 0.006, true);
    }
}
