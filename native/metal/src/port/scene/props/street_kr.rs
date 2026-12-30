//! Furniture of Korean pavements and alleys. p is the ground centre, +Z the
//! side people read or use. Sizes are metres. "Est." marks a visual estimate,
//! made against the doors, people and cars beside the object.
//! Scenes: Gayang 06D00206Dc80000 (pole sleeve, coils of cable, waste cage,
//! banded posts), Gangnam 06A08707Dc80030 (tall lamps, banded posts).
//! Bollards: 0.8–1.0 m high, 0.10–0.20 m across, about 1.5 m apart, from the
//! enforcement rule on pedestrian safety facilities, table 1.
//! No operator emblem, brand or telephone number is printed.
use super::form::{Form, GLOSSY, LENS, MATTE, METAL, Made, P};
use super::platform::matte;
use super::*;
use crate::canvas::{Align, Baseline, Font, Pen, hex};
use crate::scene::street_finish::{LED, lamp_pool};
use std::collections::HashMap;
use std::sync::Mutex;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Street {
    /// Tapered steel column with one LED arm over the road at +Z. 9.0 m est.
    Lamp,
    /// The same with a second, lower arm over the pavement at -Z.
    LampTwin,
    /// Telecom clutter of a concrete pole, 0.34 m across at the ground:
    /// splice boxes, coils of spare cable, a riser. Drawn around an existing
    /// pole whose foot is at p. The shaft itself is not drawn.
    PoleGear,
    /// Standard waste bags left for collection, 1.7 × 0.9 m est.
    Bags,
    /// Three 120 L food waste bins, 482 × 571 × 958 mm each, on a tray.
    FoodBins,
    /// Steel bank for used clothes. 0.95 × 0.75 × 1.55 m est.
    ClothesBin,
    /// Stainless post with reflecting bands, 0.90 × 0.114 m.
    BollardSteel,
    /// Black rubber post with yellow bands, 0.80 × 0.10 m (Gayang, Gangnam).
    BollardRubber,
    /// Turned granite post, 0.80 × 0.20 m. Older pavements only.
    BollardStone,
    /// Round cast lid, 648 mm clear opening, 0.76 m across the frame.
    LidSewer,
    /// Pair of rectangular telecom lids, 1.30 × 0.72 m est.
    LidTelecom,
    /// Valve box, 0.24 m across est.
    LidValve,
    /// Folding plastic board, 0.45 × 0.92 m est.
    NoParking,
    /// A tyre filled with concrete and a pole, as shopkeepers make them.
    TyrePost,
    /// Rail for five shared cycles 0.75 m apart, 3.6 m est. No cycles.
    CycleRack,
    /// One white and green shared cycle, 1.72 m long est. Front at +Z.
    Cycle,
    /// Red pillar box, 0.46 × 0.42 × 1.28 m est.
    PostBox,
    /// Yellow pipe barrier with a board and striped feet, 1.20 × 0.90 m est.
    /// Beside exit 6 of Sangok station (photo 44414).
    Barrier,
    /// Low lamp of plazas and old shopping streets: a glass bowl under a wide
    /// hood, hung from a hook at +Z. 4.6 m, hood 0.70 m across est.
    /// Bupyeong station by the market (photo 26226), Dasan linear park.
    LampHood,
}
use Street::*;

impl Street {
    pub const ALL: [Self; 19] = [
        Lamp, LampTwin, PoleGear, Bags, FoodBins, ClothesBin, BollardSteel, BollardRubber, BollardStone, LidSewer, LidTelecom,
        LidValve, NoParking, TyrePost, CycleRack, Cycle, PostBox, Barrier, LampHood,
    ];
}

/// Draw one object. Returns the size of its box, ground included.
pub fn model(b: &Batch, p: Vector3, yaw: f64, seed: u32, lod: Lod, kind: Street) -> Vector3 {
    // Every other heap has its bags the other way round.
    let other = kind == Bags && seed & 64 != 0;
    let made = if other { other_bags(lod) } else { mesh(kind, lod) };
    if kind == LampHood {
        made.lit(b, p, yaw, HOOD_GLASS);
        if b.kit.has(LED) {
            // Its light on the ground, 5 m across, est.
            let (s, c) = js::sin_cos(yaw);
            let turn = *Quaternion::default().set_from_axis_angle(v3(0., 1., 0.), yaw);
            lamp_pool(b, v3(p.x + 0.42 * s, p.y + 0.08, p.z + 0.42 * c), turn, 5., 5.);
        }
    } else {
        made.put(b, p, yaw);
    }
    let f = Frame::new(b, p, yaw);
    if lod == Lod::Near {
        lettering(&f, kind);
    }
    if kind == Bags && seed & 1 == 1 {
        // A late bag on the other end, so that two heaps differ.
        mesh_of("late bag", lod, late_bag).put(b, f.at(if other { -LATE[0] } else { LATE[0] }, 0., LATE[1]), yaw + seed as f64);
    }
    let [low, high] = made.bounds();
    v3(2. * js::max(-low[0], high[0]), high[1], 2. * js::max(-low[2], high[2]))
}

type Cache = LazyLock<Mutex<HashMap<(String, bool), Arc<Made>>>>;
/// Meshes are shared by every batch, which joins their instances.
pub(super) fn mesh_of(name: &str, lod: Lod, draw: impl FnOnce(&mut Form, bool)) -> Arc<Made> {
    static CACHE: Cache = LazyLock::new(Default::default);
    let near = lod == Lod::Near;
    let mut list = CACHE.lock().unwrap();
    list.entry((name.into(), near))
        .or_insert_with(|| {
            let mut f = Form::default();
            draw(&mut f, near);
            Arc::new(f.done())
        })
        .clone()
}
/// `Bags` with left and right exchanged. A heap is a batch of its own, so this
/// costs no further draw.
pub fn other_bags(lod: Lod) -> Arc<Made> {
    mesh_of("other bags", lod, |f, near| bags(f, near, -1.))
}
/// How much of a cycle and of its rack is drawn.
#[derive(Clone, Copy, PartialEq)]
enum Tier {
    Full,
    /// For the many of a long row, which people come close to as well.
    Row,
    /// From 25 m on, where 5 mm are less than half a pixel.
    Far,
}
/// The cycle, or its rack, for the back of a row that is close by.
pub fn in_a_row(kind: Street) -> Arc<Made> {
    mesh_of(&format!("{kind:?} in a row"), Lod::Mid, |f, _| match kind {
        CycleRack => cycle_rack(f, Tier::Row),
        _ => cycle(f, Tier::Row),
    })
}
pub fn mesh(kind: Street, lod: Lod) -> Arc<Made> {
    mesh_of(&format!("{kind:?}"), lod, |f, near| match kind {
        Lamp => lamp(f, near, false),
        LampTwin => lamp(f, near, true),
        PoleGear => pole_gear(f, near),
        Bags => bags(f, near, 1.),
        FoodBins => food_bins(f, near),
        ClothesBin => clothes_bin(f, near),
        BollardSteel => bollard(f, near, false),
        BollardRubber => bollard(f, near, true),
        BollardStone => stone(f, near),
        LidSewer => lid_sewer(f, near),
        LidTelecom => lid_telecom(f, near),
        LidValve => lid_valve(f, near),
        NoParking => no_parking(f, near),
        TyrePost => tyre_post(f, near),
        CycleRack => cycle_rack(f, if near { Tier::Full } else { Tier::Far }),
        Cycle => cycle(f, if near { Tier::Full } else { Tier::Far }),
        PostBox => post_box(f, near),
        Barrier => barrier(f, near),
        LampHood => lamp_hood(f, near),
    })
}

