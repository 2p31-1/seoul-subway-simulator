//! Things at the edge of the railway land: the open concrete drain at the foot
//! of a cutting and the service door in a noise barrier, drawn after cab views
//! of the Gyeonggang and Gyeongchun lines, and the posts on the viaducts of the
//! U Line and Incheon Line 2 and beside Yangchon. Metres. Every size is an estimate
//! by eye. X runs along the track.
use super::form::{Form, GLOSSY, MATTE, METAL, Made};
use super::*;
use std::collections::HashMap;
use std::sync::Mutex;

/// Length of one unit of the drain along X.
pub const UNIT: f64 = 3.;
/// Across the drain, and from its lips down to its bed and to its underside.
pub const WIDE: f64 = 0.56;
pub const BED: f64 = 0.16;
pub const DEEP: f64 = 0.62;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Verge {
    /// U-shaped drain, `UNIT` long. p is in the middle, level with the lips.
    Drain,
    /// Silt, leaves and the joint in one unit of it, for the nearest view.
    Silt,
    /// Steel door in a noise barrier. p is on the line of the wall at the foot
    /// of its sheets, +Z looks at the track.
    WallDoor,
    /// The step below a door on a bank, with the same p.
    DoorStep,
    /// Two posts under white caps between the roads of the U Line, in a row
    /// along X. p is in their middle on the deck. 1.37 m, est.
    CapPosts,
    /// Mast with a pair of aerials and a cabinet at its foot, on Incheon Line 2.
    /// p is on the axis of the mast on the deck, +Z looks at the track. The
    /// rails in the pictures gave 4.2 m, est.
    RadioMast,
    /// White mast between the roads at Yangchon, its aerials on an arm across the
    /// track and a white case at chest height. p is on the axis of the mast on
    /// the slab. 5.4 m, est. from 45544 and 46769.
    ArmMast,
}
use Verge::*;

impl Verge {
    pub const ALL: [Self; 7] = [Drain, Silt, WallDoor, DoorStep, CapPosts, RadioMast, ArmMast];
}

pub fn mesh(kind: Verge, lod: Lod) -> Arc<Made> {
    static CACHE: LazyLock<Mutex<HashMap<(Verge, bool), Arc<Made>>>> = LazyLock::new(Default::default);
    let near = lod == Lod::Near;
    let mut list = CACHE.lock().unwrap();
    list.entry((kind, near))
        .or_insert_with(|| {
            let mut f = Form::default();
            match kind {
                Drain => drain(&mut f),
                Silt => silt(&mut f),
                WallDoor => wall_door(&mut f, near),
                DoorStep => door_step(&mut f, near),
                CapPosts => cap_posts(&mut f, near),
                RadioMast => radio_mast(&mut f, near),
                ArmMast => arm_mast(&mut f, near),
            }
            Arc::new(f.done())
        })
        .clone()
}

const CONCRETE: u32 = 0xb9b6ab;
const DAMP: u32 = 0x5d5a50;
const ZINC: u32 = 0xa4a9aa;

/// Thickness of a lip.
const LIP: f64 = 0.08;

fn drain(f: &mut Form) {
    for s in [-1., 1.] {
        f.block(MATTE, CONCRETE, [0., -DEEP / 2., s * (WIDE - LIP) / 2.], [UNIT, DEEP, LIP], 0.);
    }
    f.block(MATTE, DAMP, [0., -(BED + DEEP) / 2., 0.], [UNIT, DEEP - BED, WIDE - 2. * LIP], 0.);
}
fn silt(f: &mut Form) {
    let half = WIDE / 2. - LIP;
    // The joint to the next unit, on both lips and across the bed.
    let x = UNIT / 2. - 0.01;
    for s in [-1., 1.] {
        f.block(MATTE, 0x6f6c63, [x, 0.001, s * (WIDE - LIP) / 2.], [0.014, 0.004, LIP], 0.);
        f.block(MATTE, 0x4b483f, [x, -BED / 2., s * (half - 0.001)], [0.014, BED, 0.004], 0.);
    }
    // Flat heaps of silt against the lips.
    for (x, z, long, wide) in [(-1.05, -0.07, 0.72, 0.22), (0.1, 0.08, 0.95, 0.20), (0.98, -0.06, 0.5, 0.24)] {
        f.tapered(MATTE, 0x7a6b50, [x, -BED + 0.012, z], [long, 0.024, wide], [long * 0.6, wide * 0.4], 0.);
    }
    // Fallen leaves.
    for i in 0..9 {
        let t = i as f64;
        let (x, z) = (-1.3 + 0.31 * t, (half - 0.05) * js::sin(t * 2.4));
        let tint = [0x8a5f2c, 0xa67b35, 0x6d5a34][i % 3];
        f.at([x, -BED + 0.03, z], t * 1.7, |f| f.block(MATTE, tint, [0., 0., 0.], [0.07, 0.005, 0.045], 0.));
    }
}

