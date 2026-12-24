//! src/train/cab.ts
#![allow(non_snake_case)]
use crate::js;
use crate::geom::Vector3;
use crate::train::airport_desk::airport_desk;
use crate::train::crew_window::korean_eye;
use crate::train::fittings::cab_fittings;
use crate::train::fleet::TrainSpec;
use crate::train::geometry::*;
use crate::train::handle_layout::{HandleLayout, handle_angle, handle_layout, BRAKE_PIVOT, POWER_PIVOT};
use crate::train::line2_controls::metro_grip;
use crate::train::metro_desk::{indicator_bank, metro_console, selector_windows};
use crate::train::metro_display::metro_desk;
use crate::train::nose::driving_side;
use crate::train::partition::{covered_desk, driverless};
use crate::train::printing::{PLACARD, SCREEN};
use crate::train::shell::CarSpace;
use crate::train::util::*;

const DARK: f64 = rgb(0x171e24);

const RUBBER_BLACK: f64 = rgb(0x191b1c);

const STAINLESS: f64 = rgb(0xc1c7c6);

const PANEL: f64 = rgb(0x373e43);

const IVORY: f64 = rgb(0xd4ceb8);

const BOLT: f64 = rgb(0xbcbcb2);

pub fn cab_position(f: &TrainSpec) -> Vector3 {
    if f.code.starts_with("K") {
        return korean_eye(f);
    }
    Vector3::new(-f.width * 0.215 * driving_side(f), f.floor + 1.357, -f.length / 2. + 1.631)
}

pub fn master_position(f: &TrainSpec) -> Vector3 {
    let seoul = f.code.starts_with("K");
    let offset = if f.code == "Ke" {
        0.
    } else if !seoul || f.code == "K2" {
        -0.022
    } else {
        -0.019
    };
    Vector3::new(cab_position(f).x + offset, f.floor + (if seoul { 0.725 } else { 0.704 }), -f.length / 2. + 0.896)
}

// The early VVVF desk has two *rotating* arms, a separate direction selector
// and a dark spherical brake knob. See 전기동차 일반 교재 pp. 7–8.
// https://cfile207.uf.daum.net/attach/251DB24B5211C344205BE0#page=7
pub fn rotary_position(f: &TrainSpec, brake: bool) -> Vector3 {
    let p = if brake { BRAKE_PIVOT } else { POWER_PIVOT };
    Vector3::new(cab_position(f).x + p.x, f.floor + p.height, -f.length / 2. + p.z)
}

pub fn rotary_handle(m: &CoachMesh, brake: bool) {
    if brake {
        m.rod(RAIL, STAINLESS, [0., -0.012, 0.], [0., 0.009, 0.], 0.037, 24., 0.033, true);
        m.rod(CHROME, BOLT, [0., 0.009, 0.], [0., 0.016, 0.], 0.022, 18., 0.018, true);
        m.rod(RAIL, rgb(0xc7c9c5), [0.026, 0., 0.], [0.144, 0.01, 0.], 0.009, 14., 0.007, true);
        m.rod(TRIM, rgb(0x494849), [0.117, 0.008, 0.], [0.126, 0.009, 0.], 0.011, 14., 0.011, true);
        // A polished phenolic ball, with normals following the sphere even near
        // its ends. Stacked cylinders would shade the end facing the driver flat.
        m.patch(
            CONTROL,
            rgb(0x414147),
            &(|u: f64, v: f64| {
                let theta = 2. * js::PI * u;
                let phi = (v - 0.5) * js::PI;
                let r = 0.028 * js::cos(phi);
                [0.148 + 0.028 * js::sin(phi), 0.01 + r * js::cos(theta), r * js::sin(theta)]
            }),
            18.,
            12.,
        );
    } else {
        m.rod(CONTROL, IVORY, [0., -0.016, 0.], [0., 0.012, 0.], 0.05, 24., 0.045, true);
        m.housing(CONTROL, rgb(0xcfcdbf), [0.015, 0.012, 0.], [0.108, 0.022, 0.034], 0.006, 'y', 4.);
        m.rod(CHROME, BOLT, [0.033, 0.01, 0.], [0.161, 0.018, 0.], 0.011, 16., 0.009, true);
        m.rod(RAIL, rgb(0xd5d8cf), [0.133, 0.016, 0.], [0.178, 0.021, 0.03], 0.01, 14., 0.01, true);
        m.rod(CHROME, STAINLESS, [0.152, 0.021, 0.03], [0.185, 0.021, 0.03], 0.014, 14., 0.014, true);
        m.rod(TRIM, rgb(0x343334), [0.145, 0.021, 0.03], [0.157, 0.021, 0.03], 0.017, 16., 0.019, true);
        m.rod(CONTROL, rgb(0x38373a), [0.154, 0.021, 0.03], [0.232, 0.021, 0.03], 0.019, 18., 0.017, true);
        m.rod(TRIM, rgb(0x484849), [0.232, 0.021, 0.03], [0.238, 0.021, 0.03], 0.017, 18., 0.013, true);
    }
}