const GALVANISED: u32 = 0xa9aeb0;
const DARK: u32 = 0x3a3f42;
const CABLE: u32 = 0x202224;
const CAST: u32 = 0x4b4a47;
const HOOD_GLASS: u32 = 0xeae3c8;

fn bolts(f: &mut Form, tint: u32, at: impl Iterator<Item = P>) {
    for [x, y, z] in at {
        f.turned(METAL, tint, [x, y, z], &[(0.017, 0.), (0.017, 0.016), (0.008, 0.024)], 6);
    }
}
fn ring(n: usize, r: f64) -> impl Iterator<Item = (f64, f64)> {
    (0..n).map(move |i| {
        let (s, c) = js::sin_cos((i as f64 + 0.5) / n as f64 * 2. * js::PI);
        (s * r, c * r)
    })
}

/// Bracket and flat LED head, its foot at the column. `out` reaches along +Z.
fn lamp_arm(f: &mut Form, near: bool, y: f64, out: f64) {
    let n = if near { 9 } else { 3 };
    // The arm leaves the shaft upwards and levels out at the head.
    let path: Vec<P> = (0..=n)
        .map(|i| {
            let t = i as f64 / n as f64;
            [0., y + 0.62 * js::sin(t * js::PI / 2.), 0.05 + out * t]
        })
        .collect();
    f.tube(METAL, GALVANISED, &path, [0.040, 0.030], if near { 10 } else { 5 });
    let (h, z) = (y + 0.62, out + 0.28);
    f.block(GLOSSY, 0x8c9296, [0., h + 0.018, z], [0.27, 0.075, 0.66], 0.024);
    f.block(LENS, 0xe9ecdf, [0., h - 0.024, z + 0.07], [0.20, 0.014, 0.42], 0.);
    if near {
        for i in 0..7 {
            f.block(GLOSSY, 0x7a8084, [0., h + 0.062, z - 0.20 + i as f64 * 0.05], [0.20, 0.024, 0.012], 0.);
        }
        f.tube(METAL, GALVANISED, &[[0., h, out - 0.02], [0., h, out + 0.02]], [0.042, 0.042], 10);
    }
}
fn lamp(f: &mut Form, near: bool, twin: bool) {
    let sides = if near { 16 } else { 6 };
    f.turned(METAL, GALVANISED, [0., 0.03, 0.], &[(0.095, 0.), (0.095, 0.02), (0.082, 2.6), (0.052, 8.4), (0.050, 8.45)], sides);
    f.block(METAL, 0x8f9597, [0., 0.015, 0.], [0.40, 0.03, 0.40], 0.004);
    lamp_arm(f, near, 8.38, 1.9);
    if twin {
        f.moved(|[x, y, z]| [-x, y, -z], |f| lamp_arm(f, near, 4.9, 0.85));
    }
    // Studded sheet against bills, and the door of the fuse compartment.
    f.turned(MATTE, 0x676d6c, [0., 0.46, 0.], &[(0.097, 0.), (0.097, 1.45)], sides);
    if near {
        bolts(f, 0xb5babb, [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)].map(|(x, z)| [x * 0.155, 0.03, z * 0.155]).into_iter());
        for i in 0..4 {
            f.at([0., 0., 0.], i as f64 * js::PI / 2. + js::PI / 4., |f| {
                f.slab(METAL, 0x9aa0a2, &[[-0.005, 0.03], [0.005, 0.03], [0.005, 0.19], [-0.005, 0.19]], 0.135, 0.05);
            });
        }
        for row in 0..14 {
            for i in 0..10 {
                let a = (i as f64 + (row % 2) as f64 * 0.5) * js::PI / 5.;
                f.at([0., 0.52 + row as f64 * 0.10, 0.], a, |f| {
                    f.slab(MATTE, 0x737a78, &[[-0.014, -0.014], [0.014, -0.014], [0., 0.016]], 0.102, 0.010);
                });
            }
        }
        f.block(METAL, 0x9da3a5, [0., 0.29, 0.088], [0.105, 0.26, 0.018], 0.006);
        f.turned(METAL, 0x5a5f61, [0., 0.27, 0.098], &[(0.008, 0.), (0.008, 0.012)], 6);
        f.turned(METAL, 0x8f9597, [0., 8.45, 0.], &[(0.052, 0.), (0.040, 0.03), (0., 0.045)], 12);
    }
}

/// A coil of cable lashed to the pole, hanging in the plane facing +Z.
fn coil(f: &mut Form, near: bool, at: P, r: f64, turns: usize) {
    let n = if near { 14 } else { 6 };
    for t in 0..turns {
        let k = t as f64;
        // Hand-wound loops never lie on one another.
        let (rx, ry) = (r * (0.86 + 0.05 * js::sin(k * 2.3)), r * (1.0 + 0.09 * js::cos(k * 1.7)));
        let c: Vec<P> = (0..=n)
            .map(|i| {
                let (s, c) = js::sin_cos(i as f64 / n as f64 * 2. * js::PI + k);
                [at[0] + s * rx + 0.012 * js::sin(k * 3.1), at[1] + c * ry - 0.02 * k % 0.05, at[2] + 0.013 * (k - turns as f64 / 2.) + 0.012 * s]
            })
            .collect();
        f.tube(MATTE, CABLE + (t as u32 % 3) * 0x060606, &c, [0.0075; 2], if near { 5 } else { 3 });
    }
}
fn pole_gear(f: &mut Form, near: bool) {
    let round = if near { 18 } else { 8 };
    // Radius of a standard 1/75 taper from 0.17 m at the ground.
    let r = |y: f64| 0.17 - y / 150.;
    let band = |f: &mut Form, y: f64, h: f64, tint: u32| f.turned(METAL, tint, [0., y, 0.], &[(r(y) + 0.006, 0.), (r(y) + 0.006, h)], round);
    // Clamps of five telecom lines and their eyes.
    for (i, y) in [4.72, 4.98, 5.22, 5.47, 5.71].into_iter().enumerate() {
        band(f, y, 0.045, 0x8d9294);
        let side = if i % 2 == 0 { 1. } else { -1. };
        f.block(METAL, 0x83898b, [side * (r(y) + 0.04), y + 0.022, 0.], [0.08, 0.05, 0.05], 0.008);
        if near {
            f.rod(MATTE, CABLE, [side * (r(y) + 0.07), y + 0.02, -0.28], [side * (r(y) + 0.07), y + 0.02, 0.28], 0.011, 6);
            // Black splice sleeve on the line.
            f.rod(MATTE, 0x26282a, [side * (r(y) + 0.09), y - 0.02, 0.10], [side * (r(y) + 0.09), y - 0.05, 0.42], 0.035, 8);
        }
    }
    // Splice boxes: two pale plastic ones and an old steel one.
    for (x, y, w, h, d, tint) in [(0.03, 3.55, 0.30, 0.42, 0.14, 0xc9cbc4), (-0.06, 4.17, 0.24, 0.30, 0.12, 0xb7bab5)] {
        let z = r(y) + d / 2. + 0.01;
        f.block(GLOSSY, tint, [x, y, z], [w, h, d], 0.014);
        band(f, y - h * 0.3, 0.02, 0x8d9294);
        band(f, y + h * 0.3, 0.02, 0x8d9294);
        if near {
            f.block(GLOSSY, tint - 0x0c0c0c, [x, y, z + d / 2.], [w - 0.03, h - 0.03, 0.012], 0.005);
            f.block(METAL, 0x6b7072, [x + w * 0.38, y, z + d / 2. + 0.008], [0.018, 0.05, 0.014], 0.003);
            f.block(MATTE, 0xe6e4d8, [x - w * 0.12, y + h * 0.25, z + d / 2. + 0.007], [w * 0.4, 0.05, 0.002], 0.);
            for i in 0..5 {
                let x0 = x - w * 0.35 + i as f64 * w * 0.17;
                let to = 4.75 + i as f64 * 0.24;
                let side = if i % 2 == 0 { 1. } else { -1. };
                f.tube(
                    MATTE,
                    CABLE,
                    &[
                        [x0, y - h / 2. + 0.01, z],
                        [x0 + 0.01, y - h / 2. - 0.12, z + 0.02],
                        [x0 + side * 0.09, y - h / 2. - 0.17, z],
                        [side * (r(y) + 0.045), y - h / 2., 0.10],
                        [side * (r(y) + 0.040), y + h * 0.8, 0.05],
                        [side * (r(to) + 0.030), to, 0.02],
                    ],
                    [0.0065; 2],
                    5,
                );
            }
        }
    }
    coil(f, near, [0.10, 4.86, r(4.8) + 0.06], 0.21, if near { 7 } else { 2 });
    coil(f, near, [-0.13, 5.32, r(5.3) + 0.05], 0.17, if near { 6 } else { 2 });
    f.moved(|[x, y, z]| [z, y, -x], |f| coil(f, near, [0.04, 5.02, r(5.) + 0.06], 0.19, if near { 6 } else { 2 }));
    // The riser from the ground, a dark pipe with straps.
    let x = -r(1.) - 0.032;
    f.rod(MATTE, 0x53585a, [x, 0., 0.02], [x + 0.015, 2.7, 0.02], 0.030, if near { 10 } else { 5 });
    if near {
        for y in [0.35, 1.3, 2.3] {
            band(f, y, 0.02, 0x8d9294);
        }
        for i in 0..3 {
            let dx = i as f64 * 0.014 - 0.014;
            f.tube(MATTE, CABLE, &[[x + 0.015 + dx, 2.68, 0.02], [x + 0.03 + dx, 3.4, 0.03], [x + 0.03 + dx, 4.7, 0.05]], [0.007; 2], 5);
        }
    }
}

