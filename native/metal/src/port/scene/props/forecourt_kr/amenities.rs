//! Freestanding fittings. +Z faces the public. Ground-centred bounds in metres
//! exclude buried anchors, like the other street models. Photo numbers refer to
//! the survey ledger. Dimensions are estimates. No letters, crests or logos.
//! No smoking enclosure could be identified at the surveyed exits. Goksan's
//! flagpoles and Chuncheon's low stone posts already have site-specific models.
use super::super::{
    fittings_kr::{self, Fitting},
    form::{Form, GLOSSY, LENS, MATTE, METAL, Made},
    square_kr::{self, Stand},
    street_kr::{self, Street, mesh_of},
    street_more_kr::{self, More},
};
use super::*;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Amenity {
    /// The existing map, ringed and dark posts and the bin have 0.30 m anchors.
    Map,
    BollardSteel,
    BollardRubber,
    Ringed,
    Dark,
    /// Two bins, as a pair. At Munsan #19021 the use of the cases is uncertain.
    Recycling,
    /// Round cover near the bike shelter at Dalmi (#34278), contents unknown.
    Lid,
    Fence,
    Deck,
    SandBox,
    StoneMap,
    Pergola,
    TwinLamp,
}

use self::Amenity::*;

/// Keep the head of each fitting level while its feet reach the low side
/// of a sloped verge. Existing street meshes retain their own foundations.
const TOE: f64 = 0.24;

/// Full width, height above ground and depth about the placement pivot.
/// The two levels share one reservation, including projecting trim.
pub(super) fn size(kind: Amenity) -> Vector3 {
    match kind {
        Map => v3(1.88, 2.72, 0.52),
        BollardSteel => v3(0.196, 0.90, 0.196),
        BollardRubber => v3(0.20, 0.80, 0.20),
        Ringed | Dark => v3(0.124, 0.90, 0.124),
        Recycling => v3(1., 1.05, 0.574),
        Lid => v3(0.76, 0.0092, 0.76),
        Fence => v3(3., 1., 0.10),
        Deck => v3(3.60, 0.24, 1.80),
        SandBox => v3(1.04, 0.65, 0.66),
        StoneMap => v3(2.20, 1.52, 0.32),
        Pergola => v3(4., 2.60, 3.),
        TwinLamp => v3(3.60, 4., 0.38),
    }
}

fn mesh(kind: Amenity, lod: Lod) -> Arc<Made> {
    match kind {
        Map => square_kr::mesh(Stand::Map, lod),
        BollardSteel => street_kr::mesh(Street::BollardSteel, lod),
        BollardRubber => street_kr::mesh(Street::BollardRubber, lod),
        Ringed => street_more_kr::mesh(More::Ringed, lod),
        Dark => street_more_kr::mesh(More::Dark, lod),
        Recycling => fittings_kr::mesh(Fitting::Case(2), lod),
        Lid => street_kr::mesh(Street::LidSewer, lod),
        Fence => mesh_of("forecourt kerb rail", lod, fence),
        Deck => mesh_of("forecourt boards", lod, deck),
        SandBox => mesh_of("forecourt grit box", lod, sand_box),
        StoneMap => mesh_of("forecourt stone map", lod, stone_map),
        Pergola => mesh_of("forecourt pergola", lod, pergola),
        TwinLamp => mesh_of("forecourt twin lamp", lod, twin_lamp),
    }
}

pub(super) fn model(b: &Batch, p: Vector3, yaw: f64, seed: u32, lod: Lod, kind: Amenity) -> Vector3 {
    let shape = mesh(kind, lod);
    match kind {
        TwinLamp => shape.lit(b, p, yaw, 0xe9ecdf),
        Deck => {
            let tint = [0xffffff, 0xf4ecdc, 0xeff1ed][seed as usize % 3];
            shape.scaled(b, p, yaw, v3(1., 1., 1.), tint);
        }
        _ => shape.put(b, p, yaw),
    }
    size(kind)
}

// Unit normal in the frame before yaw is proportional to (-dx, 1, -dz).
// Tilt the rigid casting with the pavement without stretching the rim.
fn lid_pose(p: Vector3, yaw: f64, [dx, dz]: [f64; 2]) -> Matrix4 {
    let tilt = Euler::ordered(-dz.atan(), yaw, dx.atan2(1_f64.hypot(dz)), Order::YXZ);
    let rot = *Quaternion::default().set_from_euler(tilt);
    *Matrix4::new().compose(p, rot, v3(1., 1., 1.))
}