fn twin_worktop(m: &CoachMesh, x: f64, b: f64, z: f64, korail: bool) {
    for brake in [false, true] {
        let pivot = if brake { BRAKE_PIVOT } else { POWER_PIVOT };
        let a = x + pivot.x;
        let t = z + pivot.z;
        let r = if brake { 0.056 } else { 0.051 };
        let center = |h: f64| [a, b + h, t];
        let u = a + (if brake { 0.01 } else { 0.032 });
        let v = z + 0.867;
        m.housing(CONTROL, if brake { rgb(0x292b30) } else { rgb(0xd7d6cb) }, [u, b + 0.724, v], [0.272, 0.013, 0.257], 0.011, 'y', 4.);
        m.ring(RAIL, rgb(0x949591), &top_at(b + 0.731), u, v, 0.266, 0.25, 0.01, 0.002);
        for i in SIDES {
            for j in SIDES {
                let p = u + i * 0.119;
                let q = v + j * 0.11;
                m.rod(RAIL, BOLT, [p, b + 0.73, q], [p, b + 0.735, q], 0.006, 8., 0.006, true);
                m.rod(TRIM, DARK, [p - 0.003, b + 0.735, q], [p + 0.003, b + 0.735, q], 0.0009, 4., 0.0009, true);
            }
        }
        m.rod(TRIM, DARK, center(0.73), center(0.735), r + 0.018, 24., r + 0.018, true);
        m.rod(RAIL, STAINLESS, center(0.735), center(0.748), r + 0.015, 32., r + 0.008, true);
        m.rod(
            if brake { RAIL } else { CONTROL },
            if brake { rgb(0xaaaaa3) } else { rgb(0xc4c1b7) },
            center(0.748),
            center(pivot.height - 0.014),
            r,
            24.,
            r - 0.002,
            true,
        );
        m.rod(TRIM, rgb(0x303030), center(pivot.height - 0.014), center(pivot.height - 0.009), r, 24., r, true);
        // The index is fixed to the base; the arm points to the active tick.
        for j in js::range_to(0., if brake { 9. } else { 5. }) {
            let theta = handle_angle(HandleLayout::Twin, if brake { -j } else { j }, brake);
            let tick = |radius: f64| [a + js::cos(theta) * radius, b + 0.732, t - js::sin(theta) * radius];
            m.rod(
                CONTROL,
                if j == 9. {
                    rgb(0xb72321)
                } else if brake {
                    IVORY
                } else {
                    DARK
                },
                tick(0.078),
                tick(if j == 9. { 0.104 } else { 0.09 }),
                0.0019,
                6.,
                0.0019,
                true,
            );
            if j == 9. {
                continue;
            }
            // Crop the N / P1–P5 / B1–B8 legends from the same vertical scale
            // used on the airport controller; the rotary desk follows an arc.
            let [u, v, w, h] = PLACARD.notch;
            let row = 8. + (if brake { -j } else { j });
            let [px, _, pz] = tick(0.103);
            m.sticker(BOARD, [u + w * 0.34, v + h * (5. + row * 36.) / 512., w * 0.64, h * 32. / 512.], &top_at(b + 0.732), px, pz, 0.018, -0.011);
        }
    }
    // A short, fixed selector mounted behind the traction arm.
    let ax = x - 0.257;
    let t = z + 0.787;
    m.rod(CONTROL, IVORY, [ax, b + 0.731, t], [ax, b + 0.798, t], 0.033, 20., 0.029, true);
    m.rod(CHROME, BOLT, [ax, b + 0.798, t], [ax, b + 0.816, t], 0.024, 18., 0.024, true);
    m.rod(TRIM, DARK, [ax - 0.016, b + 0.817, t], [ax + 0.037, b + 0.817, t], 0.01, 12., 0.01, true);
    m.housing(CONTROL, rgb(0x373b41), [x - 0.015, b + 0.722, z + 0.865], [0.24, 0.009, 0.25], 0.009, 'y', 4.);
    m.ring(RAIL, rgb(0x9b9e9e), &top_at(b + 0.727), x - 0.015, z + 0.865, 0.235, 0.245, 0.007, 0.002);
    for j in js::range(0., 2.) {
        for i in js::range(0., 4.) {
            let c = x - 0.096 + i * 0.054;
            let h = z + 0.797 + j * 0.067;
            m.rod(RAIL, STAINLESS, [c, b + 0.726, h], [c, b + 0.734, h], 0.022, 14., 0.022, true);
            m.rod(
                CONTROL,
                [rgb(0x26906a), rgb(0x993038), rgb(0x404248), rgb(0xd2a13a)][((i + j) % 4.) as usize],
                [c, b + 0.734, h],
                [c, b + 0.743, h],
                0.016,
                14.,
                0.016,
                true,
            );
            m.box_(BOARD, IVORY, [c, b + 0.729, h + 0.029], [0.033, 0.002, 0.009]);
        }
    }
    let [u, v, w, h] = PLACARD.register;
    m.sticker(
        BOARD,
        if korail { PLACARD.cab_number } else { [u, v + h * 0.33, w, h * 0.67] },
        &top_at(b + 0.728),
        x - 0.015,
        z + 0.942,
        0.158,
        -0.042,
    );
}

pub fn master_handle(m: &CoachMesh, seoul: bool, line_two: bool) {
    if line_two {
        return metro_grip(m);
    }
    if seoul {
        m.rod(CHROME, rgb(0x606873), [0., 0., 0.], [0., 0.167, 0.], 0.012, 14., 0.012, true);
        m.rod(TRIM, DARK, [0., 0.008, 0.], [0., 0.118, 0.], 0.016, 14., 0.01, true);
        m.rod(CONTROL, rgb(0x34383d), [-0.074, 0.154, 0.], [0.072, 0.154, 0.], 0.026, 24., 0.026, true);
        for d in SIDES {
            m.rod(RAIL, rgb(0x8b8c8e), [d * 0.066, 0.154, 0.], [d * 0.071, 0.154, 0.], 0.027, 18., 0.027, true);
            m.rod(TRIM, rgb(0x222329), [d * 0.071, 0.154, 0.], [d * 0.083, 0.154, 0.], 0.026, 18., 0.018, true);
        }
        return;
    }
    m.housing(ALLOY, rgb(0x707474), [0., 0.072, 0.], [0.052, 0.155, 0.037], 0.005, 'z', 4.);
    m.housing(TRIM, DARK, [0., 0.098, 0.02], [0.033, 0.112, 0.012], 0.003, 'z', 4.);
    m.housing(TRIM, rgb(0x292d30), [0., 0.153, 0.], [0.076, 0.071, 0.063], 0.012, 'z', 4.);
    m.rod(RUBBER, RUBBER_BLACK, [-0.113, 0.179, 0.], [0.112, 0.179, 0.], 0.03, 24., 0.03, true);
    for d in SIDES {
        m.rod(CHROME, rgb(0xb7b3a7), [0.092 * d, 0.179, 0.], [0.101 * d, 0.179, 0.], 0.031, 12., 0.031, true);
        m.rod(TRIM, rgb(0x43494d), [0.11 * d, 0.179, 0.], [0.116 * d, 0.179, 0.], 0.027, 12., 0.027, true);
        m.rod(TRIM, rgb(0x293039), [0.115 * d, 0.179, 0.], [0.12 * d, 0.179, 0.], 0.026, 16., 0.021, true);
        for j in js::range(0., 8.) {
            let x = d * (0.039 + j * 0.006);
            m.rod(RUBBER, rgb(0x242629), [x, 0.179, 0.], [x + d * 0.002, 0.179, 0.], 0.0308, 16., 0.0308, false);
        }
        m.rod(CHROME, rgb(0x909493), [d * 0.022, 0.146, 0.029], [d * 0.022, 0.146, 0.034], 0.0043, 7., 0.0043, true);
    }
    m.housing(CONTROL, rgb(0x62676b), [0., 0.205, 0.001], [0.139, 0.014, 0.025], 0.006, 'y', 4.);
    m.housing(RAIL, rgb(0x9a9b97), [0., 0.208, 0.001], [0.125, 0.012, 0.017], 0.004, 'y', 4.);
}