/// A tied plastic bag. `lean` pushes the top sideways, `seed` shapes the folds.
fn sack(f: &mut Form, near: bool, at: P, [r, h]: [f64; 2], lean: [f64; 2], seed: f64, tint: u32) {
    let n = if near { 22 } else { 8 };
    let profile: &[(f64, f64)] = if near {
        &[(0.70, 0.), (0.93, 0.05), (1.03, 0.19), (1.02, 0.36), (0.93, 0.53), (0.74, 0.68), (0.46, 0.79), (0.20, 0.855), (0.10, 0.88), (0.17, 0.93), (0.25, 1.0)]
    } else {
        &[(0.75, 0.), (1.02, 0.25), (0.80, 0.65), (0.10, 0.88), (0.22, 1.0)]
    };
    let rings: Vec<Vec<P>> = profile
        .iter()
        .map(|&(s, y)| {
            (0..n)
                .map(|i| {
                    let a = i as f64 / n as f64 * 2. * js::PI;
                    // Lumps of the contents below, gathered pleats above.
                    let lump = 0.075 * js::sin(2. * a + seed) + 0.055 * js::sin(3. * a + seed * 2.7 + y * 5.) + 0.04 * js::cos(5. * a - seed + y * 9.);
                    let pleat = if i % 2 == 0 { -0.20 } else { 0.06 } * (y - 0.42).max(0.) * if near { 1. } else { 0. };
                    let k = r * s * (1. + lump * (1. - y * 0.5) + pleat);
                    let (sn, c) = js::sin_cos(a);
                    [at[0] + sn * k + lean[0] * y * y, at[1] + y * h, at[2] + c * k * 0.92 + lean[1] * y * y]
                })
                .collect()
        })
        .collect();
    f.loft(GLOSSY, tint, &rings, [true, true]);
}
/// `side` is -1 for the heap seen in a mirror.
fn bags(f: &mut Form, near: bool, side: f64) {
    // General waste is white or pale, food waste yellow, recycling clear.
    for (at, size, lean, seed, tint) in [
        ([-0.46, 0., -0.05], [0.29, 0.70], [0.06, 0.02], 0.4, 0xdfe2dd),
        ([0.10, 0., -0.12], [0.31, 0.76], [-0.08, -0.03], 2.1, 0xd3dad8),
        ([-0.20, 0., 0.33], [0.19, 0.45], [0.02, 0.05], 3.3, 0xe7e6dc),
        ([0.58, 0., -0.04], [0.24, 0.55], [0.08, 0.04], 5.2, 0xc4cdd0),
        ([0.26, 0., 0.30], [0.13, 0.30], [-0.03, 0.03], 1.2, 0xe3c33f),
        ([-0.15, 0.50, -0.02], [0.17, 0.38], [-0.06, 0.04], 4.4, 0xe1e4e0),
    ] {
        sack(f, near, [at[0] * side, at[1], at[2]], size, [lean[0] * side, lean[1]], seed, tint);
    }
    // Flattened cartons behind, tied with tape.
    for (i, tint) in [0xa9855a, 0xb79468, 0x9f7a50, 0xb08d60].into_iter().enumerate() {
        let k = i as f64;
        f.moved(
            |[x, y, z]| [x, y, z - 0.10 * y],
            |f| f.block(MATTE, tint, [(-0.62 + k * 0.05) * side, 0.31 - 0.02 * k, -0.36 - 0.022 * k], [0.62 - 0.04 * k, 0.62 - 0.04 * k, 0.017], 0.),
        );
    }
}
/// 늦게 내놓은 봉투의 가운데: 더미의 가운데에서 옆으로, 앞으로. 봉투까지 더해도 `placing/foot.rs`의 `HALF` 안에
/// 든다. 자리는 어림이다.
const LATE: [f64; 2] = [0.77, 0.32];
fn late_bag(f: &mut Form, near: bool) {
    sack(f, near, [0., 0., 0.], [0.16, 0.37], [0.03, 0.02], 0.9, 0x34373a);
}

fn food_bins(f: &mut Form, near: bool) {
    f.block(METAL, 0x7f8688, [0., 0.012, 0.], [1.66, 0.024, 0.66], 0.004);
    for (i, lid) in [0xc96428, 0xc96428, 0xb75a26].into_iter().enumerate() {
        let x = (i as f64 - 1.) * 0.535;
        f.at([x, 0.024, 0.], [0.02, -0.05, 0.03][i], |f| {
            let grey = 0x5b6163;
            f.tapered(GLOSSY, grey, [0., 0.47, 0.02], [0.36, 0.80, 0.38], [0.452, 0.49], 0.03);
            f.block(GLOSSY, 0x50565a, [0., 0.865, 0.02], [0.482, 0.035, 0.53], 0.012);
            // The lid slopes towards the front, with a grip there.
            f.moved(
                |[x, y, z]| [x, y - 0.05 * (z + 0.24).max(0.), z],
                |f| {
                    f.block(GLOSSY, lid, [0., 0.912, 0.015], [0.478, 0.055, 0.54], 0.018);
                    f.block(GLOSSY, lid, [0., 0.905, 0.292], [0.17, 0.022, 0.04], 0.008);
                },
            );
            for s in [-1., 1.] {
                let wheel = |f: &mut Form, r, w, tint, d: f64| {
                    f.rod(MATTE, tint, [s * 0.215 - w / 2. + s * d, 0.10, -0.20], [s * 0.215 + w / 2. + s * d, 0.10, -0.20], r, if near { 16 } else { 8 })
                };
                wheel(f, 0.10, 0.045, 0x2a2c2e, 0.);
                if near {
                    wheel(f, 0.045, 0.05, 0x8f9391, 0.002);
                    f.block(GLOSSY, 0x4c5254, [s * 0.18, 0.90, -0.272], [0.06, 0.07, 0.05], 0.012);
                }
            }
            if near {
                f.rod(GLOSSY, 0x4c5254, [-0.18, 0.925, -0.292], [0.18, 0.925, -0.292], 0.014, 8);
                for i in [-1., 1.] {
                    f.block(GLOSSY, grey - 0x070707, [i * 0.10, 0.50, 0.236], [0.016, 0.62, 0.014], 0.004);
                }
                f.block(MATTE, 0xe8e6da, [0., 0.62, 0.256], [0.20, 0.13, 0.003], 0.);
                f.block(GLOSSY, 0xc96428, [0., 0.655, 0.2585], [0.18, 0.04, 0.002], 0.);
                // Splashes dried on the front.
                for (x, y, h) in [(-0.13, 0.42, 0.21), (0.06, 0.34, 0.13), (0.15, 0.47, 0.16)] {
                    f.block(MATTE, 0x47453d, [x, y, 0.2235 + y * 0.045], [0.018, h, 0.002], 0.);
                }
            }
        });
    }
}

