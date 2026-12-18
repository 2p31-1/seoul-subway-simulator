//! src/train/airport-desk.ts
#![allow(non_snake_case)]
use crate::js;
use crate::train::airport_display::AIRPORT_SCREENS;
use crate::train::geometry::*;
use crate::train::printing::PLACARD;
use crate::train::util::*;

const BLUE_GREY: f64 = rgb(0x626a80);
const BLACK: f64 = rgb(0x24252a);
const METAL: f64 = rgb(0xbabdc5);

const PITCH: f64 = 0.404;

// AREX delivery film PnVALjQA0xU, 01:58. The right TCMS turns inward.
// Slot 0 is the raised auxiliary monitor at the driver's left.
fn panel(m: &CoachMesh, x: f64, b: f64, z: f64, slot: f64) {
    let aux = slot == 0.;
    let dmi = slot == 2.;
    let width = if aux { 0.318 } else { PITCH };
    let height = if aux { 0.458 } else { 0.349 };
    let offset = if aux { -PITCH * 1.5 - width / 2. } else { (slot - 2.) * PITCH };
    let slope = if aux {
        -1.08
    } else if slot == 3. {
        0.407
    } else {
        0.
    };
    let rise = (height - 0.349) * 0.5;
    let plane = |d: f64| {
        move |u: f64, v: f64| [x + offset + u, b + 0.891 + rise + v, z + 0.608 + js::abs(slope) * width * 0.5 + slope * u - 0.308 * (v + rise) + d]
    };
    let rim = [[-1., 1.], [1., 1.], [1., -1.], [-1., -1.]].into_iter().map(|[i, j]| plane(0.)(width * 0.5 * i, height * 0.5 * j)).collect::<Vec<_>>();
    m.loft(DESK, BLUE_GREY, &rim, &rim.iter().copied().map(|[a, y, _]| [a, y, z + 0.48]).collect::<Vec<_>>(), true);
    m.quad(DESK, BLUE_GREY, rim[0], rim[1], rim[2], rim[3], None, None, None);
    m.rod(CONTROL, BLUE_GREY, rim[0], rim[1], 0.012, 12., 0.012, true);
    if aux {
        m.rod(CONTROL, BLUE_GREY, rim[1], rim[2], 0.011, 12., 0.011, true);
    }
    let w = width - 0.018;
    let h = height - 0.031;
    m.round(TRIM, rgb(0x10121b), &plane(0.004), 0., 0., w, h, 0.009, 5.);
    m.ring_with(CONTROL, rgb(0x393b41), &plane(0.005), 0., 0., w, h, 0.008, 0.005, &plane(0.012), js::max(0.001, 0.008 - 0.005), 5.);
    m.round(CONTROL, BLACK, &plane(0.012), 0., 0., w - 0.01, h - 0.01, 0.005, 5.);
    let sw = w - (if dmi { 0.11 } else { 0.076 });
    let sh = h - (if dmi { 0.089 } else { 0.048 });
    m.ring_with(TRIM, rgb(0x0c0e13), &plane(0.014), 0., 0., sw + 0.015, sh + 0.015, 0.004, 0.008, &plane(0.0125), js::max(0.001, 0.004 - 0.008), 5.);
    if aux {
        // Dark standby glass, with two status bands and the blue power light.
        m.round(DESK, rgb(0x242934), &plane(0.013), 0., 0., sw, sh, 0.003, 5.);
        for y in [-0.066, 0.067] {
            m.round(CONTROL, rgb(0x344464), &plane(0.014), 0., y, 0.11, 0.027, 0.002, 5.);
        }
        m.rod(LIGHT, rgb(0x365dff), plane(0.014)(0.121, -0.197), plane(0.018)(0.121, -0.197), 0.004, 10., 0.004, true);
    } else {
        m.sticker(MONITOR, AIRPORT_SCREENS[(slot - 1.) as usize], &plane(0.013), 0., 0., sw, sh);
    }
    for i in SIDES {
        for j in SIDES {
            let u = i * (w / 2. - 0.015);
            let v = j * (h / 2. - 0.015);
            m.rod(RUBBER, rgb(0x101116), plane(0.011)(u, v), plane(0.015)(u, v), 0.005, 10., 0.005, true);
            m.rod(RAIL, METAL, plane(0.014)(u, v), plane(0.017)(u, v), 0.0033, 6., 0.0033, true);
        }
    }
    if !dmi {
        return;
    }
    let key = |u: f64, v: f64| {
        m.round(CONTROL, rgb(0xd5d5d0), &plane(0.014), u, v, 0.023, 0.021, 0.002, 2.);
        m.round(RUBBER, rgb(0x15171b), &plane(0.016), u, v, 0.019, 0.017, 0.002, 2.);
        m.round(CONTROL, rgb(0x696d73), &plane(0.017), u, v, 0.006, 0.002, 0.001, 1.);
    };
    for i in SIDES {
        for k in js::range(0., 10.) {
            key((k - 4.5) * 0.028, i * 0.135);
        }
        for k in js::range(0., 6.) {
            key(i * 0.161, (k - 2.5) * 0.034);
        }
    }
    for i in js::range(0., 3.) {
        let v = 0.133 - i * 0.011;
        m.rod(
            if js::truthy(i) { CONTROL } else { LIGHT },
            if js::truthy(i) { rgb(0x3c3e40) } else { rgb(0xffbc39) },
            plane(0.014)(0.159, v),
            plane(0.018)(0.159, v),
            0.003,
            8.,
            0.003,
            true,
        );
    }
}