// Slanted monitor bezel, raised screw heads and hardware buttons.
fn instrument(m: &CoachMesh, center: f64, floor: f64, front: f64, label: Rect, silver: bool, compact: bool) {
    // The narrower KORAIL units sit above the controller grip. Scale the entire
    // mounting plane (including the key strip), leaving the glass aspect intact.
    let scale = if compact { 0.79 } else { 1. };
    let face = |dx: f64, dy: f64, d: f64| {
        [center + scale * dx, floor + 0.908 + (if compact { 0.023 } else { 0. }) + scale * dy, front + 0.615 - 0.402 * scale * dy + d]
    };
    let layer = |d: f64| move |x: f64, y: f64| face(x, y, d);
    m.round(DESK, rgb(0x121718), &layer(0.008), 0., 0., 0.496, 0.346, 0.009, 5.);
    m.ring_with(TRIM, rgb(0x5d6060), &layer(0.009), 0., 0., 0.49, 0.34, 0.012, 0.008, &layer(0.016), js::max(0.001, 0.012 - 0.008), 5.);
    m.ring_with(
        CONTROL,
        if silver { rgb(0xbac1c4) } else { rgb(0x202225) },
        &layer(0.016),
        0.,
        0.,
        0.475,
        0.325,
        0.008,
        0.022,
        &layer(0.023),
        js::max(0.001, 0.008 - 0.022),
        5.,
    );
    m.ring_with(TRIM, rgb(0x131718), &layer(0.023), 0., 0., 0.431, 0.281, 0.004, 0.008, &layer(0.018), js::max(0.001, 0.004 - 0.008), 5.);
    m.card(
        MONITOR,
        label,
        face(-0.208, 0.133, 0.018),
        face(0.208, 0.133, 0.018),
        face(0.208, -0.133, 0.018),
        face(-0.208, -0.133, 0.018),
    );
    for d in SIDES {
        for v in SIDES {
            m.rod(RUBBER, rgb(0x0e1113), face(d * 0.226, v * 0.148, 0.021), face(d * 0.226, v * 0.148, 0.024), 0.0062, 10., 0.0062, true);
            m.rod(ALLOY, BOLT, face(d * 0.226, v * 0.148, 0.023), face(d * 0.226, v * 0.148, 0.025), 0.0046, 8., 0.0046, true);
            m.rod(RUBBER, DARK, face(d * 0.226 - 0.0022, v * 0.148, 0.025), face(d * 0.226 + 0.0022, v * 0.148, 0.025), 0.00084, 4., 0.00084, true);
        }
    }
    for i in js::range(0., 8.) {
        let x = -0.15 + i * 0.041;
        m.housing(
            CONTROL,
            if i == 2. { rgb(0xca9b54) } else { rgb(0x6d7376) },
            face(x, -0.153, 0.025),
            [0.029 * scale, 0.012 * scale, 0.008],
            0.002,
            'z',
            2.,
        );
    }
}

// Three pressure faces and a digital repeater share the narrow instrument
// wing. Older cabs place that wing on the right, opposite the radio panel.
fn pressure_wing(m: &CoachMesh, x: f64, b: f64, z: f64, width: f64, side: f64) {
    let skew = side * 0.48;
    let tilt = 0.27;
    let face = |d: f64| move |u: f64, v: f64| [x + u, b + 0.921 + v, z + 0.655 + skew * u + js::abs(skew) * width / 2. - tilt * v + d];
    let frame = |[u, v]: UV| face(0.)(u * (width / 2. - 0.004), v * 0.15);
    let rim = [[-1., 1.], [1., 1.], [1., -1.], [-1., -1.]].into_iter().map(frame).collect::<Vec<_>>();
    m.loft(DESK, rgb(0x393b43), &rim, &rim.iter().copied().map(|[a, y, _]| [a, y, z + 0.47]).collect::<Vec<_>>(), true);
    m.round(CONTROL, rgb(0x383b42), &face(0.), 0., 0., width, 0.3, 0.012, 5.);
    m.ring(RAIL, rgb(0x979a99), &face(0.003), 0., 0., width - 0.011, 0.288, 0.009, 0.003);
    m.rod(CONTROL, rgb(0x45474b), rim[0], rim[1], 0.01, 12., 0.01, true);
    for d in SIDES {
        for v in SIDES {
            let u = d * (width / 2. - 0.019);
            m.rod(RAIL, BOLT, face(0.003)(u, v * 0.132), face(0.007)(u, v * 0.132), 0.004, 8., 0.004, true);
        }
    }
    // Orthogonal unit vectors on the angled plate keep the dials circular.
    let dx = 1. / js::hypot(&[1., skew]);
    let dy = 1. / js::hypot(&[1., tilt * dx]);
    let lean = skew * tilt * dx * dx * dy;
    for i in js::range(0., 3.) {
        let u = (i - 1.) * width * 0.305;
        let size = width * 0.26;
        let dial = |d: f64| move |a: f64, h: f64| face(d)(u + dx * a + lean * h, 0.038 + dy * h);
        m.round(TRIM, DARK, &dial(0.003), 0., 0., size + 0.018, size + 0.018, (size + 0.018) / 2., 5.);
        m.sticker(MONITOR, SCREEN.dial[(i) as usize], &dial(0.012), 0., 0., size, size);
        m.ring_with(
            RAIL,
            STAINLESS,
            &dial(0.013),
            0.,
            0.,
            size + 0.009,
            size + 0.009,
            (size + 0.009) / 2.,
            0.006,
            &dial(0.017),
            js::max(0.001, ((size + 0.009) / 2.) - 0.006),
            5.,
        );
    }
    m.round(RUBBER, rgb(0x101317), &face(0.006), 0., -0.082, 0.146, 0.065, 0.006, 5.);
    m.ring(RAIL, rgb(0x888988), &face(0.008), 0., -0.082, 0.143, 0.063, 0.005, 0.003);
    m.sticker(MONITOR, SCREEN.speed_readout, &face(0.012), 0., -0.082, 0.121, 0.047);
    // Follow the swept lower edge down to the desk instead of a rectangular
    // pedestal protruding over the outer bank of switches.
    let lip = [rim[3], rim[2]];
    m.loft(DESK, rgb(0x343740), &lip, &lip.iter().copied().map(|[a, _, t]| [a, b + 0.712, t + 0.006]).collect::<Vec<_>>(), false);
    m.housing(DESK, rgb(0x343740), [x, b + 0.652, z + 0.597], [width, 0.235, 0.268], 0.014, 'z', 4.);
}

fn korail_controls(m: &CoachMesh, x: f64, b: f64, z: f64, modern: bool) {
    let bank = x + (if modern { 0.453 } else { -0.453 });
    let plate = |d: f64| move |u: f64, v: f64| [bank + u, b + 0.924 + v, z + 0.616 - 0.402 * v + d];
    m.round(CONTROL, rgb(0x33363a), &plate(0.003), 0., 0., 0.255, 0.299, 0.006, 5.);
    m.ring(RAIL, rgb(0xb8b6ae), &plate(0.005), 0., 0., 0.248, 0.296, 0.008, 0.003);
    for i in SIDES {
        for j in SIDES {
            m.rod(RAIL, BOLT, plate(0.004)(i * 0.112, j * 0.136), plate(0.009)(i * 0.112, j * 0.136), 0.004, 8., 0.004, true);
        }
    }
    indicator_bank(m, &plate, true);
    selector_windows(m, &plate);
    instrument(m, x + (if modern { -0.291 } else { -0.108 }), b, z, SCREEN.speed, false, true);
    instrument(m, x + (if modern { 0.111 } else { 0.321 }), b, z, SCREEN.consist, modern, true);
    pressure_wing(m, x + (if modern { -0.805 } else { 0.89 }), b, z, if modern { 0.39 } else { 0.494 }, if modern { -1. } else { 1. });
    // A removable switch strip beside the speed display.
    if modern {
        let stack = |d: f64| move |u: f64, v: f64| [x - 0.551 + u, b + 0.924 + v, z + 0.617 - 0.402 * v + d];
        m.round(CONTROL, rgb(0x282c30), &stack(0.003), 0., 0., 0.11, 0.3, 0.007, 5.);
        m.ring(RAIL, rgb(0xa3a8a8), &stack(0.006), 0., 0., 0.105, 0.292, 0.006, 0.003);
        for i in js::range(0., 3.) {
            let v = 0.088 - i * 0.088;
            m.rod(RAIL, STAINLESS, stack(0.005)(0., v), stack(0.023)(0., v), 0.028, 18., 0.028, true);
            m.rod(
                CONTROL,
                [rgb(0x379774), rgb(0xbe3029), rgb(0xe9b636)][i as usize],
                stack(0.022)(0., v),
                stack(0.034)(0., v),
                0.021,
                18.,
                0.018,
                true,
            );
        }
    }
}