fn clothes_bin(f: &mut Form, near: bool) {
    let green = 0x2f6b4c;
    f.block(METAL, 0x5d6264, [0., 0.03, 0.], [0.90, 0.06, 0.70], 0.);
    f.block(GLOSSY, green, [0., 0.71, 0.], [0.95, 1.30, 0.75], 0.018);
    // The roof falls to the rear.
    let side = [[0.375, 1.34], [0.375, 1.53], [0.30, 1.56], [-0.375, 1.46], [-0.375, 1.34]];
    let ring = |x: f64| side.iter().map(|&[z, y]| [x, y, z]).collect::<Vec<P>>();
    f.loft(GLOSSY, 0x2b6246, &[ring(-0.485), ring(0.485)], [true; 2]);
    // Chute flap with its hood.
    f.block(GLOSSY, 0x1c3d2d, [0., 1.13, 0.376], [0.56, 0.25, 0.012], 0.);
    f.moved(|[x, y, z]| [x, y, z + 0.22 * (y - 1.02)], |f| f.block(GLOSSY, 0x39795a, [0., 1.12, 0.385], [0.52, 0.20, 0.018], 0.006));
    f.block(GLOSSY, green, [0., 1.268, 0.42], [0.60, 0.018, 0.10], 0.004);
    if near {
        f.rod(METAL, 0xa9adae, [-0.13, 1.07, 0.435], [0.13, 1.07, 0.435], 0.009, 8);
        for s in [-1., 1.] {
            f.block(METAL, 0xa9adae, [s * 0.13, 1.07, 0.418], [0.016, 0.02, 0.04], 0.);
            f.block(GLOSSY, green, [s * 0.29, 1.15, 0.41], [0.016, 0.25, 0.08], 0.004);
            f.block(GLOSSY, 0x28593f, [s * 0.35, 0.50, 0.381], [0.012, 0.74, 0.01], 0.);
            f.rod(METAL, 0x7c8280, [s * 0.36, 0.30, 0.388], [s * 0.36, 0.42, 0.388], 0.011, 8);
        }
        // Door below the chute, padlock, rust along the foot.
        f.block(GLOSSY, 0x28593f, [0., 0.87, 0.381], [0.712, 0.012, 0.01], 0.);
        f.block(METAL, 0xb08d3e, [0.30, 0.60, 0.40], [0.045, 0.05, 0.022], 0.006);
        for (x, w, h) in [(-0.40, 0.09, 0.07), (-0.12, 0.17, 0.035), (0.33, 0.13, 0.055)] {
            f.block(MATTE, 0x6f4a30, [x, 0.06 + h / 2., 0.3755], [w, h, 0.002], 0.);
        }
    }
}

fn bollard(f: &mut Form, near: bool, rubber: bool) {
    let n = if near { 24 } else { 8 };
    if rubber {
        let (r, black) = (0.046, 0x292a2c);
        f.turned(MATTE, black, [0., 0., 0.], &[(0.10, 0.), (0.10, 0.02), (0.066, 0.045), (r, 0.075), (r, 0.765), (0.040, 0.79), (0.022, 0.80)], n);
        for y in [0.36, 0.52, 0.68] {
            f.turned(GLOSSY, 0xf0b324, [0., y, 0.], &[(r, 0.), (r + 0.002, 0.002), (r + 0.002, 0.063), (r, 0.065)], n);
        }
        if near {
            bolts(f, 0x9a9fa0, ring(4, 0.082).map(|(x, z)| [x, 0.026, z]));
        }
    } else {
        let r = 0.057;
        f.turned(METAL, 0xc3c7c8, [0., 0., 0.], &[(r, 0.), (r, 0.872), (r * 0.94, 0.888), (r * 0.6, 0.898), (0., 0.90)], n);
        f.turned(METAL, 0xa6abac, [0., 0., 0.], &[(0.098, 0.), (0.098, 0.008), (0.070, 0.016), (r, 0.03)], n);
        for (y, tint) in [(0.60, 0xe9b52c), (0.72, 0xd8dad8)] {
            f.turned(GLOSSY, tint, [0., y, 0.], &[(r, 0.), (r + 0.0015, 0.001), (r + 0.0015, 0.069), (r, 0.07)], n);
        }
        if near {
            f.turned(METAL, 0x6d7273, [0., 0.845, 0.], &[(r + 0.0006, 0.), (r + 0.0006, 0.004)], n);
        }
    }
}
fn stone(f: &mut Form, near: bool) {
    let r = 0.10;
    let profile: &[(f64, f64)] = if near {
        &[(r, 0.), (r, 0.55), (0.094, 0.565), (0.086, 0.575), (0.086, 0.605), (0.094, 0.615), (r, 0.63), (r, 0.72), (0.093, 0.76), (0.070, 0.788), (0.03, 0.80)]
    } else {
        &[(r, 0.), (r, 0.72), (0.05, 0.80)]
    };
    f.turned(MATTE, 0xb4b0a8, [0., 0., 0.], profile, if near { 24 } else { 8 });
    if near {
        // Flecks of dark mineral and a chipped edge. The stone has no map.
        for i in 0..90_u32 {
            let (a, y) = (i as f64 * 2.3999, 0.02 + (i * 37 % 89) as f64 / 89. * 0.52);
            let s = 0.003 + (i % 5) as f64 * 0.0008;
            f.at([0., y, 0.], a, |f| f.slab(MATTE, if i % 3 == 0 { 0xd5d2ca } else { 0x7c7871 }, &[[-s, -s], [s, -s * 0.6], [0., s]], r + 0.0006, 0.004));
        }
    }
}

