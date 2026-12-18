//! src/train/line2-controls.ts
#![allow(non_snake_case)]
use crate::js;
use crate::train::geometry::*;
use crate::train::printing::PLACARD;
use crate::train::util::*;

const STEEL: f64 = rgb(0xb9b9b4);
const BLACK: f64 = rgb(0x1e2021);

// One-handle controller with a shallow curved grip and a polished shaft.
// Pivot retained at the origin so every notch moves the whole assembly.
pub fn metro_grip(m: &CoachMesh) {
    m.rod(RAIL, STEEL, [0., 0., 0.], [0., 0.125, 0.], 0.009, 16., 0.009, true);
    m.rod(TRIM, rgb(0x363738), [0., 0.01, 0.], [0., 0.037, 0.], 0.014, 16., 0.009, true);
    m.rod(CONTROL, BLACK, [0., 0.106, 0.], [0., 0.127, 0.], 0.013, 16., 0.024, true);
    m.tube(
        CONTROL,
        rgb(0x292929),
        &[[-0.094, 0.117, 0.003], [-0.074, 0.121, 0.], [-0.04, 0.124, 0.], [0.04, 0.124, 0.], [0.074, 0.121, 0.], [0.094, 0.117, 0.003]],
        0.014,
        16.,
        false,
    );
    for d in SIDES {
        m.rod(CONTROL, rgb(0x282a2d), [d * 0.094, 0.117, 0.003], [d * 0.101, 0.115, 0.003], 0.014, 16., 0.008, true);
        m.rod(RAIL, rgb(0x868885), [d * 0.063, 0.122, 0.], [d * 0.066, 0.121, 0.], 0.0144, 16., 0.0144, true);
    }
}