fn korail_worktop(m: &CoachMesh, x: f64, b: f64, z: f64, twin: bool) {
    let plate = |u: f64, v: f64, w: f64, h: f64| {
        m.housing(DESK, rgb(0x404247), [x + u, b + 0.719, z + v], [w, 0.006, h], 0.007, 'y', 4.);
        m.ring(RAIL, rgb(0x909393), &top_at(b + 0.7225), x + u, z + v, w - 0.008, h - 0.008, 0.008, 0.002);
        for i in SIDES {
            for j in SIDES {
                let a = x + u + i * (w / 2. - 0.012);
                let t = z + v + j * (h / 2. - 0.012);
                m.rod(RAIL, BOLT, [a, b + 0.722, t], [a, b + 0.725, t], 0.004, 8., 0.004, true);
                m.rod(TRIM, DARK, [a - 0.002, b + 0.725, t], [a + 0.002, b + 0.725, t], 0.0008, 4., 0.0008, true);
            }
        }
    };
    m.housing(DESK, rgb(0x373a40), [x - 0.809, b + 0.659, z + 0.835], [0.404, 0.119, 0.393], 0.021, 'z', 4.);
    plate(-0.794, 0.957, 0.302, 0.13);
    // Fan and saloon switch legends face the driver on the left return.
    m.sticker(BOARD, PLACARD.cab_strip, &top_at(b + 0.724), x - 0.794, z + 0.956, 0.272, -0.102);
    for i in js::range(0., 8.) {
        let a = x - 0.913 + i * 0.034;
        m.rod(RAIL, STAINLESS, [a, b + 0.724, z + 0.968], [a, b + 0.734, z + 0.968], 0.012, 10., 0.012, true);
        m.rod(
            CONTROL,
            if i == 5. { rgb(0xa6302a) } else { rgb(0x363a40) },
            [a, b + 0.733, z + 0.968],
            [a, b + 0.764, z + 0.977],
            0.007,
            10.,
            0.007,
            true,
        );
    }
    if twin {
        return;
    }
    plate(-0.313, 0.87, 0.329, 0.248);
    plate(0.112, 0.87, 0.111, 0.245);
    plate(0.293, 0.87, 0.204, 0.226);
    plate(0.508, 0.872, 0.169, 0.232);
    for u in [-0.365, -0.197] {
        for d in SIDES {
            m.box_(RAIL, rgb(0xbebcba), [x + u + d * 0.025, b + 0.744, z + 0.805], [0.005, 0.047, 0.048]);
        }
    }
    for a in [-0.064, 0.026] {
        for i in js::range(0., 13.) {
            m.box_(RAIL, rgb(0xd4cfbf), [x + a, b + 0.726, z + 0.774 + i * 0.017], [if i == 6. { 0.014 } else { 0.008 }, 0.002, 0.002]);
        }
    }
    for a in [0.109, 0.505] {
        m.rod(RAIL, STAINLESS, [x + a, b + 0.722, z + 0.885], [x + a, b + 0.731, z + 0.885], 0.036, 16., 0.036, true);
        m.rod(RUBBER, DARK, [x + a, b + 0.731, z + 0.885], [x + a, b + 0.737, z + 0.885], 0.029, 16., 0.029, true);
    }
    m.box_(CONTROL, rgb(0x464749), [x + 0.505, b + 0.746, z + 0.885], [0.014, 0.024, 0.047]);
}

// Auxiliary air gauges, switch bank and radio keypad on the extended desk.
fn seoul_panel(m: &CoachMesh, x: f64, y: f64, z: f64, color: f64, cctv: bool, legacy: bool) {
    if cctv {
        // The outboard fascia turns towards the driver and leans back.
        let face =
            |depth: f64| move |u: f64, v: f64| [x - 0.046 + 0.886 * u + 0.09 * v, y + 0.932 + 0.981 * v, z + 0.797 + 0.464 * u - 0.173 * v + depth];
        m.housing(DESK, color, [x, y + 0.856, z + 0.535], [0.539, 0.439, 0.315], 0.026, 'z', 4.);
        m.round(CONTROL, rgb(0x26292f), &face(-0.012), 0., 0., 0.494, 0.335, 0.019, 5.);
        m.ring(RAIL, rgb(0x868888), &face(-0.009), 0., 0., 0.472, 0.308, 0.009, 0.003);
        m.ring_with(TRIM, rgb(0x101218), &face(-0.009), 0., 0., 0.418, 0.268, 0.012, 0.009, &face(-0.002), js::max(0.001, 0.012 - 0.009), 5.);
        for a in SIDES {
            for b in SIDES {
                m.rod(CHROME, BOLT, face(-0.012)(a * 0.223, b * 0.142), face(-0.006)(a * 0.223, b * 0.142), 0.006, 8., 0.006, true);
            }
        }
        let corners = [[-0.246, 0.159], [0.246, 0.159], [0.246, -0.159], [-0.246, -0.159]];
        let rim = corners.into_iter().map(|[u, v]| face(-0.012)(u, v)).collect::<Vec<_>>();
        m.loft(DESK, color, &rim, &rim.iter().copied().map(|[a, h, _]| [a, h, z + 0.491]).collect::<Vec<_>>(), true);
        m.rod(CONTROL, rgb(0x48494a), rim[0], rim[1], 0.009, 12., 0.009, true);
    } else if !legacy {
        m.housing(DESK, color, [x, y + 0.864, z + 0.593], [0.536, 0.464, 0.358], 0.027, 'z', 4.);
        m.housing(CONTROL, rgb(0x1b242a), [x, y + 0.941, z + 0.779], [0.504, 0.266, 0.048], 0.014, 'z', 4.);
        for side in SIDES {
            let cx = x + side * 0.119;
            let cy = y + 0.944;
            let face = |angle: f64, r: f64, depth: f64| [cx + js::cos(angle) * r, cy + js::sin(angle) * r, z + depth];
            m.rod(TRIM, rgb(0x090d10), face(0., 0., 0.798), face(0., 0., 0.823), 0.106, 32., 0.106, true);
            m.rod(CHROME, STAINLESS, face(0., 0., 0.822), face(0., 0., 0.83), 0.096, 32., 0.096, true);
            m.sticker(MONITOR, SCREEN.dial[if side < 0. { 0 } else { 1 }], &flat_at(z + 0.832), cx, cy, 0.18, 0.18);
            m.ring(CHROME, STAINLESS, &flat_at(z + 0.833), cx, cy, 0.188, 0.188, 0.094, 0.006);
        }
    }
    m.housing(DESK, color, [x, y + 0.65, z + 0.907], [0.546, 0.13, 0.38], 0.014, 'z', 4.);
    for i in js::range(0., 5.) {
        for j in js::range(0., 3.) {
            let t = if legacy || cctv { z + 0.916 + 0.053 * j } else { z + 0.819 + 0.071 * j };
            m.box_(CONTROL, rgb(0x1b2428), [x - 0.172 + i * 0.057, y + 0.719, t], [0.052, 0.016, 0.05]);
            m.box_(
                if i == j { LIGHT } else { CONTROL },
                if i == j { rgb(0x85c8ad) } else { rgb(0x919b96) },
                [x - 0.172 + i * 0.057, y + 0.734, t],
                [0.037, 0.015, 0.034],
            );
        }
    }
    let t = if legacy || cctv { z + 1.006 } else { z + 0.933 };
    m.rod(RUBBER, DARK, [x + 0.163, y + 0.715, t], [x + 0.163, y + 0.76, t], 0.062, 18., 0.062, true);
    m.rod(CONTROL, rgb(0xbd2e22), [x + 0.163, y + 0.758, t], [x + 0.163, y + 0.808, t], 0.046, 18., 0.046, true);
}

