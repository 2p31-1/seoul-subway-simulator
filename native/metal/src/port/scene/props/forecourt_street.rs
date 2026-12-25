//! Free-standing fixtures, never a list of sites. Metres, +Y up, +Z to
//! the street, p at the centre of the footprint on finished paving.
//! Caller reserves the rotated local XYZ size, checks circulation, and
//! selects one Lod via Lod::at (Near <25 m, Mid through 80 m).
use super::*;
use crate::canvas::{Pen, canvas_map, hex};
use crate::material::Material;

mod finishes;

// Sidewalk photograph 20141019n20956, four courses of glass block over
// granite. The approximate eight-block end gives the scale. The rear and
// the grille on top are inferred. No pasted notices or operator marks.
/// Long axis X. Keep the entire upper grille clear.
pub fn subway_vent(b: &Batch, p: Vector3, yaw: f64, seed: u32, lod: Lod) -> Vector3 {
    let f = Frame::new(b, p, yaw);
    let stone = [0xb7a695, 0xc1b5a4, 0xb3aaa1][seed as usize % 3];
    let panels = finishes::blocks(b);
    f.block(0., 0.23, 0., 6.28, 0.46, 1.88, stone);
    f.block(0., 0.505, 0., 6.32, 0.09, 1.92, 0xc6b9a8);
    f.block(0., 0.95, 0., 5.996, 0.80, 1.596, 0x788078);
    f.block(0., 1.432, 0., 5.95, 0.164, 1.55, 0x595955);
    f.block(0., 1.518, 0., 6.02, 0.034, 1.62, 0x7b7d77);
    f.pad(panels.grate, 0., 1.537, 0., 5.91, 1.51, 0xffffff);
    for i in 0..4 {
        let side = Frame::new(b, p, yaw + f64::from(i) * js::PI / 2.);
        let (w, d, mat, bays) = if i % 2 == 0 {
            (6., 1.60, panels.long, 8)
        } else {
            (1.60, 6., panels.short, 2)
        };
        side.panel(mat, 0., 0.95, d / 2., w, 0.8, 0xffffff);
        if lod == Lod::Near {
            let base = d / 2. + 0.143;
            side.face(0., 0.232, base, w + 0.28, 0.009, 0x958478);
            side.face(0., 0.45, base, w + 0.28, 0.018, 0x908273);
            side.face(0., 1.359, d / 2. - 0.021, w - 0.05, 0.018, 0x434541);
            for j in 1..bays {
                let x = (w + 0.28) * (f64::from(j) / f64::from(bays) - 0.5);
                side.face(x, 0.228, base + 0.001, 0.008, 0.456, 0x746960);
                side.face(x, 0.505, base + 0.02, 0.007, 0.09, 0x81786d);
                if i % 2 == 0 {
                    let q = *Quaternion::default().set_from_euler(Euler::ordered(0., side.yaw, js::PI / 4., Order::YXZ));
                    let m = *Matrix4::new().compose(side.at(x, 0.232, base + 0.003), q, v3(0.073, 0.073, 1.));
                    b.add(&UNITS.plane, Mat::BASE, &m, 0x615a54);
                }
            }
        }
    }
    if lod == Lod::Near {
        f.block(0., 0.031, 0., 6.29, 0.062, 1.89, 0x968979);
        for s in [-1., 1.] {
            f.block(0., 1.542, s * 0.773, 5.99, 0.023, 0.037, 0x97988f);
            f.block(2.971 * s, 1.542, 0., 0.032, 0.023, 1.509, 0x97988f);
            for i in -3..=3 {
                f.floor(f64::from(i) * 0.815, 1.555, s * 0.773, 0.022, 0.022, 0x454847);
            }
        }
        for i in -3..=3 {
            f.block(f64::from(i) * 0.739, 1.542, 0., 0.031, 0.018, 1.509, 0x999a94);
        }
    }
    // Coping joints project 3 mm beyond the stone. Leave 2 mm per side.
    v3(6.33, 1.56, 1.93)
}

