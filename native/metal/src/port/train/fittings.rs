//! src/train/fittings.ts
#![allow(non_snake_case)]
use crate::js;
use crate::train::geometry::*;
use crate::train::printing::PLACARD;
use crate::train::util::*;

pub fn cab_fittings(m: &CoachMesh, x: f64, z: f64, b: f64, d: f64) {
    let base = b + 0.711;
    // Deep textured hood, light bar, and trim on both sides of the displays.
    m.housing(DESK, rgb(0x363d3c), [x, b + 1.104, z + 0.565], [1.234, 0.035, 0.156], 0.011, 'y', 4.);
    m.housing(RUBBER, rgb(0x21282a), [x, b + 1.098, z + 0.639], [1.232, 0.019, 0.021], 0.007, 'z', 4.);
    for side in SIDES {
        let edge = x + side * 0.593;
        let p = [[edge, b + 0.738, z + 0.693], [edge, b + 1.093, z + 0.537], [edge, b + 1.093, z + 0.621], [edge, b + 0.755, z + 0.745]];
        m.quad(DESK, rgb(0x29302f), p[0], p[1], p[2], p[3], None, None, None);
        m.tube(TRIM, rgb(0x5a6261), &p, 0.0048, 6., true);
        let layer = |offset: f64| move |u: f64, v: f64| [edge - side * 0.028 + u, b + 0.917 + v, z + 0.645 - 0.409 * v + offset];
        m.round(CONTROL, rgb(0x322f2a), &layer(0.005), 0., 0., 0.032, 0.202, 0.006, 5.);
        for i in js::range(0., 5.) {
            let v = -0.074 + i * 0.036;
            m.rod(TRIM, rgb(0x121416), layer(0.006)(0., v), layer(0.011)(0., v), 0.0114, 9., 0.0114, true);
            m.rod(
                if i == 3. { LIGHT } else { GEL },
                if i == 3. { rgb(0xffb22e) } else { rgb(0x52574d) },
                layer(0.01)(0., v),
                layer(0.014)(0., v),
                0.0082,
                9.,
                0.0082,
                true,
            );
        }
    }
    // A printed station sequence in a spring-loaded document holder.
    let px = x + d * 0.805;
    let pz = z + 0.661;
    let doc = |layer: f64| move |u: f64, v: f64| [px + u, b + 0.922 + v, pz + d * u * 0.275 - v * 0.145 + layer];
    m.round(DESK, rgb(0x252a2d), &doc(0.002), 0., 0., 0.281, 0.348, 0.013, 5.);
    m.ring_with(ALLOY, rgb(0x919395), &doc(0.006), 0., 0., 0.277, 0.344, 0.012, 0.006, &doc(0.012), js::max(0.001, 0.012 - 0.006), 5.);
    m.round(DESK, rgb(0x474d4b), &doc(0.009), 0., 0., 0.268, 0.331, 0.007, 5.);
    m.sticker(BOARD, PLACARD.run_sheet, &doc(0.014), 0., -0.004, 0.234, 0.298);
    m.rod(TRIM, rgb(0x535552), doc(0.02)(-0.04, 0.147), doc(0.02)(0.04, 0.147), 0.0114, 10., 0.0114, true);
    m.rod(CHROME, rgb(0xd1cfbf), doc(0.028)(-0.034, 0.141), doc(0.028)(0.034, 0.141), 0.0051, 9., 0.0051, true);
    for k in SIDES {
        m.rod(ALLOY, rgb(0x777c80), doc(0.004)(k * 0.113, -0.131), [px + k * 0.099, b + 0.703, pz + 0.021], 0.008, 7., 0.008, true);
        m.rod(CHROME, rgb(0xbcbcaf), doc(0.011)(k * 0.122, -0.148), doc(0.014)(k * 0.122, -0.148), 0.004, 7., 0.004, true);
    }
    m.rod(CONTROL, rgb(0x28587c), doc(0.024)(0.115, -0.08), doc(0.024)(0.115, 0.092), 0.0058, 8., 0.0058, true);
    m.rod(ALLOY, rgb(0xb8b5aa), doc(0.024)(0.115, -0.095), doc(0.024)(0.115, -0.08), 0.0013, 7., 0.0058, true);
    m.rod(TRIM, rgb(0x454b50), doc(0.024)(0.115, 0.087), doc(0.024)(0.115, 0.12), 0.0068, 8., 0.0068, true);
    // Anti-slip bezel, physical notch index and a screw-fastened controller plate.
    m.housing(TRIM, rgb(0x293031), [x - 0.022, base + 0.001, z + 0.87], [0.142, 0.016, 0.284], 0.013, 'y', 4.);
    m.housing(RUBBER, rgb(0x0b0f10), [x - 0.022, base + 0.012, z + 0.87], [0.061, 0.009, 0.245], 0.016, 'y', 4.);
    m.sticker(BOARD, PLACARD.notch, &top_at(base + 0.016), x + 0.023, z + 0.875, 0.033, -0.244);
    for s in SIDES {
        for t in SIDES {
            m.rod(
                ALLOY,
                rgb(0x979890),
                [x - 0.022 + s * 0.061, base + 0.008, z + 0.871 + t * 0.131],
                [x - 0.022 + s * 0.061, base + 0.011, z + 0.871 + t * 0.131],
                0.004,
                7.,
                0.004,
                true,
            );
        }
    }
    m.sticker(BOARD, PLACARD.turn_label, &top_at(base + 0.006), x - 0.393, z + 0.783, 0.172, -0.038);
    m.sticker(BOARD, PLACARD.button_label, &top_at(base + 0.006), x - 0.264, z + 0.931, 0.203, -0.036);
    m.sticker(BOARD, PLACARD.lock_label, &flat_at(z + 1.023), x - 0.307, b + 0.602, 0.217, 0.037);
    m.sticker(BOARD, PLACARD.safety, &flat_at(z + 0.652), x - 0.277, b + 1.101, 0.11, 0.021);
    m.sticker(BOARD, PLACARD.register, &flat_at(z + 0.652), x + 0.456, b + 1.102, 0.079, 0.028);
    // Detented rotary selector base, metal rings around the toggles and buttons.
    m.housing(TRIM, rgb(0x202628), [x - 0.396, base + 0.006, z + 0.881], [0.09, 0.016, 0.141], 0.009, 'y', 4.);
    for i in js::range(0., 4.) {
        m.box_(RAIL, rgb(0x73756c), [x - 0.423, base + 0.018, z + 0.827 + i * 0.032], [0.016, 0.003, 0.006]);
    }
    for offset in [-0.197, -0.258, -0.319] {
        let xx = x + offset;
        m.rod(CHROME, rgb(0x999997), [xx, base + 0.001, z + 0.821], [xx, base + 0.011, z + 0.821], 0.027, 14., 0.027, true);
        m.rod(RUBBER, rgb(0x191c1e), [xx, base + 0.009, z + 0.821], [xx, base + 0.016, z + 0.821], 0.022, 14., 0.022, true);
        m.rod(
            GEL,
            if offset == -0.197 {
                rgb(0x477d58)
            } else if offset == -0.319 {
                rgb(0xb53124)
            } else {
                rgb(0x525455)
            },
            [xx, base + 0.024, z + 0.821],
            [xx, base + 0.026, z + 0.821],
            0.016,
            14.,
            0.014,
            true,
        );
    }
    for j in js::range(0., 8.) {
        let v = x + 0.138 + j * 0.051;
        let zz = z + 0.879;
        m.rod(ALLOY, rgb(0x9e9d97), [v, base + 0.008, zz], [v, base + 0.02, zz], 0.012, 9., 0.011, true);
        m.rod(TRIM, rgb(0x525454), [v, base + 0.018, zz], [v, base + 0.021, zz], 0.009, 9., 0.009, true);
    }
    // Removable faceplates, recessed loudspeaker slots and a stepped front lip.
    m.box_(TRIM, rgb(0x4f5450), [x, b + 0.664, z + 1.023], [1.175, 0.003, 0.004]);
    for k in [-0.489, -0.094, 0.059, 0.54] {
        m.box_(RUBBER, rgb(0x252a29), [x + k, b + 0.711, z + 0.869], [0.002, 0.004, 0.246]);
        m.box_(RUBBER, rgb(0x24282b), [x + k, b + 0.613, z + 1.023], [0.002, 0.121, 0.002]);
    }
    for j in js::range(0., 5.) {
        m.box_(RUBBER, rgb(0x1b2223), [x + 0.176, b + 0.575 + j * 0.014, z + 1.022], [0.111, 0.005, 0.003]);
    }
    for k in [-0.454, -0.118, 0.084, 0.518] {
        for zz in [z + 0.766, z + 0.982] {
            m.rod(CHROME, rgb(0xbcbcb2), [x + k, base - 0.007, zz], [x + k, base + 0.002, zz], 0.0067, 9., 0.0067, true);
            m.box_(RUBBER, rgb(0x282d2b), [x + k, base + 0.0023, zz], [0.009, 0.001, 0.0014]);
        }
    }
}