/// The back rest stays off the wall where the cab is short, on line 4 and Incheon 1.
fn seat_shift(z: f64, g: &CarSpace) -> f64 {
    js::min(0., g.cab_back - 0.08 - (z + 1.925))
}

pub fn driver_cab(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, unoccupied: bool) {
    let b = f.floor;
    let z = -f.length / 2.;
    let d = driving_side(f);
    let x = cab_position(f).x;
    if f.code == "Ke" && !unoccupied {
        return airport_desk(m, x, b, z);
    }
    let body = if f.code.starts_with("K") {
        rgb(0x33353d)
    } else if f.code == "G" {
        rgb(0x676959)
    } else if f.code == "N" {
        rgb(0x978c7c)
    } else {
        rgb(0x5b6265)
    };
    if unoccupied && driverless(&f.code) {
        return covered_desk(m, f);
    }
    let L = x - 0.614;
    let R = x + 0.614;
    // An equipment pedestal under the console, then a single radiused main fascia.
    m.box_(DESK, rgb(0x343934), [x, b + 0.376, z + 0.563], [1.19, 0.741, 0.224]);
    let cross_section = [
        [0.425, 0.527],
        [0.975, 0.527],
        [1.003, 0.536],
        [1.017, 0.551],
        [1.021, 0.664],
        [1.011, 0.689],
        [0.993, 0.705],
        [0.737, 0.707],
        [0.701, 0.717],
        [0.696, 0.729],
        [0.537, 1.093],
        [0.501, 1.11],
        [0.452, 1.101],
        [0.437, 1.029],
        [0.423, 0.769],
    ];
    let side_panel = |a: f64| cross_section.iter().copied().map(|[u, v]| [a, b + v, z + u]).collect::<Vec<_>>();
    m.loft(DESK, body, &side_panel(L), &side_panel(R), true);
    for a in [L, R] {
        m.fill(DESK, body, &(|u: f64, v: f64| [a, b + v, z + u]), &cross_section);
    }
    m.quad(
        DESK,
        PANEL,
        [L + 0.022, b + 0.728, z + 0.692],
        [R - 0.022, b + 0.728, z + 0.692],
        [R - 0.022, b + 1.086, z + 0.545],
        [L + 0.022, b + 1.086, z + 0.545],
        None,
        None,
        None,
    );
    m.box_(RUBBER, rgb(0x202527), [x, b + 1.102, z + 0.512], [1.244, 0.029, 0.071]);
    m.box_(CONTROL, rgb(0x333839), [x, b + 0.665, z + 1.021], [1.207, 0.013, 0.011]);
    if unoccupied {
        m.box_(RUBBER, rgb(0x242a31), [x, b + 0.819, z + 1.594], [0.46, 0.77, 0.083]);
        m.box_(DESK, rgb(0x4b4d4f), [d * (g.half - 0.298), b + 0.619, z + 0.69], [0.299, 1.19, 0.481]);
        return;
    }
    if metro_desk(&*f.code) {
        return metro_console(m, x, b, z, seat_shift(z, g), &*f.code);
    }
    if f.code.starts_with("K") {
        let korail = f.code == "K1";
        let modern = f.number.starts_with("312") || !korail;
        let gauge = x - 0.446;
        if korail {
            korail_controls(m, x, b, z, modern);
        } else {
            instrument(m, x + 0.005, b, z, SCREEN.consist, true, false);
            instrument(m, x - 0.449, b, z, SCREEN.speed, false, false);
            let bank = x + 0.398;
            m.housing(CONTROL, rgb(0x191922), [bank, b + 0.917, z + 0.642], [0.248, 0.324, 0.086], 0.015, 'z', 4.);
            for row in js::range(0., 3.) {
                for col in js::range(0., 3.) {
                    let xx = bank + (col - 1.) * 0.07;
                    let y = b + 1.015 - row * 0.093;
                    m.rod(
                        CHROME,
                        STAINLESS,
                        [xx, y, z + 0.68],
                        [xx, y, z + 0.696],
                        if js::truthy(col) { 0.018 } else { 0.03 },
                        16.,
                        if js::truthy(col) { 0.018 } else { 0.03 },
                        true,
                    );
                    m.rod(
                        if col == 0. || row == 2. { LIGHT } else { CONTROL },
                        [rgb(0x26b186), rgb(0xc92325), rgb(0xf0c22d)][row as usize],
                        [xx, y, z + 0.695],
                        [xx, y, z + 0.702],
                        if js::truthy(col) { 0.013 } else { 0.023 },
                        16.,
                        if js::truthy(col) { 0.013 } else { 0.023 },
                        true,
                    );
                    m.box_(BOARD, rgb(0xdeded7), [xx, y - 0.037, z + 0.686], [0.032, 0.009, 0.002]);
                }
            }
        }
        if !modern {
            m.box_(DESK, body, [x - 0.719, b + 0.839, z + 0.621], [0.294, 0.45, 0.305]);
            m.housing(CONTROL, rgb(0x12171f), [x - 0.699, b + 0.918, z + 0.781], [0.335, 0.249, 0.036], 0.013, 'z', 4.);
            m.housing(TRIM, rgb(0x233944), [x - 0.699, b + 0.93, z + 0.802], [0.305, 0.186, 0.01], 0.009, 'z', 4.);
            m.ring(RAIL, rgb(0x717477), &flat_at(z + 0.808), x - 0.699, b + 0.93, 0.304, 0.187, 0.009, 0.003);
            for j in js::range(0., 6.) {
                m.housing(CONTROL, rgb(0x56575c), [x - 0.797 + j * 0.039, b + 0.813, z + 0.807], [0.025, 0.012, 0.008], 0.003, 'z', 4.);
            }
            m.rod(LIGHT, rgb(0xec991b), [x - 0.57, b + 0.812, z + 0.803], [x - 0.57, b + 0.812, z + 0.811], 0.004, 8., 0.004, true);
        }
        // On Line 9 the gauges stand on the left, clear of the signalling display.
        // Where the desk stands beside an escape door there is no room for them.
        if !matches!(&*f.code, "Kg" | "Kl" | "Kb") {
            seoul_panel(m, x + if d < 0. { -0.98 } else { 0.89 }, b, z, body, korail && modern, !modern);
        }
        m.housing(CONTROL, rgb(0x131920), [x, b + 0.71, z + 0.867], [1.16, 0.014, 0.284], 0.009, 'y', 4.);
        let twin = handle_layout(&*f.code, Some(&*f.number)) == HandleLayout::Twin;
        if korail {
            korail_worktop(m, x, b, z, twin);
        }
        if !korail || !modern {
            for j in js::range(0., 14.) {
                let cx = x - 0.319 + j * 0.045;
                m.box_(RAIL, STAINLESS, [cx, b + 0.76, z + 0.717], [0.041, 0.046, 0.012]);
                m.box_(
                    if js::truthy(j % 3.) { CONTROL } else { LIGHT },
                    [rgb(0xc08d19), rgb(0xdb3533), rgb(0x25864c), rgb(0xebb327)][(j % 4.) as usize],
                    [cx, b + 0.764, z + 0.728],
                    [0.033, 0.031, 0.012],
                );
            }
        }
        if twin {
            twin_worktop(m, x, b, z, korail);
        } else {
            for j in js::range(0., 5.) {
                for k in js::range(0., 2.) {
                    let cx = gauge + 0.025 + j * 0.056;
                    let zz = z + 0.805 + k * 0.085;
                    m.rod(CHROME, BOLT, [cx, b + 0.718, zz], [cx, b + 0.749, zz], 0.022, 16., 0.022, true);
                    m.rod(
                        CONTROL,
                        [rgb(0x939397), rgb(0xdd2929), rgb(0x29965e), rgb(0xd2ac30), rgb(0x34926b)][j as usize],
                        [cx, b + 0.748, zz],
                        [cx, b + 0.757, zz],
                        0.018,
                        16.,
                        0.018,
                        true,
                    );
                    m.box_(BOARD, IVORY, [cx, b + (if korail { 0.724 } else { 0.72 }), zz + 0.028], [0.028, 0.002, 0.009]);
                }
            }
            m.sticker(BOARD, if korail { PLACARD.cab_number } else { PLACARD.ad[3] }, &top_at(b + 0.724), x - 0.304, z + 0.965, 0.148, -0.04);
            m.box_(CHROME, BOLT, [x - 0.019, b + 0.721, z + 0.873], [0.085, 0.007, 0.24]);
            m.box_(RUBBER, DARK, [x - 0.019, b + 0.727, z + 0.873], [0.066, 0.006, 0.23]);
            m.sticker(BOARD, PLACARD.notch, &top_at(b + 0.731), x + 0.028, z + 0.874, 0.03, -0.214);
            m.rod(CHROME, BOLT, [x + 0.109, b + 0.717, z + 0.886], [x + 0.109, b + 0.795, z + 0.877], 0.007, 8., 0.007, true);
            m.rod(RUBBER, DARK, [x + 0.109, b + 0.792, z + 0.877], [x + 0.109, b + 0.816, z + 0.875], 0.021, 12., 0.021, true);
            for i in js::range(0., 4.) {
                for j in js::range(0., 3.) {
                    m.box_(CONTROL, rgb(0x353537), [x + 0.231 + i * 0.041, b + 0.725, z + 0.805 + j * 0.064], [0.039, 0.01, 0.052]);
                    m.box_(
                        LIGHT,
                        if i == 3. && j == 2. { rgb(0xcc2a2d) } else { rgb(0x47b57b) },
                        [x + 0.231 + i * 0.041, b + 0.737, z + 0.805 + j * 0.064],
                        [0.026, 0.01, 0.026],
                    );
                }
            }
        }
        let a = x
            + (if korail {
                if modern {
                    0.551
                } else {
                    -0.553
                }
            } else {
                0.438
            });
        let mic = |t: f64| {
            [
                a + (if korail {
                    if modern {
                        -0.051
                    } else {
                        0.051
                    }
                } else {
                    -0.117
                }) * t
                    * t,
                b + 0.749 + t * 0.425,
                z + 0.922 - 0.07 * t,
            ]
        };
        m.housing(TRIM, DARK, mic(0.), [0.065, 0.057, 0.063], 0.008, 'z', 4.);
        for i in js::range(0., 36.) {
            m.rod(RUBBER, if js::truthy(i % 2.) { rgb(0x35383d) } else { rgb(0x232528) }, mic(i / 36.), mic((i + 1.) / 36.), 0.008, 8., 0.008, true);
        }
        m.rod(CHROME, BOLT, mic(1.), mic(1.04), 0.019, 12., 0.019, true);
        m.rod(RUBBER, DARK, mic(1.02), mic(1.135), 0.021, 14., 0.021, true);
        m.rod(CHROME, BOLT, mic(1.13), mic(1.14), 0.021, 14., 0.021, true);
        let z = z + seat_shift(z, g);
        m.box_(DESK, body, [x, b + 0.235, z + 1.55], [0.332, 0.445, 0.359]);
        m.housing(UPHOLSTERY, rgb(0x326dac), [x, b + 0.478, z + 1.536], [0.503, 0.091, 0.47], 0.041, 'z', 4.);
        m.housing(UPHOLSTERY, rgb(0x326dac), [x, b + 0.824, z + 1.876], [0.51, 0.694, 0.098], 0.045, 'z', 4.);
        return;
    }
    instrument(m, x - 0.298, b, z, SCREEN.speed, false, false);
    instrument(m, x + 0.269, b, z, SCREEN.consist, false, false);
    m.box_(DESK, rgb(0x191f22), [x - 0.013, b + 0.864, z + 0.658], [0.053, 0.182, 0.039]);
    for j in js::range(0., 6.) {
        let y = b + 0.927 - j * 0.024;
        m.box_(
            if j == 0. || j == 4. { LIGHT } else { CONTROL },
            [rgb(0x72e8a3), rgb(0x382e21), rgb(0x544f3b), rgb(0x3c2826), rgb(0xe3a94c), rgb(0x131e27)][j as usize],
            [x - 0.013, y, z + 0.68],
            [0.032, 0.011, 0.007],
        );
    }
    // Throttle scale and instrument legends occupy the shallow horizontal shelf.
    let base = b + 0.711;
    cab_fittings(m, x, z, b, d);
    m.sticker(BOARD, PLACARD.cab_strip, &top_at(base + 0.003), x + 0.315, z + 0.846, 0.411, -0.126);
    for j in js::range(0., 8.) {
        let v = x + 0.138 + j * 0.051;
        let zz = z + 0.879;
        m.box_(RUBBER, rgb(0x262b2c), [v, base + 0.006, zz], [0.035, 0.009, 0.031]);
        let color = if j == 2. {
            rgb(0xab2c1e)
        } else if j == 4. {
            rgb(0x2c9945)
        } else {
            rgb(0xe4e3d2)
        };
        m.rod(CONTROL, color, [v, base + 0.013, zz], [v, base + 0.039, zz + (if j % 3. == 0. { 0.009 } else { -0.008 })], 0.009, 7., 0.009, true);
    }
    for a in [L + 0.038, R - 0.038] {
        for zz in [z + 0.763, z + 0.976] {
            m.rod(CHROME, BOLT, [a, base - 0.004, zz], [a, base + 0.002, zz], 0.007, 6., 0.007, true);
        }
        m.rod(TRIM, BOLT, [a, b + 0.605, z + 1.01], [a, b + 0.605, z + 1.02], 0.009, 7., 0.009, true);
    }
    for j in js::range(0., 3.) {
        let p = x - 0.197 - j * 0.061;
        m.rod(TRIM, rgb(0x202323), [p, base, z + 0.821], [p, base + 0.014, z + 0.821], 0.024, 10., 0.024, true);
        m.rod(
            CONTROL,
            [rgb(0x379764), rgb(0x454947), rgb(0xaf3528)][j as usize],
            [p, base + 0.012, z + 0.821],
            [p, base + 0.025, z + 0.821],
            0.017,
            10.,
            0.017,
            true,
        );
    }
    m.box_(RUBBER, DARK, [x - 0.397, base + 0.023, z + 0.875], [0.037, 0.054, 0.106]);
    m.rod(TRIM, rgb(0x383939), [x - 0.396, base + 0.015, z + 0.844], [x - 0.396, base + 0.091, z + 0.866], 0.011, 8., 0.011, true);
    m.rod(RUBBER, rgb(0x21292c), [x - 0.429, base + 0.091, z + 0.866], [x - 0.358, base + 0.091, z + 0.866], 0.014, 9., 0.014, true);
    m.rod(CONTROL, rgb(0xe8dcc4), [x + 0.321, b + 0.613, z + 1.015], [x + 0.321, b + 0.613, z + 1.032], 0.021, 10., 0.021, true);
    m.rod(CONTROL, rgb(0xe8dcc4), [x + 0.391, b + 0.613, z + 1.015], [x + 0.391, b + 0.613, z + 1.032], 0.021, 10., 0.021, true);
    // Driver's seat, under-console pedals and a gooseneck public-address microphone.
    m.box_(DESK, rgb(0x525a5b), [x, b + 0.219, z + 1.47], [0.314, 0.444, 0.318]);
    m.box_(UPHOLSTERY, rgb(0x263b50), [x, b + 0.468, z + 1.466], [0.472, 0.101, 0.429]);
    m.box_(UPHOLSTERY, rgb(0x253749), [x, b + 0.755, z + 1.713], [0.473, 0.574, 0.082]);
    m.box_(UPHOLSTERY, rgb(0x283e51), [x, b + 1.062, z + 1.711], [0.392, 0.115, 0.08]);
    m.box_(RUBBER, rgb(0x172124), [x, b + 0.069, z + 0.871], [0.673, 0.074, 0.291]);
    for a in SIDES {
        m.box_(DESK, rgb(0x5f6361), [x + a * 0.103, b + 0.124, z + 0.897], [0.127, 0.037, 0.142]);
    }
    let mic = x + 0.551 * d;
    m.housing(RUBBER, rgb(0x202526), [mic, b + 0.742, z + 0.966], [0.077, 0.043, 0.068], 0.009, 'y', 4.);
    m.tube(
        RAIL,
        STAINLESS,
        &[[mic, b + 0.754, z + 0.966], [mic, b + 0.86, z + 0.953], [mic - d * 0.019, b + 0.933, z + 0.895], [mic - d * 0.047, b + 0.953, z + 0.823]],
        0.0075,
        8.,
        false,
    );
    m.rod(TRIM, rgb(0x25272a), [mic - d * 0.047, b + 0.953, z + 0.823], [mic - d * 0.065, b + 0.961, z + 0.793], 0.014, 9., 0.014, true);
    for i in js::range(0., 5.) {
        m.rod(
            TRIM,
            rgb(0x656668),
            [mic - d * (0.046 + i * 0.003), b + 0.953 + i * 0.001, z + 0.823 - i * 0.005],
            [mic - d * (0.047 + i * 0.003), b + 0.954 + i * 0.001, z + 0.822 - i * 0.005],
            0.0146,
            9.,
            0.0146,
            true,
        );
    }
    // Auxiliary cabinet, grab rails and folded evacuation ladder alongside the desk.
    let a = d * (g.half - 0.284);
    m.box_(DESK, rgb(0x8b8678), [a, b + 0.657, z + 0.628], [0.309, 1.288, 0.511]);
    m.box_(CONTROL, rgb(0x333a40), [a, b + 1.015, z + 0.898], [0.284, 0.39, 0.032]);
    m.sticker(BOARD, PLACARD.status, &flat_at(z + 0.918), a, b + 1.077, 0.26, 0.132);
    for i in js::range(0., 4.) {
        m.rod(
            CONTROL,
            if i == 2. { rgb(0x9a1a14) } else { rgb(0x9c9c97) },
            [a + (i - 1.5) * 0.057, b + 0.95, z + 0.917],
            [a + (i - 1.5) * 0.057, b + 0.95, z + 0.947],
            0.013,
            7.,
            0.013,
            true,
        );
    }
    for q in [0.212, 0.735] {
        m.rod(RAIL, STAINLESS, [d * q, b + 0.049, z + 0.397], [d * q, b + 0.846, z + 0.397], 0.023, 8., 0.023, true);
    }
    for i in js::range(0., 5.) {
        m.box_(ALLOY, rgb(0xa6abb0), [d * 0.474, b + 0.115 + i * 0.148, z + 0.416], [0.52, 0.042, 0.052]);
    }
    for q in [0.321, 0.618] {
        m.box_(CONTROL, rgb(0xcfab29), [d * q, b + 0.396, z + 0.465], [0.032, 0.674, 0.024]);
    }
    let left = -d * (g.half - 0.138);
    let intercom_z = z + 1.013;
    m.housing(DESK, rgb(0xa4a190), [left, b + 1.071, intercom_z], [0.052, 0.807, 0.371], 0.021, 'x', 4.);
    m.housing(TRIM, rgb(0x383d3d), [left + d * 0.039, b + 1.019, intercom_z], [0.036, 0.381, 0.206], 0.016, 'x', 4.);
    m.housing(DESK, rgb(0xabae9e), [left + d * 0.058, b + 1.019, intercom_z], [0.011, 0.349, 0.189], 0.009, 'x', 4.);
    m.housing(RUBBER, rgb(0x21262a), [left + d * 0.067, b + 1.022, intercom_z + 0.042], [0.016, 0.299, 0.091], 0.012, 'x', 4.);
    let handset = |p: f64, q: f64| [left + d * p, b + 1.023 + q, intercom_z + 0.044];
    m.tube(
        RUBBER,
        rgb(0x161d20),
        &[
            handset(0.077, -0.116),
            handset(0.096, -0.102),
            handset(0.105, -0.08),
            handset(0.108, -0.048),
            handset(0.108, 0.064),
            handset(0.105, 0.089),
            handset(0.093, 0.109),
            handset(0.077, 0.12),
        ],
        0.018,
        10.,
        false,
    );
    for k in SIDES {
        m.housing(TRIM, rgb(0x34393a), handset(0.079, k * 0.126), [0.049, 0.064, 0.068], 0.012, 'x', 4.);
        for j in js::range(0., 4.) {
            let p = handset(0.105, k * 0.126 + (j - 1.5) * 0.008);
            m.box_(RUBBER, rgb(0x14191b), p, [0.002, 0.003, 0.043]);
        }
        for j in SIDES {
            m.rod(
                ALLOY,
                rgb(0x959a94),
                [left + d * 0.061, b + 1.02 + k * 0.151, intercom_z + j * 0.081],
                [left + d * 0.068, b + 1.02 + k * 0.151, intercom_z + j * 0.081],
                0.005,
                6.,
                0.005,
                true,
            );
        }
    }
    m.housing(TRIM, rgb(0x17232a), [left + d * 0.069, b + 1.12, intercom_z - 0.047], [0.014, 0.058, 0.071], 0.003, 'x', 4.);
    m.box_(LIGHT, rgb(0x62a991), [left + d * 0.077, b + 1.125, intercom_z - 0.047], [0.003, 0.017, 0.048]);
    for j in js::range(0., 4.) {
        for k in SIDES {
            m.housing(
                CONTROL,
                if j == 3. && k == 1. { rgb(0xa44231) } else { rgb(0x45494c) },
                [left + d * 0.069, b + 1.054 - j * 0.037, intercom_z - 0.047 + k * 0.018],
                [0.012, 0.023, 0.026],
                0.003,
                'x',
                2.,
            );
        }
    }
    for j in js::range(0., 6.) {
        m.box_(RUBBER, rgb(0x232721), [left + d * 0.067, b + 0.884 + j * 0.006, intercom_z - 0.045], [0.006, 0.003, 0.063]);
    }
    m.sticker(BOARD, PLACARD.driver, &side_at(left + d * 0.029), intercom_z - 0.009, b + 1.329, -d * 0.211, 0.086);
    m.ring(TRIM, rgb(0x5d5f5c), &side_at(left + d * 0.029), intercom_z - 0.009, b + 1.329, 0.218, 0.092, 0.002, 0.002);
    // Breaker panel mounted above the handset. Each legend belongs to the
    // physical toggle directly above it, with the bank mirrored in the Oedo cab.
    m.housing(DESK, rgb(0xb3af9c), [left, b + 1.596, intercom_z], [0.051, 0.257, 0.37], 0.014, 'x', 4.);
    m.housing(TRIM, rgb(0x757671), [left + d * 0.025, b + 1.596, intercom_z], [0.012, 0.216, 0.309], 0.009, 'x', 4.);
    m.sticker(BOARD, PLACARD.breakers, &side_at(left + d * 0.032), intercom_z, b + 1.596, -d * 0.286, 0.194);
    for j in js::range(0., 6.) {
        let u = intercom_z + d * (2.5 - j) * 0.0445;
        let v = b + 1.651;
        m.housing(RUBBER, rgb(0x15181a), [left + d * 0.035, v, u], [0.013, 0.042, 0.035], 0.003, 'x', 2.);
        m.rod(TRIM, rgb(0x80827e), [left + d * 0.041, v, u], [left + d * 0.048, v, u], 0.0103, 7., 0.0103, true);
        m.rod(
            CONTROL,
            if j == 1. || j == 4. { rgb(0xa02c25) } else { rgb(0x303732) },
            [left + d * 0.046, v, u],
            [left + d * 0.068, v + (if j == 4. { -0.016 } else { 0.016 }), u],
            0.007,
            8.,
            0.009,
            true,
        );
    }
    m.box_(DESK, rgb(0x8b8a7b), [left, b + 1.794, intercom_z], [0.041, 0.153, 0.121]);
    for k in SIDES {
        m.rod(
            CHROME,
            rgb(0x888880),
            [left + d * 0.02, b + 1.694, intercom_z + k * 0.166],
            [left + d * 0.03, b + 1.694, intercom_z + k * 0.166],
            0.006,
            7.,
            0.006,
            true,
        );
    }
    for k in SIDES {
        for h in [0.707, 1.431] {
            m.rod(
                ALLOY,
                rgb(0x92958f),
                [left + d * 0.026, b + h, intercom_z + k * 0.15],
                [left + d * 0.031, b + h, intercom_z + k * 0.15],
                0.007,
                8.,
                0.007,
                true,
            );
        }
    }
    let mut cable: Vec<V> = vec![];
    for i in js::range(0., 54.) {
        let t = i / 53.;
        cable.push([
            left + d * (0.076 + 0.007 * js::cos(t * 98.)),
            b + 0.904 - 0.19 * js::sin(js::PI * t) + 0.007 * js::sin(t * 98.),
            intercom_z + 0.044 - t * 0.091,
        ]);
    }
    m.tube(RUBBER, rgb(0x111819), &cable, 0.005, 4., false);
    // Ceiling header and a sliding sun-screen cassette above the windscreen.
    let y = g.ceiling - 0.125;
    m.box_(DESK, IVORY, [0., y, z + 0.622], [g.half * 1.691, 0.228, 0.194]);
    m.rod(TRIM, rgb(0x393f40), [x - 0.529, y - 0.14, z + 0.684], [x + 0.529, y - 0.14, z + 0.684], 0.026, 9., 0.026, true);
    m.box_(DESK, rgb(0x393e3f), [x, y - 0.164, z + 0.647], [1.047, 0.057, 0.027]);
    for k in SIDES {
        let u = x + k * 0.418;
        m.housing(TRIM, rgb(0x5c5e59), [u, y - 0.151, z + 0.673], [0.041, 0.089, 0.027], 0.006, 'z', 4.);
        m.rod(CHROME, rgb(0xb2b29b), [u, y - 0.163, z + 0.686], [u, y - 0.163, z + 0.694], 0.0065, 8., 0.0065, true);
        m.rod(TRIM, rgb(0x51555a), [u, y - 0.187, z + 0.669], [u, y - 0.218, z + 0.668], 0.006, 7., 0.006, true);
    }
    m.rod(RUBBER, rgb(0x2c3336), [x - 0.452, y - 0.218, z + 0.669], [x + 0.452, y - 0.218, z + 0.669], 0.009, 9., 0.009, true);
}