// Mapo inspection photo 805104_503619_103: radiused ribbed shell and
// meter window on a single hinged door. Closed face, plinth, proportions
// and latch are estimates. No real identifier or electrical schematic.
/// Door toward +Z. The returned size excludes service clearance.
pub fn street_cabinet(b: &Batch, p: Vector3, yaw: f64, seed: u32, lod: Lod) -> Vector3 {
    let f = Frame::new(b, p, yaw);
    let shell = [0x949084, 0x8a8984, 0x7b8081][seed as usize % 3];
    let lip = 0x686964;
    f.block(0., 0.061, 0., 0.85, 0.122, 0.612, 0x96918a);
    f.block(0., 0.347, 0., 0.589, 0.454, 0.394, lip);
    f.block(0., 1.094, -0.024, 0.75, 1.07, 0.49, shell);
    f.block(0., 1.096, 0.224, 0.726, 1.041, 0.026, 0x353633);
    f.block(0., 1.097, 0.253, 0.704, 1.018, 0.048, shell);
    f.block(0., 1.647, 0., 0.792, 0.046, 0.588, 0xa5a49a);
    f.block(-0.097, 1.394, 0.281, 0.353, 0.149, 0.015, lip);
    f.face(-0.097, 1.394, 0.291, 0.314, 0.113, 0x354042);
    f.block(0.268, 1.048, 0.29, 0.043, 0.153, 0.034, 0x383b3d);
    if lod == Lod::Near {
        f.block(0., 0.142, 0., 0.706, 0.042, 0.49, 0x737570);
        f.block(0., 0.554, 0., 0.695, 0.05, 0.461, 0x525352);
        f.block(0., 1.619, 0.278, 0.776, 0.022, 0.036, lip);
        f.block(0.268, 1.062, 0.309, 0.022, 0.102, 0.013, 0xbcbdb4);
        f.face(0.268, 1.021, 0.317, 0.008, 0.012, 0x303335);
        f.face(-0.123, 1.392, 0.293, 0.18, 0.074, 0x98a6a1);
        f.face(-0.126, 1.397, 0.295, 0.136, 0.029, 0x3f504e);
        f.face(-0.097, 1.429, 0.297, 0.286, 0.006, 0xbcc7c1);
        for side in [-1., 1.] {
            for i in 0..4 {
                let z = -0.178 + f64::from(i) * 0.106;
                f.block(side * 0.38, 1.102, z, 0.026, 1.019, 0.039, lip);
            }
            for y in [1.334, 1.454] {
                f.face(-0.097 + 0.166 * side, y, 0.29, 0.009, 0.009, 0xcdccc3);
            }
            for z in [-0.218, 0.218] {
                f.block(side * 0.319, 0.17, z, 0.029, 0.023, 0.029, 0x545750);
            }
        }
        for y in [0.775, 1.425] {
            f.block(-0.356, y, 0.238, 0.035, 0.107, 0.049, 0x5d5d57);
            f.block(-0.365, y, 0.24, 0.023, 0.126, 0.023, 0xb8b5aa);
        }
        for j in 0..5 {
            let y = 0.726 + f64::from(j) * 0.029;
            f.face(-0.122, y, 0.279, 0.278, 0.012, 0x42433e);
            f.block(-0.122, y + 0.009, 0.281, 0.282, 0.009, 0.015, 0xa29f94);
        }
    }
    v3(0.85, 1.68, 0.64)
}

// Dongjak facilities corporation, View01_20240522: six 5.9 × 0.7 m
// banners. Keep the gaps, rollers and anonymous header distinct. This
// is not a banner hung from a railing or a building.
/// Two feet on X, readable side +Z. Seed varies the sequence and empty row.
pub fn banner_rack(b: &Batch, p: Vector3, yaw: f64, seed: u32, lod: Lod) -> Vector3 {
    let f = Frame::new(b, p, yaw);
    let back = Frame::new(b, p, yaw + js::PI);
    let near = lod == Lod::Near;
    let notices = finishes::notices(b);
    for side in [-1., 1.] {
        let x = 3.02 * side;
        f.block(x, 0.066, 0., 0.35, 0.132, 0.458, 0x85837b);
        f.block(x, 3.075, 0., 0.132, 5.94, 0.144, 0x848687);
        f.block(2.947 * side, 3.186, 0., 0.029, 4.766, 0.082, 0x474e4d);
        if near {
            f.block(x, 0.152, 0., 0.292, 0.042, 0.364, 0x676663);
            f.block(x, 6.047, 0., 0.147, 0.028, 0.161, 0xb0aea4);
            f.block(x, 0.487, 0.076, 0.087, 0.298, 0.032, 0x656b6a);
            f.face(x, 0.494, 0.094, 0.054, 0.027, 0x282b2b);
            for dx in [-0.103, 0.103] {
                for z in [-0.139, 0.139] {
                    f.block(x + dx, 0.184, z, 0.029, 0.032, 0.029, 0xb3afa8);
                }
            }
        }
    }
    f.block(0., 5.766, 0., 5.932, 0.516, 0.106, 0x626b6c);
    f.panel(notices[6], 0., 5.766, 0.056, 5.87, 0.474, 0xffffff);
    if near {
        f.block(0., 6.022, 0., 5.93, 0.036, 0.171, 0x9e9e96);
        f.block(0., 0.863, 0., 5.925, 0.061, 0.081, 0x656b6b);
    }
    for row in 0..6 {
        let y = 1.289 + row as f64 * 0.754;
        if seed & 1 != 0 && row == 1 {
            continue;
        }
        let graphic = notices[(row + (seed % 6) as usize) % 6];
        f.panel(graphic, 0., y, 0.017, 5.9, 0.7, 0xffffff);
        if near {
            f.block(0., y, 0., 5.90, 0.7, 0.028, 0xe0dccd);
            for side in [-1., 1.] {
                f.block(side * 2.933, y, 0.018, 0.035, 0.708, 0.027, 0xb3b09f);
                f.face(0., y + side * 0.339, 0.019, 5.85, 0.009, 0xb1aea3);
            }
        } else {
            back.face(0., y, 0.014, 5.90, 0.70, 0xe0dccd);
        }
    }
    v3(6.4, 6.07, 0.46)
}

#[cfg(test)]
pub(super) fn samples(test: &mut impl FnMut(&str, usize, &dyn Fn(&Batch, Vector3, f64, u32, Lod) -> Vector3)) {
    test("Forecourt-SubwayVent", 600, &subway_vent);
    test("Forecourt-StreetCabinet", 600, &street_cabinet);
    test("Forecourt-BannerRack", 600, &banner_rack);
}

#[cfg(test)]
mod tests;