pub(super) fn lid(b: &Batch, p: Vector3, yaw: f64, lod: Lod, rise: [f64; 2]) -> Vector3 {
    mesh(Lid, lod).set(b, &lid_pose(p, yaw, rise));
    size(Lid)
}

// Siheung Daeya lower entrances #3289 and #19340. Planks run towards
// the door. This is a step up from the surrounding paving. Paths, kerbs
// and tactile strips are placed by the owner of the entrance.
fn deck(f: &mut Form, near: bool) {
    f.block(MATTE, 0x503829, [0., (0.21 - TOE) / 2., 0.], [3.56, 0.21 + TOE, 1.76], 0.);
    if !near {
        f.block(MATTE, 0xa37958, [0., 0.225, 0.], [3.6, 0.03, 1.8], 0.);
        return;
    }
    for s in [-1., 1.] {
        for y in [0.054, 0.157] {
            f.block(MATTE, 0x966847, [0., y, s * 0.886], [3.588, 0.097, 0.016], 0.);
        }
    }
    let boards = [0xab805d, 0x9f7558, 0xae825d, 0xad7b53, 0x986b4e];
    for i in 0..28 {
        let pitch = (3.6 + 0.005) / 28.;
        let x = (i as f64 - 13.5) * pitch;
        f.block(MATTE, boards[i % boards.len()], [x, 0.225, 0.], [pitch - 0.005, 0.03, 1.8], 0.);
    }
}

// #3289, #19340, #44659. Compare the orange box with the step riser
// and the nearby banded post. The short end has a recess between feet.
fn sand_box(f: &mut Form, near: bool) {
    const AMBER: u32 = 0xe89518;
    let edge = if near { 0.012 } else { 0. };
    for s in [-1., 1.] {
        f.block(GLOSSY, 0xb66a11, [0., (0.064 - TOE) / 2., s * 0.18], [0.89, 0.064 + TOE, 0.108], edge);
    }
    f.tapered(GLOSSY, AMBER, [0., 0.281, 0.], [0.89, 0.44, 0.48], [1., 0.61], edge);
    f.block(GLOSSY, 0xf6a528, [0., 0.515, 0.], [1.04, 0.032, 0.66], edge);
    // Pressed lid, constant arched section along X.
    let arch = [[-0.313, 0.527], [0.313, 0.527], [0.219, 0.604], [0.095, 0.65], [-0.095, 0.65], [-0.219, 0.604]];
    f.at([0.; 3], js::PI / 2., |f| f.slab(GLOSSY, AMBER, &arch, 0.501, 1.002));
    if near {
        for s in [-1., 1.] {
            f.rod(METAL, 0x96785c, [s * 0.24, 0.519, -0.315], [s * 0.36, 0.519, -0.315], 0.014, 8);
            f.block(GLOSSY, 0xbf7114, [s * 0.498, 0.431, 0.], [0.036, 0.026, 0.27], 0.006);
        }
        f.block(GLOSSY, 0xaa651c, [0., 0.478, 0.304], [0.20, 0.024, 0.03], 0.004);
    }
}

// #18579 and #25457, Sinhyeon footbridge. Only the right end is
// unobstructed. Frame width and rear stonework are inferred. The broken
// lines stand for a diagram without tracing a map, seal or label.
fn stone_map(f: &mut Form, near: bool) {
    let edge = if near { 0.008 } else { 0. };
    f.block(MATTE, 0x626368, [0., (1.505 - TOE) / 2., -0.029], [1.80, 1.505 + TOE, 0.262], edge);
    for x in [-1., 1.] {
        f.block(MATTE, 0x888989, [x, (1.52 - TOE) / 2., -0.005], [0.20, 1.52 + TOE, 0.31], edge);
    }
    f.block(GLOSSY, 0x272629, [0., 0.76, 0.123], [1.78, 1.50, 0.046], edge);
    f.block(GLOSSY, 0x252426, [0.994, 0.876, 0.154], [0.186, 0.245, 0.012], 0.);
    if near {
        let lines = [
            [[-0.76, 0.89], [-0.33, 0.94], [0.16, 0.69], [0.76, 0.88]],
            [[-0.46, 1.34], [-0.39, 1.15], [-0.43, 0.87], [-0.34, 0.51]],
            [[0.47, 1.38], [0.33, 1.15], [0.46, 0.94], [0.34, 0.54]],
            [[-0.72, 0.49], [-0.43, 0.63], [0.03, 0.55], [0.66, 0.56]],
        ];
        for line in lines {
            f.tube(MATTE, 0xb1a994, &line.map(|[x, y]| [x, y, 0.146]), [0.008; 2], 5);
        }
        for x in [-0.51, 0., 0.51] {
            f.block(MATTE, 0x69696a, [x, 0.285, 0.146], [0.44, 0.17, 0.01], 0.);
        }
    } else {
        f.block(MATTE, 0x676568, [0., 0.285, 0.146], [1.43, 0.17, 0.01], 0.);
    }
}