/// Lids lie 4 mm proud, below the edge at which a foot would catch.
fn lid_sewer(f: &mut Form, near: bool) {
    let n = if near { 40 } else { 16 };
    f.turned(MATTE, 0x5a5955, [0., 0., 0.], &[(0.38, 0.), (0.378, 0.004), (0.332, 0.004), (0.330, 0.001)], n);
    f.turned(MATTE, CAST, [0., 0., 0.], &[(0.324, 0.0005), (0.322, 0.004), (0., 0.0045)], n);
    if !near {
        return;
    }
    // Studs in rings, two keyholes and a plain boss in place of the emblem.
    for (r, count) in [(0.285, 32), (0.235, 26), (0.185, 20), (0.135, 14)] {
        for (x, z) in ring(count, r) {
            f.at([x, 0.0042, z], js::atan2(x, z), |f| f.tapered(MATTE, 0x5c5b57, [0., 0.0025, 0.], [0.030, 0.005, 0.022], [0.022, 0.014], 0.));
        }
    }
    f.turned(MATTE, 0x5c5b57, [0., 0.004, 0.], &[(0.085, 0.), (0.082, 0.005), (0.068, 0.005), (0.066, 0.0015), (0., 0.0018)], 24);
    for s in [-1., 1.] {
        f.block(MATTE, 0x191918, [s * 0.304, 0.0045, 0.], [0.026, 0.003, 0.05], 0.);
    }
}
fn lid_telecom(f: &mut Form, near: bool) {
    f.block(MATTE, 0x5d5c58, [0., 0.00175, 0.], [1.30, 0.0035, 0.72], 0.);
    for s in [-1., 1.] {
        f.block(MATTE, CAST, [s * 0.313, 0.00275, 0.], [0.606, 0.0055, 0.66], 0.);
        if near {
            // Raised lozenges in alternating directions.
            for i in 0..9 {
                for j in 0..10 {
                    let (x, z) = (s * 0.313 + (i as f64 - 4.) * 0.062, (j as f64 - 4.5) * 0.062);
                    let a = if (i + j) % 2 == 0 { 0.79 } else { -0.79 };
                    f.at([x, 0.0055, z], a, |f| f.tapered(MATTE, 0x605f5b, [0., 0.002, 0.], [0.042, 0.004, 0.014], [0.034, 0.007], 0.));
                }
            }
            for z in [-0.29, 0.29] {
                f.block(MATTE, 0x191918, [s * 0.313, 0.008, z], [0.07, 0.0045, 0.022], 0.);
            }
        }
    }
}
fn lid_valve(f: &mut Form, near: bool) {
    let n = if near { 24 } else { 10 };
    f.turned(MATTE, 0x5a5955, [0., 0., 0.], &[(0.12, 0.), (0.118, 0.004), (0.094, 0.004), (0.092, 0.001)], n);
    f.turned(MATTE, 0x35507a, [0., 0., 0.], &[(0.089, 0.0005), (0.087, 0.004), (0., 0.0045)], n);
    if near {
        for i in -2..=2 {
            let z = i as f64 * 0.027;
            f.block(MATTE, 0x43608b, [0., 0.0055, z], [2. * (0.0060 - z * z).sqrt(), 0.003, 0.008], 0.);
        }
        f.block(MATTE, 0x191918, [0., 0.0065, 0.072], [0.03, 0.003, 0.012], 0.);
    }
}

fn no_parking(f: &mut Form, near: bool) {
    let yellow = 0xf2c12e;
    // Two boards hinged at the top, their feet 0.44 m apart.
    for s in [1., -1.] {
        f.at([0., 0., 0.], if s > 0. { 0. } else { js::PI }, |f| {
            f.moved(
                |[x, y, z]| [x, y, z + 0.20 * (1. - y / 0.92)],
                |f| {
                    f.block(GLOSSY, yellow, [0., 0.49, 0.016], [0.45, 0.82, 0.028], 0.010);
                    f.block(GLOSSY, yellow, [-0.17, 0.045, 0.016], [0.10, 0.09, 0.028], 0.008);
                    f.block(GLOSSY, yellow, [0.17, 0.045, 0.016], [0.10, 0.09, 0.028], 0.008);
                },
            );
        });
    }
    f.block(GLOSSY, 0xdfae22, [0., 0.905, 0.], [0.16, 0.035, 0.07], 0.012);
    if near {
        for s in [-1., 1.] {
            f.rod(GLOSSY, 0xdfae22, [s * 0.15, 0.898, 0.], [s * 0.21, 0.898, 0.], 0.016, 10);
            // The strap that stops the feet from sliding.
            f.rod(MATTE, 0x3c3c3a, [s * 0.215, 0.28, -0.14], [s * 0.215, 0.28, 0.14], 0.004, 5);
        }
    }
}
fn lamp_hood(f: &mut Form, near: bool) {
    let (steel, round) = (0x8d9291, if near { 24 } else { 8 });
    let sides = if near { 14 } else { 6 };
    f.turned(METAL, steel, [0., 0., 0.], &[(0.10, 0.), (0.10, 0.05), (0.075, 0.09), (0.075, 0.75), (0.055, 0.80), (0.050, 4.05), (0.030, 4.10)], sides);
    // The hook rises over the hood and comes down on its centre.
    let n = if near { 10 } else { 4 };
    let hook: Vec<P> = (0..=n)
        .map(|i| {
            let (s, c) = js::sin_cos(i as f64 / n as f64 * js::PI);
            [0., 4.08 + 0.46 * s, 0.21 * (1. - c)]
        })
        .collect();
    f.tube(METAL, steel, &hook, [0.024, 0.018], if near { 8 } else { 4 });
    let z = 0.42;
    // Hood with a rolled rim, closed from below around the glass.
    let hood = [(0.24, 3.905), (0.34, 3.89), (0.35, 3.90), (0.345, 3.915), (0.22, 3.99), (0.10, 4.03), (0.06, 4.09), (0.03, 4.10)];
    f.turned(GLOSSY, 0x5f6665, [0., 0., z], &hood, round);
    let bowl = [(0.02, 3.66), (0.12, 3.68), (0.20, 3.74), (0.238, 3.82), (0.245, 3.905)];
    f.turned(LENS, HOOD_GLASS, [0., 0., z], &bowl, round);
    if near {
        f.rod(METAL, steel, [0., 3.96, 0.03], [0., 3.96, z - 0.24], 0.009, 6);
        f.turned(METAL, 0x6d7271, [0., 1.02, 0.], &[(0.062, 0.), (0.062, 0.03)], sides);
        bolts(f, 0xa5aaaa, ring(4, 0.085).map(|(x, z)| [x, 0.05, z]));
    }
}
fn barrier(f: &mut Form, near: bool) {
    let (yellow, black) = (0xe9ac18, 0x242424);
    let sides = if near { 12 } else { 5 };
    // Bent from one pipe, with rounded shoulders.
    let mut hoop = vec![[-0.56, 0.04, 0.]];
    for i in 0..=(if near { 5 } else { 1 }) {
        let (s, c) = js::sin_cos(i as f64 / if near { 5. } else { 1. } * js::PI / 2.);
        hoop.push([-0.56 + 0.10 * (1. - c), 0.78 + 0.10 * s, 0.]);
    }
    let right: Vec<P> = hoop.iter().rev().map(|&[x, y, z]| [-x, y, z]).collect();
    hoop.extend(right);
    f.tube(GLOSSY, yellow, &hoop, [0.021; 2], sides);
    f.rod(GLOSSY, yellow, [-0.56, 0.22, 0.], [0.56, 0.22, 0.], 0.017, sides);
    for s in [-1., 1.] {
        f.rod(GLOSSY, yellow, [s * 0.56, 0.035, -0.26], [s * 0.56, 0.035, 0.26], 0.021, sides);
        f.rod(GLOSSY, yellow, [s * 0.30, 0.22, 0.], [s * 0.30, 0.62, 0.], 0.012, sides);
    }
    // Black tape round the lower bar and the feet.
    for i in 0..5 {
        let x = -0.44 + i as f64 * 0.22;
        f.rod(GLOSSY, black, [x - 0.05, 0.22, 0.], [x + 0.05, 0.22, 0.], 0.0176, sides);
    }
    for (x, z) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
        f.rod(MATTE, black, [x * 0.56, 0.035, z * 0.215], [x * 0.56, 0.035, z * 0.268], 0.025, sides);
    }
    f.block(GLOSSY, yellow, [0., 0.73, 0.], [1.02, 0.22, 0.012], 0.004);
}
fn tyre_post(f: &mut Form, near: bool) {
    let n = if near { 28 } else { 10 };
    f.turned(
        MATTE,
        0x2c2d2e,
        [0., 0., 0.],
        &[(0.21, 0.), (0.27, 0.012), (0.305, 0.05), (0.31, 0.09), (0.305, 0.14), (0.27, 0.178), (0.21, 0.19), (0.185, 0.18), (0.183, 0.155)],
        n,
    );
    f.turned(MATTE, 0x9c9a92, [0., 0., 0.], &[(0.184, 0.10), (0.184, 0.156), (0.10, 0.165), (0., 0.168)], n);
    f.turned(GLOSSY, 0xd9d9d2, [0., 0.15, 0.], &[(0.024, 0.), (0.024, 0.85), (0.016, 0.862)], if near { 12 } else { 6 });
    for y in [0.32, 0.55, 0.78] {
        f.turned(GLOSSY, 0xc8322b, [0., 0.15 + y - 0.1, 0.], &[(0.0245, 0.), (0.0247, 0.11)], if near { 12 } else { 6 });
    }
    if near {
        for (x, z) in ring(28, 0.312) {
            f.at([x, 0.03, z], js::atan2(x, z), |f| f.block(MATTE, 0x222324, [0., 0.06, -0.004], [0.034, 0.10, 0.008], 0.));
        }
    }
}