// Two removable switch plates, divided by the controller and its gated slot.
// The smaller right-hand reverser and guarded buttons are visual fittings.
pub fn metro_worktop(m: &CoachMesh, x: f64, b: f64, z: f64) {
    let point = |u: f64, v: f64, h: f64| [x + u, b + h, z + v];
    let at = top_at(b + 0.726);
    let disc = |u: f64, v: f64, y: f64, h: f64, r: f64, c: f64, mat: Finish, r2: f64| {
        m.rod(mat, c, point(u, v, y), point(u, v, y + h), r, 16., r2, true);
    };
    let panel = |u: f64, v: f64, w: f64, h: f64| {
        m.housing(DESK, rgb(0x313338), point(u, v, 0.723), [w, 0.006, h], 0.004, 'y', 4.);
        m.ring(RAIL, rgb(0xa29f95), &top_at(b + 0.727), x + u, z + v, w - 0.009, h - 0.009, 0.012, 0.002);
        for i in SIDES {
            for j in SIDES {
                let a = u + i * (w / 2. - 0.014);
                let t = v + j * (h / 2. - 0.014);
                disc(a, t, 0.726, 0.002, 0.004, STEEL, RAIL, 0.004);
                m.rod(TRIM, BLACK, point(a - 0.002, t, 0.728), point(a + 0.002, t, 0.728), 0.0007, 4., 0.0007, true);
            }
        }
    };
    panel(-0.382, 0.891, 0.564, 0.281);
    panel(0.368, 0.891, 0.568, 0.281);
    panel(-0.022, 0.891, 0.106, 0.268);
    panel(-0.819, 0.899, 0.247, 0.252);
    m.round(RUBBER, rgb(0x060708), &at, x - 0.022, z + 0.891, 0.042, 0.219, 0.003, 5.);
    m.ring(RAIL, rgb(0xcac7bc), &top_at(b + 0.728), x - 0.022, z + 0.891, 0.051, 0.231, 0.003, 0.003);
    for d in SIDES {
        for i in js::range(0., 15.) {
            let tick = if i == 5. { 0.014 } else { 0.008 };
            m.box_(BOARD, rgb(0xe0d8bc), point(-0.022 + d * 0.033, 0.795 + 0.0137 * i, 0.729), [tick, 0.001, 0.002]);
        }
    }
    // Small instruction plates flank the neutral position.
    m.sticker(BOARD, PLACARD.driver, &top_at(b + 0.728), x - 0.15, z + 0.884, 0.055, -0.177);
    m.sticker(BOARD, PLACARD.cab_strip, &top_at(b + 0.728), x + 0.391, z + 0.832, 0.404, -0.097);
    let knob = |u: f64, v: f64, c: f64, guard: bool| {
        disc(u, v, 0.726, 0.007, 0.029, BLACK, RUBBER, 0.029);
        disc(u, v, 0.733, 0.006, 0.026, STEEL, RAIL, 0.024);
        disc(u, v, 0.739, 0.014, 0.022, BLACK, CONTROL, 0.022);
        disc(u, v, 0.753, 0.008, 0.019, c, CONTROL, 0.019);
        disc(u, v, 0.761, 0.003, 0.019, c, CONTROL, 0.015);
        if guard {
            for d in SIDES {
                m.box_(RAIL, rgb(0x959590), point(u + d * 0.026, v, 0.748), [0.004, 0.036, 0.048]);
            }
            m.box_(TRIM, rgb(0x484d50), point(u, v - 0.023, 0.75), [0.054, 0.039, 0.004]);
            m.box_(RAIL, STEEL, point(u, v - 0.021, 0.769), [0.058, 0.006, 0.007]);
        }
    };
    for j in js::range(0., 2.) {
        for i in js::range(0., 5.) {
            let u = -0.606 + 0.084 * i;
            let v = 0.832 + j * 0.103;
            let c = vec![
                rgb(0x309567),
                rgb(0xd32927),
                rgb(0x303435),
                rgb(0x469365),
                rgb(0xbc2929),
                rgb(0x28333b),
                rgb(0x892429),
                rgb(0xbd9439),
                rgb(0x373c40),
                rgb(0x1d8854),
            ][(i + 5. * j) as usize];
            knob(u, v, c, i == 1. || i == 4.);
            m.box_(BOARD, rgb(0xd8cfb1), point(u, v + 0.037, 0.727), [0.046, 0.002, 0.011]);
        }
    }
    for i in js::range(0., 8.) {
        let a = 0.214 + 0.0505 * i;
        let v = 0.842;
        disc(a, v, 0.727, 0.009, 0.016, rgb(0x878583), RAIL, 0.016);
        disc(a, v, 0.736, 0.004, 0.012, BLACK, CONTROL, 0.012);
        m.rod(RAIL, STEEL, point(a, v, 0.739), point(a, v + 0.009, 0.761), 0.005, 9., 0.005, true);
        m.rod(
            CONTROL,
            if i == 5. { rgb(0xb8352d) } else { rgb(0x383838) },
            point(a, v + 0.006, 0.755),
            point(a, v + 0.015, 0.779),
            0.008,
            10.,
            0.006,
            true,
        );
    }
    disc(0.144, 0.861, 0.727, 0.014, 0.032, STEEL, RAIL, 0.032);
    disc(0.144, 0.861, 0.741, 0.008, 0.026, BLACK, CONTROL, 0.026);
    m.rod(RAIL, STEEL, point(0.144, 0.861, 0.749), point(0.123, 0.877, 0.812), 0.008, 10., 0.008, true);
    m.rod(CONTROL, BLACK, point(0.123, 0.877, 0.809), point(0.12, 0.883, 0.836), 0.015, 14., 0.015, true);
    for i in js::range(0., 4.) {
        let a = 0.322 + i * 0.084;
        disc(a, 0.957, 0.727, 0.012, 0.029, STEEL, RAIL, 0.029);
        disc(a, 0.957, 0.739, 0.012, 0.024, rgb(0x282929), CONTROL, 0.024);
        m.box_(CONTROL, rgb(0x656766), point(a, 0.957, 0.753), [0.014, 0.023, 0.042]);
    }
    for i in js::range(0., 4.) {
        for j in js::range(0., 3.) {
            let u = -0.892 + i * 0.048;
            let v = 0.834 + j * 0.068;
            m.housing(CONTROL, rgb(0x46484b), point(u, v, 0.735), [0.039, 0.017, 0.051], 0.004, 'y', 4.);
            m.box_(if j == 2. && i == 2. { LIGHT } else { RAIL }, rgb(0x9daca1), point(u, v - 0.015, 0.744), [0.021, 0.002, 0.005]);
        }
    }
    // Hinged rotary selector below the TGIS and a key barrel.
    m.housing(RAIL, STEEL, point(0.746, 0.917, 0.727), [0.113, 0.011, 0.103], 0.008, 'y', 4.);
    disc(0.746, 0.917, 0.731, 0.017, 0.036, rgb(0x272727), CONTROL, 0.036);
    m.box_(CONTROL, rgb(0x444547), point(0.746, 0.917, 0.759), [0.019, 0.038, 0.067]);
    disc(0.225, 0.957, 0.727, 0.017, 0.023, STEEL, RAIL, 0.023);
    m.box_(TRIM, BLACK, point(0.225, 0.957, 0.744), [0.019, 0.003, 0.004]);
}