fn controls(m: &CoachMesh, x: f64, b: f64, z: f64) {
    let plate = |u: f64, v: f64, w: f64, h: f64, color: f64| {
        m.housing(DESK, color, [x + u, b + 0.719, z + v], [w, 0.008, h], 0.009, 'y', 3.);
        for i in SIDES {
            for j in SIDES {
                let a = x + u + i * (w / 2. - 0.012);
                let t = z + v + j * (h / 2. - 0.012);
                m.rod(RAIL, METAL, [a, b + 0.723, t], [a, b + 0.726, t], 0.0035, 8., 0.0035, true);
            }
        }
    };
    let button = |u: f64, v: f64, ink: f64, r: f64, guard: bool| {
        let at = |h: f64| [x + u, b + 0.723 + h, z + v];
        m.rod(RUBBER, BLACK, at(0.), at(0.004), r + 0.006, 16., r + 0.006, true);
        m.rod(RAIL, METAL, at(0.004), at(0.022), r + 0.004, 16., r + 0.002, true);
        m.rod(CONTROL, ink, at(0.022), at(0.031), r, 16., r - 0.002, true);
        if guard {
            for d in SIDES {
                m.box_(RAIL, METAL, [x + u + d * (r + 0.004), b + 0.748, z + v], [0.004, 0.044, 0.052]);
            }
            m.ring(CONTROL, rgb(0xeabb22), &top_at(b + 0.724), x + u, z + v, 0.082, 0.084, 0.041, 0.009);
        }
    };
    let red = rgb(0xc53624);
    let green = rgb(0x13a577);
    let yellow = rgb(0xf7c613);
    plate(-0.376, 0.854, 0.391, 0.302, rgb(0x484b5c));
    button(-0.463, 0.834, red, 0.032, true);
    button(-0.236, 0.762, red, 0.03, true);
    button(-0.236, 0.881, yellow, 0.031, false);
    for (i, ink) in [red, yellow, green, red].into_iter().enumerate() {
        let i = i as f64;
        button(-0.483 + i * 0.071, 0.95, ink, 0.018, false);
    }
    for i in js::range(0., 3.) {
        button(-0.433 + i * 0.054, 0.754, if i == 2. { BLACK } else { green }, 0.014, false);
    }
    m.housing(RAIL, METAL, [x - 0.344, b + 0.731, z + 0.85], [0.104, 0.014, 0.119], 0.007, 'y', 4.);
    m.housing(RUBBER, BLACK, [x - 0.344, b + 0.743, z + 0.85], [0.076, 0.02, 0.096], 0.006, 'y', 4.);
    m.rod(RUBBER, BLACK, [x - 0.344, b + 0.751, z + 0.85], [x - 0.344, b + 0.817, z + 0.838], 0.033, 12., 0.016, true);
    m.housing(CONTROL, rgb(0x373941), [x - 0.344, b + 0.823, z + 0.836], [0.066, 0.022, 0.043], 0.008, 'z', 4.);
    // Shared animated master handle pivots at (0,.725,.896).
    plate(0., 0.862, 0.334, 0.315, BLACK);
    m.ring(RAIL, rgb(0x888c93), &top_at(b + 0.724), x, z + 0.896, 0.056, 0.22, 0.008, 0.004);
    m.round(RUBBER, rgb(0x090b0d), &top_at(b + 0.725), x, z + 0.896, 0.048, 0.212, 0.004, 5.);
    m.sticker(BOARD, PLACARD.notch, &top_at(b + 0.726), x - 0.05, z + 0.896, 0.038, -0.211);
    m.rod(RAIL, rgb(0xf9b324), [x + 0.085, b + 0.722, z + 0.758], [x + 0.085, b + 0.739, z + 0.758], 0.019, 12., 0.019, true);
    m.housing(CONTROL, BLACK, [x + 0.085, b + 0.75, z + 0.758], [0.019, 0.034, 0.047], 0.005, 'z', 4.);
    m.rod(RAIL, METAL, [x + 0.118, b + 0.723, z + 0.903], [x + 0.118, b + 0.821, z + 0.9], 0.009, 10., 0.009, true);
    m.rod(CONTROL, BLACK, [x + 0.118, b + 0.807, z + 0.9], [x + 0.118, b + 0.841, z + 0.9], 0.024, 16., 0.018, true);
    plate(0.419, 0.963, 0.34, 0.171, BLACK);
    m.sticker(BOARD, PLACARD.cab_strip, &top_at(b + 0.724), x + 0.419, z + 0.947, 0.305, -0.095);
    for i in js::range(0., 8.) {
        button(0.285 + i * 0.038, 0.999, if i == 6. { red } else { BLACK }, 0.011, false);
    }
    // Handset docked just below the raised return screen.
    let a = x - 0.684;
    m.housing(RUBBER, rgb(0x13151a), [a, b + 0.737, z + 0.911], [0.086, 0.041, 0.235], 0.012, 'y', 4.);
    for i in SIDES {
        let t = z + 0.911 + i * 0.079;
        m.housing(CONTROL, BLACK, [a, b + 0.77, t], [0.074, 0.038, 0.064], 0.017, 'y', 4.);
        for j in js::range(0., 4.) {
            m.box_(RUBBER, rgb(0x131519), [a, b + 0.789, t - 0.012 + j * 0.008], [0.038, 0.002, 0.003]);
        }
    }
    m.housing(CONTROL, rgb(0x383b42), [a, b + 0.778, z + 0.911], [0.046, 0.023, 0.116], 0.009, 'y', 4.);
    for i in js::range(0., 3.) {
        for j in js::range(0., 4.) {
            m.box_(CONTROL, rgb(0x90959a), [a + (i - 1.) * 0.011, b + 0.79, z + 0.887 + j * 0.015], [0.007, 0.002, 0.007]);
        }
    }
}

// Dimensions estimated against a 3.12 m bodyshell. Assembly ends at the
// nose shelf (z+.48), leaving wipers and front glass to the exterior model.
pub fn airport_desk(m: &CoachMesh, seat: f64, b: f64, z: f64) {
    let x = seat - 0.022;
    m.housing(DESK, BLUE_GREY, [x, b + 0.634, z + 0.765], [1.284, 0.164, 0.57], 0.029, 'z', 4.);
    m.box_(DESK, rgb(0x363b49), [x, b + 0.303, z + 0.575], [1.21, 0.606, 0.19]);
    m.housing(DESK, BLUE_GREY, [x - 0.79, b + 0.55, z + 0.785], [0.37, 0.332, 0.61], 0.023, 'z', 4.);
    m.housing(DESK, BLUE_GREY, [x + 1.16, b + 0.615, z + 0.724], [1.07, 0.202, 0.488], 0.021, 'z', 4.);
    m.housing(DESK, BLUE_GREY, [x + 1.16, b + 0.757, z + 0.578], [1.07, 0.123, 0.196], 0.015, 'z', 4.);
    for i in js::range(0., 4.) {
        panel(m, x, b, z, i);
    }
    controls(m, x, b, z);
}