fn cycle_rack(f: &mut Form, tier: Tier) {
    let (near, far) = (tier == Tier::Full, tier == Tier::Far);
    let n = if near { 8 } else if far { 3 } else { 6 };
    let edge = |r: f64| if far { 0. } else { r };
    let steel = 0xb9bdbe;
    f.block(METAL, 0x8d9294, [0., 0.02, 0.], [3.60, 0.04, 0.14], edge(0.006));
    for i in 0..5 {
        let x = (i as f64 - 2.) * 0.75;
        // A hoop holds the front wheel.
        for s in [-1., 1.] {
            f.pipe(
                METAL,
                steel,
                &[[x + s * 0.045, 0.04, -0.05], [x + s * 0.045, 0.40, -0.03], [x + s * 0.040, 0.47, 0.03], [x + s * 0.045, 0.40, 0.09], [x + s * 0.045, 0.04, 0.11]],
                [0.011; 2],
                n,
            );
        }
        f.block(GLOSSY, 0x3d8f58, [x + 0.10, 0.27, -0.02], [0.05, 0.46, 0.09], edge(0.012));
        if near {
            f.block(GLOSSY, 0xe7e9e4, [x + 0.10, 0.42, 0.027], [0.034, 0.08, 0.004], 0.);
            f.block(METAL, 0x6e7476, [x + 0.10, 0.31, 0.03], [0.022, 0.03, 0.01], 0.002);
        }
    }
}
fn cycle(f: &mut Form, tier: Tier) {
    let (near, far) = (tier == Tier::Full, tier == Tier::Far);
    // 24 inch wheels, 1.08 m apart. Coordinates from the side: z forward.
    let (r, rear, front) = (0.305, -0.55, 0.53);
    let (white, green) = (0xe6e8e4, 0x3a9a5c);
    let round = if near { 28 } else { 10 };
    let n = if near { 10 } else if far { 3 } else { 5 };
    let edge = |r: f64| if far { 0. } else { r };
    for z in [rear, front] {
        let loop_ = |radius: f64| -> Vec<P> {
            (0..=round)
                .map(|i| {
                    let (s, c) = js::sin_cos(i as f64 / round as f64 * 2. * js::PI);
                    [0., r + c * radius, z + s * radius]
                })
                .collect()
        };
        f.pipe(MATTE, 0x232425, &loop_(r - 0.021), [0.021; 2], if near { 8 } else { 4 });
        f.pipe(METAL, 0xaeb2b3, &loop_(r - 0.047), [0.010; 2], if near { 6 } else { 3 });
        f.rod(METAL, 0x9a9fa1, [-0.045, r, z], [0.045, r, z], 0.022, n);
        if near {
            for i in 0..18 {
                let (s, c) = js::sin_cos(i as f64 / 18. * 2. * js::PI);
                let side = if i % 2 == 0 { 0.03 } else { -0.03 };
                f.pipe(METAL, 0xc9cccd, &[[side, r + c * 0.02, z + s * 0.02], [0., r + c * 0.255, z + s * 0.255]], [0.0013; 2], 3);
            }
        }
        // Mudguards cover the top and the rear of the wheel.
        let (a0, a1) = if z < 0. { (-2.0, 0.75) } else { (-1.75, 0.55) };
        let steps = if near { 12 } else { 5 };
        let guard = |w: f64, d: f64| -> Vec<Vec<P>> {
            (0..=steps)
                .map(|i| {
                    let (s, c) = js::sin_cos(a0 + (a1 - a0) * i as f64 / steps as f64);
                    let at = |x: f64, q: f64| [x, r + c * q, z + s * q];
                    let q = r + 0.022;
                    vec![at(w, q), at(-w, q), at(-w * 0.6, q + d), at(w * 0.6, q + d)]
                })
                .collect()
        };
        f.loft(GLOSSY, green, &guard(0.034, 0.012), [true; 2]);
    }
    let wire_sides = if far { 3 } else { 6 };
    let bar = |f: &mut Form, path: &[P], a: f64, b: f64, tint: u32| f.tube(GLOSSY, tint, path, [a, b], n);
    let (crank, seat, head) = ([0., 0.29, -0.09], [0., 0.62, -0.235], [0., 0.80, 0.345]);
    // Low step-through beam, seat tube, stays, fork.
    let beam = [crank, [0., 0.31, 0.02], [0., 0.42, 0.17], [0., 0.62, 0.29], [0., 0.74, 0.332]];
    // Three sides would make this one a third thinner.
    f.tube(GLOSSY, white, &beam, [0.032, 0.028], n.max(4));
    bar(f, &[crank, seat], 0.022, 0.019, white);
    f.pipe(METAL, 0xbabebf, &[seat, [0., 0.86, -0.315]], [0.0135; 2], n);
    for s in [-1., 1.] {
        bar(f, &[[s * 0.02, 0.29, -0.11], [s * 0.05, r, rear]], 0.011, 0.009, white);
        bar(f, &[[s * 0.015, 0.58, -0.235], [s * 0.05, r + 0.01, rear]], 0.010, 0.008, white);
        bar(f, &[[s * 0.045, 0.68, 0.385], [s * 0.050, 0.45, 0.45], [s * 0.050, r, front]], 0.013, 0.010, white);
        // Raised bar, grips, brake levers, pedals.
        f.pipe(METAL, 0xb4b8b9, &[[0., 1.00, 0.30], [s * 0.10, 1.05, 0.30], [s * 0.20, 1.07, 0.26], [s * 0.29, 1.06, 0.17]], [0.012, 0.011], n);
        f.rod(MATTE, 0x2b2d2f, [s * 0.225, 1.068, 0.238], [s * 0.305, 1.057, 0.155], 0.0165, n);
        if near {
            f.tube(METAL, 0x6d7274, &[[s * 0.19, 1.05, 0.28], [s * 0.24, 1.035, 0.26], [s * 0.30, 1.025, 0.18]], [0.005, 0.004], 5);
            f.tube(MATTE, 0x232425, &[[s * 0.17, 1.06, 0.28], [s * 0.10, 0.96, 0.40], [s * 0.04, 0.82, 0.38]], [0.0028; 2], 4);
        }
        let k = s * 0.165;
        f.rod(METAL, 0x8d9294, [s * 0.07, 0.29, -0.09], [s * 0.085, 0.29 + k * 0.35, -0.09 + k], 0.010, wire_sides);
        f.block(MATTE, 0x2b2d2f, [s * 0.135, 0.29 + k * 0.35, -0.09 + k], [0.09, 0.022, 0.075], edge(0.006));
    }
    bar(f, &[[0., 0.70, 0.372], head, [0., 0.88, 0.325]], 0.021, 0.021, white);
    f.rod(METAL, 0xb4b8b9, [0., 0.88, 0.325], [0., 1.00, 0.30], 0.014, n);
    // Saddle.
    let outline = |y: f64, k: f64| -> Vec<P> {
        [(0.085, -0.43), (0.095, -0.37), (0.055, -0.27), (0.018, -0.17), (-0.018, -0.17), (-0.055, -0.27), (-0.095, -0.37), (-0.085, -0.43)]
            .into_iter()
            .rev()
            .map(|(x, z)| [x * k, y, -0.32 + (z + 0.32) * k])
            .collect()
    };
    let top = [outline(0.862, 0.80), outline(0.885, 1.), outline(0.915, 0.98), outline(0.930, 0.72)];
    f.loft(MATTE, 0x26282a, &top, [true; 2]);
    // Terminal on the bar, chain case, basket, rack plate, stand.
    f.block(GLOSSY, 0x2d3133, [0., 1.055, 0.335], [0.12, 0.075, 0.05], edge(0.012));
    f.block(GLOSSY, green, [0.055, 0.30, -0.30], [0.014, 0.10, 0.54], edge(0.005));
    f.block(GLOSSY, green, [0., 0.645, rear + 0.02], [0.11, 0.17, 0.19], edge(0.02));
    f.rod(METAL, 0x7c8183, [-0.05, 0.25, -0.18], [-0.17, 0.005, -0.23], 0.008, wire_sides);
    let basket = |y: f64, k: f64| -> [P; 4] {
        let (w, z0, z1) = (0.165 * k, 0.40, 0.40 + 0.25 * k);
        [[-w, y, z0], [w, y, z0], [w, y, z1], [-w, y, z1]]
    };
    let (foot, rim) = (basket(0.76, 0.84), basket(0.99, 1.));
    let wire = 0x3a3e41;
    for i in 0..4 {
        let j = (i + 1) % 4;
        f.rod(GLOSSY, wire, rim[i], rim[j], 0.006, wire_sides);
        f.rod(GLOSSY, wire, foot[i], foot[j], 0.005, wire_sides);
        f.rod(GLOSSY, wire, foot[i], rim[i], 0.005, wire_sides);
        if near {
            let mix = |a: P, b: P, t: f64| -> P { std::array::from_fn(|k| a[k] + (b[k] - a[k]) * t) };
            for k in 1..8 {
                let t = k as f64 / 8.;
                f.pipe(GLOSSY, wire, &[mix(foot[i], foot[j], t), mix(rim[i], rim[j], t)], [0.0022; 2], 4);
            }
            for t in [0.25, 0.5, 0.75] {
                f.pipe(GLOSSY, wire, &[mix(foot[i], rim[i], t), mix(foot[j], rim[j], t)], [0.0022; 2], 4);
            }
            if i == 0 {
                for k in 1..8 {
                    let t = k as f64 / 8.;
                    f.pipe(GLOSSY, wire, &[mix(foot[0], foot[1], t), mix(foot[3], foot[2], t)], [0.0022; 2], 4);
                }
            }
        }
    }
    f.block(LENS, 0xf2f1e4, [0., 0.72, 0.665], [0.05, 0.045, 0.03], edge(0.01));
    f.block(LENS, 0xb7272a, [0., 0.60, rear - 0.085], [0.06, 0.035, 0.014], edge(0.005));
}