// #36728 / #42737 Seonbu, #34284 Siheung Daeya. Flat timber canopy
// with a screened side and a bench inside. Aisle open at +Z. Unlike the
// hipped pavilion there is daylight between the roof slats.
fn pergola(f: &mut Form, near: bool) {
    let timber = 0x714836;
    let iron = 0x403c39;
    for x in [-1.78, 1.78] {
        for z in [-1.28, 1.28] {
            f.block(MATTE, timber, [x, (2.32 - TOE) / 2., z], [0.14, 2.32 + TOE, 0.14], 0.);
            if near {
                f.block(METAL, iron, [x, 0.069, z], [0.16, 0.138, 0.16], 0.);
            }
        }
    }
    for z in [-1.28, 1.28] {
        f.block(MATTE, 0x503728, [0., 2.40, z], [4., 0.16, 0.15], 0.);
    }
    // Keep the open pattern at distance with fewer and coarser shadows.
    let count = if near { 22 } else { 9 };
    for i in 0..count {
        let step = 3.92 / f64::from(count);
        let x = (f64::from(i) + 0.5) * step - 1.96;
        f.block(MATTE, if i % 3 == 0 { 0x78503b } else { timber }, [x, 2.54, 0.], [step * 0.67, 0.12, 3.], 0.);
    }
    for y in [0.21, 2.22] {
        f.block(MATTE, iron, [0., y, -1.28], [3.46, 0.07, 0.064], 0.);
    }
    let slats = if near { 18 } else { 8 };
    for i in 0..slats {
        let pitch = 3.4 / f64::from(slats);
        let x = (f64::from(i) + 0.5) * pitch - 1.7;
        f.block(MATTE, 0x946045, [x, 1.215, -1.22], [pitch * 0.48, 2.08, 0.066], 0.);
    }
    for x in [-1.12, 1.12] {
        f.block(METAL, iron, [x, (0.41 - TOE) / 2., -0.83], [0.066, 0.41 + TOE, 0.4], 0.);
    }
    if near {
        for z in [-1., -0.89, -0.78, -0.67] {
            f.block(MATTE, 0xa67247, [0., 0.434, z], [2.78, 0.048, 0.098], 0.);
        }
    } else {
        f.block(MATTE, 0xa67247, [0., 0.434, -0.835], [2.78, 0.048, 0.43], 0.);
    }
}

// Choji #18719. Two equal-height short arms above the brick planter.
// The glazing at the entrance provides the scale. Both lights point down.
fn twin_lamp(f: &mut Form, near: bool) {
    let sides = if near { 12 } else { 8 };
    let silver = 0xc1c7c5;
    let post = [(0.19, -TOE), (0.19, 0.043), (0.104, 0.081), (0.092, 0.38), (0.061, 3.61), (0.054, 3.68)];
    f.turned(METAL, silver, [0.; 3], &post, sides);
    for s in [-1., 1.] {
        let arm = [[0., 3.55, 0.], [s * 0.31, 3.705, 0.], [s * 0.72, 3.84, 0.], [s * 1.27, 3.928, 0.]];
        f.tube(METAL, silver, &arm, [0.044, 0.03], if near { 8 } else { 5 });
        let x = s * 1.51;
        f.block(GLOSSY, 0x9aa4a7, [x, 3.936, 0.], [0.58, 0.128, 0.284], if near { 0.047 } else { 0. });
        f.block(LENS, 0xe9ecdf, [x, 3.863, 0.], [0.408, 0.024, 0.243], 0.);
        if near {
            f.block(MATTE, 0x475259, [x, 3.88, 0.], [0.49, 0.02, 0.25], 0.);
        }
    }
    if near {
        f.turned(METAL, 0x737d80, [0.; 3], &[(0.093, 0.39), (0.093, 0.42), (0.09, 0.43)], 12);
        f.block(METAL, 0x9ca5a7, [0., 0.685, 0.088], [0.111, 0.295, 0.018], 0.006);
    }
}