/// The opening.
pub const DOOR: [f64; 2] = [0.96, 2.];
const JAMB: f64 = 0.07;
/// Reach of the step towards the track, from the line of the wall.
pub const STEP: f64 = 0.42;
/// Lowest part of the step, below the foot of the sheets.
pub const RUNG: f64 = 0.36;

fn wall_door(f: &mut Form, near: bool) {
    let [w, h] = DOOR;
    let edge = if near { 0.006 } else { 0. };
    // Frame through the thickness of the wall.
    for s in [-1., 1.] {
        f.block(GLOSSY, 0x8b938f, [s * (w + JAMB) / 2., (h + JAMB) / 2., 0.], [JAMB, h + JAMB, 0.17], edge);
    }
    f.block(GLOSSY, 0x8b938f, [0., h + JAMB / 2., 0.], [w, JAMB, 0.17], edge);
    f.block(GLOSSY, 0x3f4742, [0., h / 2., 0.03], [w, h, 0.05], 0.);
    // A white plate without its letters.
    // From afar 5 mm before the leaf would flicker, so it is thicker there.
    let thick = if near { 0.006 } else { 0.046 };
    f.block(MATTE, 0xe4e5e0, [0., 1.62, 0.054 + thick / 2.], [0.34, 0.14, thick], 0.);
    if near {
        // Stiffeners pressed into the leaf, hinges, pull and bolt.
        for y in [0.35, 1.0, 1.65] {
            f.block(GLOSSY, 0x485149, [0., y, 0.058], [w - 0.16, 0.05, 0.010], 0.003);
        }
        for y in [0.25, 1.75] {
            f.rod(METAL, 0x787d7e, [-w / 2., y - 0.06, 0.07], [-w / 2., y + 0.06, 0.07], 0.012, 8);
        }
        f.tube(METAL, ZINC, &[[0.38, 0.92, 0.055], [0.38, 0.92, 0.095], [0.38, 1.12, 0.095], [0.38, 1.12, 0.055]], [0.009; 2], 6);
        f.block(MATTE, 0x787d7e, [0.40, 1.24, 0.065], [0.14, 0.05, 0.02], 0.004);
    }
}

/// A tread on two brackets and a rung below it, on the face of the plinth.
fn door_step(f: &mut Form, near: bool) {
    let (w, edge) = (DOOR[0], if near { 0.006 } else { 0. });
    for (y, reach) in [(-0.03, STEP), (0.02 - RUNG, STEP - 0.06)] {
        f.block(MATTE, ZINC, [0., y, (reach + 0.17) / 2.], [w, 0.04, reach - 0.17], edge);
    }
    for s in [-1., 1.] {
        f.block(MATTE, ZINC, [s * (w / 2. - 0.03), -0.19, 0.20], [0.04, 0.29, 0.06], 0.);
    }
}

fn cap_posts(f: &mut Form, near: bool) {
    let n = if near { 12 } else { 6 };
    for x in [-0.28, 0.28] {
        f.rod(METAL, 0x74787a, [x, 0., 0.], [x, 1.06, 0.], 0.022, n);
        f.turned(GLOSSY, 0xe6e7e3, [x, 1.04, 0.], &[(0.084, 0.), (0.095, 0.02), (0.095, 0.22), (0.066, 0.30), (0., 0.33)], n);
        if near {
            f.block(METAL, ZINC, [x, 0.01, 0.], [0.16, 0.02, 0.16], 0.);
        }
    }
}