fn post_box(f: &mut Form, near: bool) {
    let red = 0xc3282b;
    f.block(MATTE, 0x4a4d4f, [0., 0.05, 0.], [0.40, 0.10, 0.36], 0.008);
    f.block(GLOSSY, red, [0., 0.62, 0.], [0.46, 1.06, 0.42], 0.030);
    // Arched top, the same section from front to back.
    let steps = if near { 14 } else { 6 };
    let section = |k: f64, z: f64| -> Vec<P> {
        (0..=steps)
            .map(|i| {
                let (s, c) = js::sin_cos(i as f64 / steps as f64 * js::PI);
                [c * 0.23 * k, 1.13 + s * 0.15 * k, z]
            })
            .collect()
    };
    f.loft(GLOSSY, red, &[section(0.93, -0.21), section(1., -0.19), section(1., 0.19), section(0.93, 0.21)], [true; 2]);
    // Two slots under a hood.
    f.block(GLOSSY, 0x96191e, [0., 1.075, 0.212], [0.38, 0.13, 0.008], 0.);
    for x in [-0.095, 0.095] {
        f.block(MATTE, 0x161213, [x, 1.068, 0.2155], [0.155, 0.034, 0.004], 0.);
        if near {
            f.moved(|[x, y, z]| [x, y - 0.35 * (z - 0.21), z], |f| f.block(GLOSSY, red, [x, 1.098, 0.232], [0.165, 0.008, 0.045], 0.002));
        }
    }
    if near {
        // Door, its lock and hinges, and a white label without an emblem.
        f.block(GLOSSY, 0xb52327, [0., 0.52, 0.211], [0.37, 0.70, 0.010], 0.003);
        f.turned(METAL, 0xc7cacb, [0.14, 0.545, 0.21], &[(0., 0.)], 3);
        f.block(METAL, 0xc7cacb, [0.145, 0.56, 0.219], [0.028, 0.045, 0.008], 0.003);
        for y in [0.28, 0.76] {
            f.rod(GLOSSY, 0xa81f24, [-0.189, y, 0.215], [-0.189, y + 0.07, 0.215], 0.007, 8);
        }
        f.block(GLOSSY, 0xf1efe8, [0., 0.93, 0.2115], [0.36, 0.085, 0.004], 0.001);
        f.block(GLOSSY, 0xf1efe8, [0.0, 0.70, 0.218], [0.20, 0.13, 0.003], 0.001);
    }
}