// #44668, roadside at Choji 3. A single bay of bronze-coloured
// uprights and occasional wider timber-coloured strips, open at the foot.
fn fence(f: &mut Form, near: bool) {
    let iron = 0x393535;
    for x in [-1.45, 1.45] {
        f.block(METAL, iron, [x, 0.5, 0.], [0.076, 1., 0.074], 0.);
        f.block(METAL, 0x595452, [x, (0.028 - TOE) / 2., 0.], [0.10, 0.028 + TOE, 0.10], 0.);
    }
    for y in [0.106, 0.975] {
        f.block(METAL, iron, [0., y, 0.], [2.84, 0.04, 0.05], 0.);
    }
    let count = if near { 17 } else { 9 };
    for i in 0..count {
        let x = 2.8 * ((f64::from(i) + 0.5) / f64::from(count) - 0.5);
        let (tint, width) = if i == count / 2 { (0x6e4332, 0.115) } else { (iron, if near { 0.044 } else { 0.075 }) };
        f.block(MATTE, tint, [x, 0.54, 0.], [width, 0.86, 0.036], 0.);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PARTS: [Amenity; 13] =
        [Map, BollardSteel, BollardRubber, Ringed, Dark, Recycling, Lid, Deck, SandBox, StoneMap, Pergola, TwinLamp, Fence];

    #[test]
    fn cover_stays_round_and_flush_on_two_slopes_after_yaw() {
        for yaw in [0., -0.83, 1.42] {
            let (s, c) = js::sin_cos(yaw);
            for rise in [[0., 0.], [0.045, -0.013], [-0.023, 0.071]] {
                let m = lid_pose(v3(1., 2., 3.), yaw, rise).elements;
                assert_eq!(&m[12..15], &[1., 2., 3.]);
                for off in [0, 8] {
                    let x = m[off] * c - m[off + 2] * s;
                    let z = m[off] * s + m[off + 2] * c;
                    let y = m[off + 1];
                    assert!((x * rise[0] + z * rise[1] - y).abs() < 1e-7);
                    assert!((x * x + y * y + z * z - 1.).abs() < 1e-7);
                }
            }
        }
    }

    #[test]
    fn reserved_bounds_include_both_levels_and_projecting_feet() {
        for kind in PARTS {
            let s = size(kind);
            let mut envelope = [0_f64; 3];
            for lod in [Lod::Near, Lod::Mid] {
                let shape = mesh(kind, lod);
                let [lo, hi] = shape.bounds();
                let foot = match kind {
                    Map | Ringed | Dark | Recycling => -square_kr::FOOT,
                    BollardSteel | BollardRubber | Lid => 0.,
                    Deck | SandBox | StoneMap | Pergola | TwinLamp | Fence => -TOE,
                };
                assert!((lo[1] - foot).abs() < 0.0001, "{kind:?} {lod:?} {lo:?}");
                let bounds = [2. * hi[0].max(-lo[0]), hi[1], 2. * hi[2].max(-lo[2])];
                for (max, extent) in envelope.iter_mut().zip(bounds) {
                    assert!(extent.is_finite() && extent > 0.);
                    *max = (*max).max(extent);
                }
            }
            for (actual, reserved) in envelope.into_iter().zip([s.x, s.y, s.z]) {
                assert!((actual - reserved).abs() < 0.0001, "{kind:?}: {actual} vs {reserved}");
            }
        }
    }

    #[test]
    fn repeated_instances_share_shapes_and_coarsen_with_distance() {
        for kind in PARTS {
            let [near, mid] = [Lod::Near, Lod::Mid].map(|lod| {
                let m = mesh(kind, lod);
                assert!(Arc::ptr_eq(&m, &mesh(kind, lod)));
                assert!(crate::scene::props::form::volume(&m) > 0., "{kind:?} {lod:?}");
                m.triangles()
            });
            assert!(mid > 0 && mid < near, "{kind:?}: {near}/{mid}");
        }
    }
}