fn radio_mast(f: &mut Form, near: bool) {
    let (n, edge) = if near { (12, 0.012) } else { (8, 0.) };
    let grey = 0xc3c7c8;
    f.rod(METAL, 0xb4b9ba, [0., 0., 0.], [0., 4.12, 0.], 0.05, n);
    // One aerial looks each way along the line, a little apart in height.
    for (x, y) in [(0.13, 3.98), (-0.13, 3.76)] {
        f.block(GLOSSY, grey, [x, y, 0.], [0.10, 0.28, 0.26], edge);
    }
    // The cabinet hangs beside the mast.
    f.block(GLOSSY, 0xd9dbd7, [-0.27, 1.02, 0.02], [0.38, 1.16, 0.24], edge);
    if near {
        f.rod(METAL, 0x74787a, [0., 4.12, 0.], [0., 4.62, 0.], 0.008, 6);
        f.block(METAL, ZINC, [0., 0.01, 0.], [0.24, 0.02, 0.24], 0.);
        f.block(GLOSSY, 0xcfd2ce, [-0.27, 1.02, 0.144], [0.32, 1.08, 0.008], 0.);
        for x in [-0.34, -0.27, -0.20] {
            f.rod(MATTE, 0x2b2c2d, [x, 0., 0.02], [x, 0.44, 0.02], 0.014, 6);
        }
        for y in [0.62, 1.42] {
            f.block(MATTE, ZINC, [-0.05, y, 0.], [0.14, 0.04, 0.10], 0.);
        }
    }
}

fn arm_mast(f: &mut Form, near: bool) {
    let (n, thin, edge) = if near { (12, 8, 0.012) } else { (8, 6, 0.) };
    let white = 0xdfe1dd;
    f.block(MATTE, CONCRETE, [0., 0.14, 0.], [0.45, 0.28, 0.45], edge);
    f.rod(METAL, white, [0., 0.28, 0.], [0., 5.40, 0.], 0.055, n);
    // The case stands against the mast, its wide face along the line.
    f.block(GLOSSY, white, [-0.18, 1.16, 0.], [0.25, 0.82, 0.42], edge);
    f.rod(METAL, white, [0., 5.12, -0.48], [0., 5.12, 0.48], 0.025, thin);
    for z in [-0.46, 0.46] {
        f.block(METAL, 0x8d9293, [0., 5.17, z], [0.56, 0.03, 0.03], 0.);
    }
    if near {
        f.block(METAL, ZINC, [0., 0.29, 0.], [0.26, 0.02, 0.26], 0.);
        f.block(GLOSSY, 0xd3d6d2, [-0.309, 1.16, 0.], [0.008, 0.74, 0.36], 0.);
        for z in [-0.08, 0.08] {
            f.rod(MATTE, 0x6b6f70, [-0.18, 0.28, z], [-0.18, 0.76, z], 0.018, 6);
        }
        for z in [-0.46, 0.46] {
            for x in [-0.24, 0., 0.24] {
                f.rod(METAL, 0x8d9293, [x, 5.05, z], [x, 5.29, z], 0.006, 6);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Most triangles near and far.
    const COSTS: [(Verge, usize, usize); 7] =
        [(Drain, 36, 36), (Silt, 230, 230), (WallDoor, 700, 60), (DoorStep, 150, 48), (CapPosts, 420, 160), (RadioMast, 600, 80), (ArmMast, 500, 100)];

    #[test]
    fn costs_and_volumes() {
        for (kind, near, far) in COSTS {
            for (lod, most) in [(Lod::Near, near), (Lod::Mid, far)] {
                let made = mesh(kind, lod);
                assert!(made.triangles() <= most, "{kind:?} {lod:?} {}", made.triangles());
                assert!(form::volume(&made) > 0., "{kind:?}");
            }
        }
        assert_eq!(COSTS.map(|c| c.0), Verge::ALL);
    }
    #[test]
    fn units_of_the_drain_meet() {
        let [low, high] = mesh(Drain, Lod::Mid).bounds();
        assert!((high[0] - UNIT / 2.).abs() < 1e-6 && (low[0] + UNIT / 2.).abs() < 1e-6);
        assert!((high[2] - low[2] - WIDE).abs() < 1e-6 && high[1].abs() < 1e-6 && (low[1] + DEEP).abs() < 1e-6);
        // What lies in it stays in it.
        let [low, high] = mesh(Silt, Lod::Near).bounds();
        assert!(high[0] <= UNIT / 2. && low[0] >= -UNIT / 2. && high[2] <= WIDE / 2. + 1e-6 && high[1] < 0.005);
    }
    #[test]
    fn the_door_keeps_to_its_step() {
        for lod in [Lod::Near, Lod::Mid] {
            let [low, high] = mesh(DoorStep, lod).bounds();
            assert!(high[2] <= STEP + 1e-6 && low[1] >= -RUNG - 1e-6, "{low:?} {high:?}");
            // The leaf stays within the 0.12 m that `nearest_face` allows.
            let [low, high] = mesh(WallDoor, lod).bounds();
            assert!(high[2] < 0.12 && low[1] > -0.01 && high[0] < 0.6 && low[0] > -0.6, "{low:?} {high:?}");
        }
    }
}