fn words(p: &Pen, value: &str, [x, y]: [f64; 2], width: f64, size: f64, tint: u32) {
    p.set_text_align(Align::Center);
    p.set_text_baseline(Baseline::Middle);
    p.set_font(Font::new(&["Seoul", "sans-serif"], 700, size));
    p.set_fill_style(hex(tint));
    p.fill_text(value, x, y, width);
}
fn paper(p: &Pen, w: f64, h: f64, tint: u32) {
    p.set_fill_style(hex(tint));
    p.fill_rect(0., 0., w, h);
}
/// Generic words, drawn just in front of their panels. None is lit from within.
fn lettering(f: &Frame<'_>, kind: Street) {
    match kind {
        NoParking => {
            let key = matte(f.batch, "props-kr-no-parking", 320., 560., 0.9, 1., |p, w, h| {
                paper(p, w, h, 0xf2c12e);
                p.begin_path();
                p.arc(w / 2., 128., 92., 0., 2. * js::PI);
                p.set_fill_style(hex(0xc9252b));
                p.fill();
                p.begin_path();
                p.arc(w / 2., 128., 66., 0., 2. * js::PI);
                p.set_fill_style(hex(0x20489b));
                p.fill();
                p.set_stroke_style(hex(0xc9252b));
                p.set_line_width(24.);
                p.begin_path();
                p.move_to(w / 2. - 58., 70.);
                p.line_to(w / 2. + 58., 186.);
                p.stroke();
                words(p, "주차", [w / 2., 312.], 280., 132., 0x1c1c1e);
                words(p, "금지", [w / 2., 452.], 280., 132., 0x1c1c1e);
            });
            let slope = js::atan2(0.20, 0.92);
            for turn in [0., js::PI] {
                let side = Frame::new(f.batch, f.p, f.yaw + turn);
                let rot = *Quaternion::default().set_from_euler(Euler::ordered(-slope, side.yaw, 0., Order::YXZ));
                let m = *Matrix4::new().compose(side.at(0., 0.50, 0.0318 + 0.20 * (1. - 0.50 / 0.92)), rot, v3(0.40, 0.70, 1.));
                f.batch.add(&UNITS.plane, key, &m, 0xffffff);
            }
        }
        Barrier => {
            let key = matte(f.batch, "props-kr-barrier", 640., 124., 0.92, 1., |p, w, h| {
                paper(p, w, h, 0xe9ac18);
                words(p, "안 전 제 일", [w / 2., 66.], 560., 86., 0x1f1f20);
            });
            for turn in [0., js::PI] {
                Frame::new(f.batch, f.p, f.yaw + turn).panel(key, 0., 0.73, 0.0072, 0.98, 0.19, 0xffffff);
            }
        }
        ClothesBin => {
            let key = matte(f.batch, "props-kr-clothes", 640., 260., 0.88, 1., |p, w, h| {
                paper(p, w, h, 0xe9ebe2);
                words(p, "의류 수거함", [w / 2., 84.], 580., 112., 0x23593f);
                words(p, "옷 · 신발 · 가방 · 담요", [w / 2., 176.], 580., 46., 0x33383a);
                words(p, "쓰레기를 버리지 마세요", [w / 2., 226.], 580., 36., 0xb12f2b);
            });
            f.panel(key, 0., 0.62, 0.3775, 0.62, 0.252, 0xffffff);
        }
        PostBox => {
            let key = matte(f.batch, "props-kr-post", 360., 85., 0.92, 1., |p, w, h| {
                paper(p, w, h, 0xf1efe8);
                words(p, "우 편", [w / 2. - 66., 45.], 150., 56., 0xb8242a);
                words(p, "POST", [w / 2. + 78., 45.], 150., 44., 0xb8242a);
            });
            f.panel(key, 0., 0.93, 0.2142, 0.345, 0.0815, 0xffffff);
            let key = matte(f.batch, "props-kr-post-times", 300., 195., 0.92, 1., |p, w, h| {
                paper(p, w, h, 0xf1efe8);
                words(p, "수집 시각", [w / 2., 32.], 260., 34., 0x2d3133);
                for (i, row) in ["평일  14:00", "토 · 공휴일 쉼"].into_iter().enumerate() {
                    p.set_fill_style(hex(0xb9bcb8));
                    p.fill_rect(14., 60. + i as f64 * 62., w - 28., 2.);
                    words(p, row, [w / 2., 94. + i as f64 * 62.], 260., 30., 0x2d3133);
                }
            });
            f.panel(key, 0., 0.70, 0.2202, 0.192, 0.1248, 0xffffff);
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Shape;
    use crate::scene::storefronts::testing::batch;
    use crate::scene::street_finish::{LED, street_materials};

    /// Width, height and depth in metres, and the most triangles near and far.
    const SIZES: [(Street, [f64; 3], usize, usize); 19] = [
        (Lamp, [0.40, 9.10, 5.1], 2600, 420),
        (LampTwin, [0.40, 9.10, 5.1], 3200, 560),
        (PoleGear, [1.0, 5.90, 0.95], 9000, 1300),
        (Bags, [2.05, 0.95, 1.12], 4200, 900),
        (FoodBins, [1.67, 1.01, 0.72], 4200, 1500),
        (ClothesBin, [0.98, 1.57, 0.95], 900, 420),
        (BollardSteel, [0.20, 0.91, 0.20], 900, 260),
        (BollardRubber, [0.21, 0.81, 0.21], 1100, 300),
        (BollardStone, [0.21, 0.81, 0.21], 1300, 100),
        (LidSewer, [0.77, 0.012, 0.77], 2200, 260),
        (LidTelecom, [1.31, 0.015, 0.73], 2400, 60),
        (LidValve, [0.25, 0.012, 0.25], 420, 160),
        (NoParking, [0.46, 0.93, 0.46], 700, 420),
        (TyrePost, [0.66, 1.02, 0.66], 1700, 420),
        (CycleRack, [3.61, 0.51, 0.25], 1600, 340),
        (Cycle, [0.64, 1.10, 1.78], 4100, 880),
        (PostBox, [0.47, 1.29, 0.53], 900, 260),
        (Barrier, [1.18, 0.91, 0.54], 1100, 420),
        (LampHood, [0.71, 4.60, 1.56], 1700, 420),
    ];

    #[test]
    fn sizes_and_costs_stay_as_listed() {
        let mut wrong = vec![];
        for (kind, limit, near, far) in SIZES {
            for (lod, most) in [(Lod::Near, near), (Lod::Mid, far)] {
                let made = mesh(kind, lod);
                let [low, high] = made.bounds();
                let size = [2. * high[0].max(-low[0]), high[1], 2. * high[2].max(-low[2])];
                let count = made.triangles();
                println!("{kind:?} {lod:?} {size:.3?} {count}");
                for (fits, what) in [
                    ((0..3).all(|i| size[i] <= limit[i] + 1e-6), "is too large"),
                    (low[1] >= -1e-6 && low[1] < 0.35 || kind == PoleGear, "floats or is sunk"),
                    (count <= most, "has too many triangles"),
                    (form::volume(&made) > 0., "is inside out"),
                ] {
                    if !fits {
                        wrong.push(format!("{kind:?} {lod:?} {what}: {low:?} {size:?} {count}"));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
        assert_eq!(SIZES.map(|s| s.0), Street::ALL);
    }

    /// 봉투는 아무 방향으로나 돌아가 놓이므로 가장 먼 쪽의 반지름으로 잰다.
    #[test]
    fn the_late_bag_keeps_to_the_room_of_its_heap() {
        /// `placing/foot.rs`의 `HALF`.
        const ROOM: [f64; 2] = [0.95, 0.5];
        for lod in [Lod::Near, Lod::Mid] {
            let [low, high] = mesh_of("late bag", lod, late_bag).bounds();
            let r = [-low[0], high[0], -low[2], high[2]].into_iter().fold(0., f64::max);
            assert!(r > 0.1 && LATE[0] + r <= ROOM[0] && LATE[1] + r <= ROOM[1], "{lod:?} {r:.3}");
        }
    }
    #[test]
    fn the_hooded_lamp_burns_with_the_street_lamps() {
        let f = batch();
        street_materials(&f.kit);
        let b = Batch::new(&f.course, &f.kit, "street furniture");
        model(&b, v3(0., 0., 0.), 0.3, 0, Lod::Near, LampHood);
        assert!(b.uses(LED) && !b.uses(LENS));
        // Steel, hood, glass and the light on the ground.
        assert_eq!(b.finish().draws.len(), 4);
    }
    #[test]
    fn many_copies_share_their_draws() {
        let f = batch();
        let count = |n: usize| {
            let b = Batch::new(&f.course, &f.kit, "street furniture");
            for i in 0..n {
                for kind in Street::ALL {
                    model(&b, v3(i as f64 * 5., 0., 0.), 0.3, 2, Lod::Near, kind);
                }
            }
            let draws = b.finish().draws;
            assert!(draws.iter().all(|d| matches!(&d.shape, Shape::Standard(g) if g.has.normal)));
            draws.len()
        };
        assert_eq!(count(1), count(5));
    }
}
