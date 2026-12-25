//! Lineside equipment of Korean railways. Metres. "Est." marks an estimate
//! by eye. Two kinds of origin, both with +Z toward the reader or the train:
//! ground objects stand with p at the centre of their foot on the ground.
//! The point machine and the buffer stops have p on the track centre at the
//! height of the rail head. The caller supplies the rails (1.435 m between
//! the heads), sleepers and ballast, checks the loading gauge and stops the
//! train short of `BUFFER_FACE`.
//! Buffer stops, placed by scene/buffer_stop*.rs: this file only has shapes.
use super::form::{Form, GLOSSY, MATTE, METAL, Made, P};
use super::platform_korail::TextFace;
use super::*;
use std::collections::HashMap;
use std::sync::Mutex;

/// From the track centre to the middle of a 65 mm rail head.
const RAIL: f64 = 1.435 / 2. + 0.0325;
/// The pads of every buffer stop are this far ahead (+Z) of p.
pub const BUFFER_FACE: f64 = 0.;
/// Length of one unit along X.
pub const TROUGH: f64 = 3.;
pub const RAILING: f64 = 2.;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Trackside {
    /// Signal relay case, two doors on +Z. 1.10 × 0.55 × 1.55 m est.
    RelayCase,
    /// A low junction box on a post. 0.42 × 0.24 × 1.05 m est.
    JunctionBox,
    /// Prefabricated electrical room. 4.8 × 2.5 × 2.95 m est.
    PowerRoom,
    /// Concrete cable trough with loose lids, `TROUGH` along X. 0.42 m wide
    /// and 0.20 m above the ground, est.
    Trough,
    /// Pipe rail beside a workers' path, `RAILING` along X, 1.10 m high.
    Railing,
    /// Low concrete post with an upright face for curve data, 0.75 m est.
    CurvePost,
    /// Steel post with a plate for a speed, lower edge 1.75 m est.
    SpeedPost,
    /// Electric point machine right (+X) of the rail with its rods to the
    /// blades, which run along Z. Case 1.05 × 0.52 × 0.30 m est.
    PointMachine,
    /// Reinforced block across the track with rubber pads.
    BufferConcrete,
    /// Bent and braced old rails with a timber or steel beam.
    BufferRail,
    /// Steel frame with two hydraulic rams.
    BufferHydraulic,
}
use Trackside::*;

impl Trackside {
    pub const ALL: [Self; 11] = [
        RelayCase, JunctionBox, PowerRoom, Trough, Railing, CurvePost, SpeedPost, PointMachine, BufferConcrete, BufferRail,
        BufferHydraulic,
    ];
}

/// Size of the box around an object and the plate for the caller's lettering.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placed {
    pub size: Vector3,
    pub face: Option<TextFace>,
}

pub fn model(b: &Batch, p: Vector3, yaw: f64, lod: Lod, kind: Trackside) -> Placed {
    let made = mesh(kind, lod);
    made.put(b, p, yaw);
    let [low, high] = made.bounds();
    let f = Frame::new(b, p, yaw);
    let face = |y, z, width, height| Some(TextFace { center: f.at(0., y, z), yaw, width, height });
    Placed {
        size: v3(2. * js::max(-low[0], high[0]), high[1] - low[1], 2. * js::max(-low[2], high[2])),
        face: match kind {
            CurvePost => face(0.54, 0.0725, 0.19, 0.34),
            SpeedPost => face(2.05, 0.047, 0.55, 0.55),
            BufferConcrete => face(0.62, -0.146, 0.44, 0.44),
            BufferRail => face(1.36, -0.096, 0.38, 0.38),
            BufferHydraulic => face(1.40, -0.376, 0.38, 0.38),
            _ => None,
        },
    }
}

pub fn mesh(kind: Trackside, lod: Lod) -> Arc<Made> {
    static CACHE: LazyLock<Mutex<HashMap<(Trackside, bool), Arc<Made>>>> = LazyLock::new(Default::default);
    let near = lod == Lod::Near;
    let mut list = CACHE.lock().unwrap();
    list.entry((kind, near))
        .or_insert_with(|| {
            let mut f = Form::default();
            match kind {
                RelayCase => relay_case(&mut f, near),
                JunctionBox => junction_box(&mut f, near),
                PowerRoom => power_room(&mut f, near),
                Trough => trough(&mut f, near),
                Railing => railing(&mut f, near),
                CurvePost => curve_post(&mut f),
                SpeedPost => speed_post(&mut f, near),
                PointMachine => point_machine(&mut f, near),
                BufferConcrete => buffer_concrete(&mut f, near),
                BufferRail => buffer_rail(&mut f, near),
                BufferHydraulic => buffer_hydraulic(&mut f, near),
            }
            Arc::new(f.done())
        })
        .clone()
}

const CONCRETE: u32 = 0xa39f96;
const CASE: u32 = 0xb4b8b6;
const ZINC: u32 = 0xa4a9aa;
const RUST: u32 = 0x6a4a36;
const BLACK: u32 = 0x232425;

fn bolt(f: &mut Form, at: P, r: f64) {
    f.turned(METAL, 0x9a9e9e, at, &[(r, 0.), (r, r * 0.9), (r * 0.5, r * 1.3)], 6);
}
/// Slats of a ventilator facing +Z.
fn slats(f: &mut Form, near: bool, [x, y, z]: P, [w, h]: [f64; 2], tint: u32) {
    f.block(MATTE, 0x34383a, [x, y, z], [w, h, 0.004], 0.);
    if near {
        let n = (h / 0.035) as usize;
        for i in 0..n {
            let at = y - h / 2. + (i as f64 + 0.5) * h / n as f64;
            f.moved(|[x, y, q]| [x, y - 0.6 * (q - z), q], |f| f.block(GLOSSY, tint, [x, at, z + 0.007], [w, 0.012, 0.018], 0.));
        }
    }
}

fn relay_case(f: &mut Form, near: bool) {
    f.block(MATTE, CONCRETE, [0., 0.09, 0.], [1.20, 0.18, 0.66], 0.015);
    f.block(GLOSSY, CASE, [0., 0.83, 0.], [1.10, 1.30, 0.55], 0.012);
    // A shallow roof overhangs the doors.
    f.moved(|[x, y, z]| [x, y + 0.05 * (z + 0.3), z], |f| f.block(GLOSSY, 0xa8acaa, [0., 1.50, 0.], [1.18, 0.045, 0.64], 0.012));
    for s in [-1., 1.] {
        f.block(GLOSSY, CASE + 0x050505, [s * 0.265, 0.83, 0.279], [0.505, 1.20, 0.014], 0.005);
        slats(f, near, [s * 0.265, 0.36, 0.287], [0.32, 0.16], CASE);
        if near {
            for y in [0.42, 0.83, 1.24] {
                f.rod(METAL, ZINC, [s * 0.523, y, 0.287], [s * 0.523, y + 0.08, 0.287], 0.009, 8);
            }
            slats(f, near, [s * 0.265, 1.32, 0.287], [0.32, 0.09], CASE);
        }
    }
    if near {
        f.block(METAL, 0x787d7e, [0.055, 0.86, 0.294], [0.03, 0.15, 0.018], 0.005);
        f.block(MATTE, 0xecead9, [-0.265, 1.07, 0.2875], [0.26, 0.10, 0.003], 0.);
        f.block(MATTE, 0xe8b72a, [0.265, 1.07, 0.2875], [0.13, 0.115, 0.003], 0.);
        // Cables enter through a pipe in the plinth, an earth strap at the end.
        for x in [-0.35, -0.24] {
            f.tube(MATTE, 0x3c4042, &[[x, 0.05, -0.30], [x, 0.05, -0.40], [x, -0.02, -0.45]], [0.035; 2], 10);
        }
        f.rod(METAL, 0x7d6a45, [0.556, 0.05, 0.1], [0.556, 0.30, 0.1], 0.006, 5);
    }
}
fn junction_box(f: &mut Form, near: bool) {
    f.turned(METAL, ZINC, [0., 0., 0.], &[(0.045, 0.), (0.045, 0.62)], if near { 14 } else { 6 });
    f.block(MATTE, CONCRETE, [0., 0.03, 0.], [0.34, 0.06, 0.34], 0.01);
    f.block(GLOSSY, CASE, [0., 0.82, 0.], [0.42, 0.42, 0.24], 0.02);
    f.block(GLOSSY, CASE + 0x060606, [0., 0.82, 0.122], [0.38, 0.38, 0.016], 0.007);
    f.moved(|[x, y, z]| [x, y - 0.10 * z, z], |f| f.block(GLOSSY, CASE, [0., 1.04, 0.01], [0.46, 0.02, 0.30], 0.006));
    if near {
        for x in [-0.1, 0., 0.1] {
            f.tube(MATTE, BLACK, &[[x, 0.62, -0.02], [x * 0.8, 0.50, -0.03], [x * 0.55, 0.30, -0.055], [x * 0.55, 0., -0.06]], [0.013; 2], 8);
        }
        f.block(METAL, 0x787d7e, [0.15, 0.82, 0.134], [0.02, 0.06, 0.012], 0.003);
        for (x, z) in [(-0.13, -0.13), (-0.13, 0.13), (0.13, -0.13), (0.13, 0.13)] {
            bolt(f, [x, 0.06, z], 0.012);
        }
    }
}
fn power_room(f: &mut Form, near: bool) {
    let wall = 0xd3cfc0;
    f.block(MATTE, CONCRETE, [0., 0.15, 0.], [5.0, 0.30, 2.7], 0.02);
    f.block(GLOSSY, wall, [0., 1.55, 0.], [4.8, 2.50, 2.5], 0.02);
    f.moved(|[x, y, z]| [x, y - 0.03 * z, z], |f| f.block(GLOSSY, 0x7f8787, [0., 2.86, 0.], [5.02, 0.09, 2.72], 0.02));
    // Pressed panels between posts, on all four sides.
    if near {
        for i in 0..23 {
            let x = -2.31 + i as f64 * 0.21;
            for s in [-1., 1.] {
                if s < 0. || !(-1.75..0.45).contains(&x) {
                    f.block(GLOSSY, wall - 0x080808, [x, 1.55, s * 1.252], [0.045, 2.40, 0.010], 0.);
                }
            }
        }
        for i in 0..11 {
            let z = -1.05 + i as f64 * 0.21;
            for s in [-1., 1.] {
                f.block(GLOSSY, wall - 0x080808, [s * 2.402, 1.55, z], [0.010, 2.40, 0.045], 0.);
            }
        }
    }
    for s in [-1., 1.] {
        // Double steel door, left of the middle.
        let x = -0.65 + s * 0.47;
        f.block(GLOSSY, 0x7d8a8d, [x, 1.38, 1.262], [0.92, 2.10, 0.03], 0.006);
        slats(f, near, [x, 0.68, 1.279], [0.6, 0.36], 0x7d8a8d);
        if near {
            f.rod(METAL, 0xb9bdbd, [-0.65 + s * 0.07, 1.25, 1.30], [-0.65 + s * 0.07, 1.45, 1.30], 0.010, 8);
        }
    }
    f.block(MATTE, CONCRETE, [-0.65, 0.09, 1.60], [2.1, 0.18, 0.55], 0.015);
    f.block(GLOSSY, 0x7f8787, [-0.65, 2.52, 1.42], [2.1, 0.04, 0.40], 0.01);
    f.block(MATTE, 0xe8b72a, [-1.12, 1.75, 1.279], [0.26, 0.23, 0.004], 0.);
    f.block(MATTE, 0xecead9, [-0.18, 1.80, 1.279], [0.40, 0.18, 0.004], 0.);
    // Air conditioners and a roof fan.
    for x in [0.95, 1.85] {
        f.block(GLOSSY, 0xdcdcd4, [x, 0.72, 1.45], [0.80, 0.62, 0.32], 0.015);
        let n = if near { 24 } else { 8 };
        f.moved(|[a, b, c]| [x - 0.13 + a, 0.72 + c, 1.61 + b], |f| f.turned(MATTE, 0x3b3f40, [0., 0., 0.], &[(0.24, 0.), (0.235, 0.008), (0., 0.008)], n));
        for z in [1.36, 1.54] {
            f.block(METAL, ZINC, [x, 0.355, z], [0.86, 0.05, 0.05], 0.);
        }
        f.block(MATTE, CONCRETE, [x, 0.165, 1.45], [0.9, 0.33, 0.40], 0.01);
        if near {
            for i in 0..7 {
                let r = 0.05 + i as f64 * 0.03;
                let circle: Vec<P> = (0..=20)
                    .map(|k| {
                        let (s, c) = js::sin_cos(k as f64 / 20. * 2. * js::PI);
                        [x - 0.13 + s * r, 0.72 + c * r, 1.623]
                    })
                    .collect();
                f.tube(METAL, 0xb9bdbd, &circle, [0.003; 2], 3);
            }
            f.tube(MATTE, 0xd9d6cb, &[[x + 0.3, 0.6, 1.33], [x + 0.3, 0.6, 1.30], [x + 0.3, 2.2, 1.30], [x + 0.3, 2.2, 1.2]], [0.025; 2], 8);
        }
    }
    f.turned(METAL, ZINC, [1.4, 2.86, -0.3], &[(0.17, 0.), (0.17, 0.10), (0.24, 0.13), (0.24, 0.20), (0.10, 0.27), (0., 0.28)], if near { 20 } else { 8 });
}

fn trough(f: &mut Form, near: bool) {
    for s in [-1., 1.] {
        f.block(MATTE, CONCRETE, [0., 0.075, s * 0.18], [TROUGH, 0.15, 0.055], 0.006);
    }
    f.block(MATTE, 0x6f6c66, [0., 0.02, 0.], [TROUGH, 0.04, 0.31], 0.);
    if near {
        for (z, y) in [(-0.09, 0.055), (-0.03, 0.06), (0.04, 0.055), (0.10, 0.06)] {
            f.rod(MATTE, BLACK, [-TROUGH / 2., y, z], [TROUGH / 2., y, z], 0.018, 6);
        }
    }
    let count = 6;
    for i in 0..count {
        // Lids are lifted for work and never go back quite straight.
        let k = i as f64;
        let (shift, turn) = (0.008 * js::sin(k * 2.7), 0.014 * js::sin(k * 4.1));
        let tint = [CONCRETE, 0xaba79d, 0x9a968c, 0xb0aca3][i % 4];
        f.at([(k - (count - 1) as f64 / 2.) * TROUGH / count as f64, 0., shift], turn, |f| {
            f.block(MATTE, tint, [0., 0.176, 0.], [TROUGH / count as f64 - 0.012, 0.048, 0.41], if near { 0.007 } else { 0. });
            if near {
                for s in [-1., 1.] {
                    f.block(MATTE, 0x46443f, [s * 0.17, 0.1995, 0.], [0.025, 0.003, 0.085], 0.);
                }
            }
        });
    }
}
fn railing(f: &mut Form, near: bool) {
    let n = if near { 10 } else { 5 };
    // Posts at both ends belong to every unit: at a joint they are one post
    // drawn half each, so units can be repeated without a double post.
    let x = -RAILING / 2.;
    f.rod(METAL, ZINC, [x, 0., 0.], [x, 1.08, 0.], 0.0243, n);
    for y in [0.35, 0.72, 1.08] {
        f.rod(METAL, ZINC, [-RAILING / 2., y, 0.], [RAILING / 2., y, 0.], if y > 1. { 0.0213 } else { 0.017 }, n);
    }
    f.block(METAL, 0x92989a, [x, 0.006, 0.], [0.13, 0.012, 0.13], 0.002);
    f.block(METAL, ZINC, [0., 0.06, 0.012], [RAILING, 0.10, 0.004], 0.);
    if near {
        for (dx, dz) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
            bolt(f, [x + dx * 0.048, 0.012, dz * 0.048], 0.011);
        }
        for y in [0.35, 0.72] {
            f.rod(METAL, 0x92989a, [x - 0.03, y, 0.], [x + 0.03, y, 0.], 0.0215, n);
        }
    }
}
fn curve_post(f: &mut Form) {
    f.tapered(MATTE, 0xd8d5ca, [0., 0.375, 0.], [0.23, 0.75, 0.13], [0.23, 0.13], 0.012);
    f.block(MATTE, CONCRETE, [0., 0.02, 0.], [0.34, 0.05, 0.24], 0.01);
}
fn speed_post(f: &mut Form, near: bool) {
    let n = if near { 14 } else { 6 };
    f.turned(METAL, ZINC, [0., 0., 0.], &[(0.030, 0.), (0.030, 2.36), (0., 2.37)], n);
    // p is 0.12 m over the slab under the ballast, so the footing goes deeper.
    f.block(MATTE, CONCRETE, [0., -0.07, 0.], [0.32, 0.28, 0.32], 0.012);
    f.block(METAL, 0xc9cccb, [0., 2.05, 0.040], [0.60, 0.60, 0.004], 0.);
    if near {
        for y in [1.86, 2.24] {
            f.block(METAL, 0x92989a, [0., y, 0.033], [0.50, 0.035, 0.010], 0.);
            f.block(METAL, 0x92989a, [0., y, -0.004], [0.09, 0.035, 0.066], 0.004);
        }
    }
}

fn point_machine(f: &mut Form, near: bool) {
    let dark = 0x2b2c2d;
    // Rail foot to the case: 1.35 m from the track centre, clear of the rail.
    let (x, top) = (1.40, -0.02);
    let y = |v: f64| top - 0.30 + v;
    // Two long sleepers carry the plate.
    for z in [-0.32, 0.32] {
        f.block(MATTE, 0x4c4338, [0.50, -0.265, z], [1.05, 0.17, 0.24], 0.);
        // Lower under the machine.
        f.block(MATTE, 0x4c4338, [1.42, -0.426, z], [0.90, 0.17, 0.24], 0.);
    }
    f.block(METAL, 0x565b5c, [x, y(0.) - 0.012, 0.], [0.72, 0.018, 1.10], 0.);
    // A cast gear case with a flat lid, the box of the contacts at one end and
    // the round motor at the other: low, dark and uneven at Incheon (3636).
    // The sizes are estimates.
    let sides = if near { 16 } else { 8 };
    f.block(MATTE, dark, [x, y(0.115), -0.02], [0.48, 0.23, 0.40], 0.03);
    f.block(MATTE, 0x3a3b3b, [x, y(0.26), -0.02], [0.40, 0.06, 0.32], 0.02);
    f.block(MATTE, dark, [x + 0.02, y(0.095), -0.37], [0.36, 0.19, 0.32], 0.03);
    f.rod(MATTE, dark, [x - 0.02, y(0.15), 0.17], [x - 0.02, y(0.15), 0.50], 0.125, sides);
    f.rod(MATTE, 0x3a3b3b, [x - 0.02, y(0.15), 0.27], [x - 0.02, y(0.15), 0.30], 0.137, sides);
    // Throw rod and detector rods under both rails to the blades.
    let rod = |f: &mut Form, z: f64, r: f64, from: f64, to: f64| f.rod(METAL, 0x5b5f5f, [from, -0.225, z], [to, -0.225, z], r, if near { 10 } else { 5 });
    rod(f, 0.05, 0.022, x - 0.2, -0.62);
    rod(f, -0.12, 0.013, x - 0.2, 0.60);
    rod(f, -0.18, 0.013, x - 0.2, -0.60);
    if near {
        for (dx, dz) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
            bolt(f, [x + dx * 0.31, y(0.) - 0.004, dz * 0.48], 0.020);
        }
        for z in [-0.44, -0.32, 0.08] {
            f.block(METAL, 0x5b5f5f, [x + 0.21, y(0.17), z], [0.08, 0.05, 0.04], 0.004);
        }
        // Crank cover, cable gland and hose.
        f.turned(METAL, 0x5b5f5f, [x + 0.08, y(0.289), -0.02], &[(0.045, 0.), (0.045, 0.008), (0., 0.010)], 14);
        f.tube(MATTE, BLACK, &[[x + 0.1, y(0.08), -0.5], [x + 0.1, y(0.07), -0.62], [x + 0.2, y(-0.05), -0.75], [x + 0.42, y(-0.12), -0.82]], [0.028; 2], 10);
        // Jaws between the rods and the blades, turnbuckles.
        for s in [-1., 1.] {
            f.block(METAL, 0x5b5f5f, [s * 0.60, -0.185, 0.05], [0.06, 0.09, 0.07], 0.008);
            f.block(METAL, 0x5b5f5f, [s * 0.60, -0.185, if s > 0. { -0.12 } else { -0.18 }], [0.045, 0.08, 0.05], 0.008);
        }
        f.rod(METAL, 0x777b7b, [0.20, -0.225, 0.05], [0.38, -0.225, 0.05], 0.032, 6);
        for (z, x0) in [(-0.12, 1.02), (-0.18, 0.98)] {
            f.rod(METAL, 0x777b7b, [x0, -0.225, z], [x0 + 0.09, -0.225, z], 0.020, 6);
        }
    }
}

/// Rubber pads on +Z with their front at `BUFFER_FACE`.
fn pads(f: &mut Form, near: bool, x: f64, y: f64) {
    f.moved(
        |[a, b, c]| [x + a, y + c, BUFFER_FACE - 0.14 + b],
        |f| f.turned(MATTE, BLACK, [0., 0., 0.], &[(0.19, 0.), (0.19, 0.09), (0.165, 0.125), (0.09, 0.14), (0., 0.14)], if near { 24 } else { 8 }),
    );
}
/// Hazard stripes on a face toward +Z.
fn stripes(f: &mut Form, near: bool, [x, y, z]: P, [w, h]: [f64; 2]) {
    f.block(MATTE, 0xe6b327, [x, y, z], [w, h, 0.004], 0.);
    if !near {
        return;
    }
    let step = 0.30;
    let n = (w / step) as i32 + 2;
    for i in -1..n {
        let a = x - w / 2. + i as f64 * step;
        let clip = |v: f64| v.clamp(x - w / 2., x + w / 2.);
        // A parallelogram leaning by its height, cut at the ends of the face.
        let q = [[clip(a), y - h / 2.], [clip(a + 0.15), y - h / 2.], [clip(a + 0.15 + h), y + h / 2.], [clip(a + h), y + h / 2.]];
        if q[1][0] - q[0][0] > 0.02 || q[2][0] - q[3][0] > 0.02 {
            f.slab(MATTE, 0x1e1f20, &q, z + 0.0035, 0.001);
        }
    }
}
/// The board of black wedges is the caller's texture on this blank.
fn board(f: &mut Form, near: bool, y: f64, z: f64, foot: f64) {
    f.block(METAL, 0xd9dbd8, [0., y, z], [0.42, 0.42, 0.008], 0.);
    f.rod(METAL, ZINC, [0., foot, z - 0.03], [0., y + 0.17, z - 0.03], 0.024, if near { 10 } else { 5 });
}
fn buffer_concrete(f: &mut Form, near: bool) {
    // Coupler height is about 0.9 m, the pads about 0.55 m up at the frame.
    f.moved(
        |[x, y, z]| [x, y, z - 0.10 * (y + 0.2).max(0.)],
        |f| {
            f.block(MATTE, CONCRETE, [0., 0.32, -0.62], [2.50, 1.10, 0.92], if near { 0.03 } else { 0. });
        },
    );
    f.block(MATTE, 0x8e8a81, [0., -0.14, -0.75], [2.80, 0.24, 1.50], 0.02);
    for s in [-1., 1.] {
        pads(f, near, s * 0.88, 0.62);
        f.block(METAL, 0x565b5c, [s * 0.88, 0.62, -0.20], [0.46, 0.46, 0.13], 0.);
    }
    stripes(f, near, [0., 0.22, -0.166], [2.44, 0.26]);
    f.block(METAL, 0xd9dbd8, [0., 0.62, -0.152], [0.48, 0.48, 0.006], 0.);
    if near {
        // Rain streaks and form tie holes.
        for (x, w, h) in [(-1.05, 0.05, 0.30), (-0.48, 0.035, 0.22), (0.41, 0.06, 0.26), (1.12, 0.04, 0.34)] {
            f.block(MATTE, 0x7c786e, [x, 0.862 - h / 2., -0.236 - 0.10 * (0.36 - h / 2.) + 0.012], [w, h * 0.55, 0.012], 0.);
        }
    }
}

/// An outline of the 50 kg rail, foot down, centred on x, head at y = 0.
fn rail_section() -> [[f64; 2]; 12] {
    [
        [-0.0635, -0.153], [0.0635, -0.153], [0.0635, -0.142], [0.009, -0.122], [0.008, -0.048], [0.0325, -0.036], [0.0325, -0.004],
        [0.026, 0.], [-0.026, 0.], [-0.0325, -0.004], [-0.0325, -0.036], [-0.008, -0.048],
    ]
}
/// A piece of old rail along a path in the YZ plane at `x`.
fn rail(f: &mut Form, x: f64, path: &[[f64; 2]], tint: u32) {
    let section = rail_section();
    let n = path.len();
    let rings: Vec<Vec<P>> = (0..n)
        .map(|i| {
            let (a, b) = (path[i.saturating_sub(1)], path[(i + 1).min(n - 1)]);
            let (dy, dz) = (b[0] - a[0], b[1] - a[1]);
            let l = js::sqrt(dy * dy + dz * dz);
            // Up is square to the direction of the path.
            let (uy, uz) = (-dz / l, dy / l);
            section.iter().map(|[u, v]| [x + u, path[i][0] + uy * v, path[i][1] + uz * v]).collect()
        })
        .collect();
    f.loft(METAL, tint, &rings, [false; 2]);
    // The section is not convex, so its ends are fans from the web.
    for (ring, flip) in [(&rings[0], true), (&rings[n - 1], false)] {
        let c = std::array::from_fn(|k| ring.iter().map(|p| p[k]).sum::<f64>() / ring.len() as f64);
        for i in 0..ring.len() {
            let (p, q) = (ring[i], ring[(i + 1) % ring.len()]);
            f.triangle(METAL, tint, if flip { [c, q, p] } else { [c, p, q] });
        }
    }
}
fn buffer_rail(f: &mut Form, near: bool) {
    let steps = if near { 8 } else { 3 };
    for s in [-1., 1.] {
        // The running rail sweeps up to the beam, a strut takes the thrust.
        let mut bend: Vec<[f64; 2]> = (0..=steps)
            .map(|i| {
                let (sn, c) = js::sin_cos(i as f64 / steps as f64 * 1.25);
                [0.42 * (1. - c), 0.75 - 1.05 * sn / js::sin(1.25)]
            })
            .collect();
        bend.push([1.02, -0.42]);
        rail(f, s * RAIL, &bend, RUST);
        rail(f, s * RAIL, &[[0.86, -0.46], [-0.02, -1.90]], 0x5f4433);
        rail(f, s * (RAIL - 0.17), &[[0.01, 0.30], [0.01, -1.95]], 0x5f4433);
        pads(f, near, s * 0.88, 0.92);
        if near {
            f.block(METAL, 0x55453a, [s * RAIL, 0.05, -1.80], [0.20, 0.16, 0.22], 0.01);
            for dy in [-0.09, 0.09] {
                f.rod(METAL, 0x7b7f7e, [s * RAIL - 0.05, 0.92 + dy, -0.42], [s * RAIL - 0.05, 0.92 + dy, -0.10], 0.014, 6);
            }
        }
    }
    f.block(MATTE, 0x5a4a3a, [0., 0.92, -0.26], [2.50, 0.32, 0.24], 0.015);
    stripes(f, near, [0., 0.92, -0.138], [2.48, 0.30]);
    board(f, near, 1.36, -0.102, 1.0);
}
fn buffer_hydraulic(f: &mut Form, near: bool) {
    let (red, n) = (0xb8392e, if near { 20 } else { 8 });
    for s in [-1., 1.] {
        // Welded side frames clamped to the rails.
        let x = s * RAIL;
        for (a, b, w) in [
            ([0.07, 0.10], [0.07, -2.70], 0.16),
            ([0.10, -0.62], [0.98, -0.62], 0.16),
            ([0.92, -0.66], [0.12, -2.50], 0.13),
        ] {
            let (dy, dz) = (b[0] - a[0], b[1] - a[1]);
            let l: f64 = js::sqrt(dy * dy + dz * dz);
            let (ny, nz) = (dz / l * w / 2., -dy / l * w / 2.);
            let ring = |[y, z]: [f64; 2]| -> Vec<P> {
                vec![[x - 0.07, y - ny, z - nz], [x + 0.07, y - ny, z - nz], [x + 0.07, y + ny, z + nz], [x - 0.07, y + ny, z + nz]]
            };
            let (first, last) = (ring(a), ring(b));
            // Counter-clockwise about the direction from a to b.
            f.loft(GLOSSY, red, &[first, last], [true; 2]);
        }
        // Ram: a wide cylinder with a bright rod and the pad on its end.
        let along = |f: &mut Form, finish, tint, r: f64, z0: f64, z1: f64| f.rod(finish, tint, [s * 0.88, 0.90, z0], [s * 0.88, 0.90, z1], r, n);
        along(f, GLOSSY, 0x3f484d, 0.125, -1.30, -0.50);
        along(f, METAL, 0xd2d6d6, 0.070, -0.52, -0.12);
        pads(f, near, s * 0.88, 0.90);
        if near {
            along(f, GLOSSY, 0x2f373b, 0.140, -0.56, -0.48);
            along(f, GLOSSY, 0x2f373b, 0.140, -1.32, -1.24);
            along(f, METAL, 0x8d9294, 0.180, -0.155, -0.125);
            for z in [-0.35, -1.2, -2.3] {
                f.block(METAL, 0x6d7273, [x, -0.03, z], [0.26, 0.07, 0.15], 0.01);
                for dx in [-0.10, 0.10] {
                    bolt(f, [x + dx, 0.005, z], 0.018);
                }
            }
        }
    }
    f.block(GLOSSY, red, [0., 0.90, -0.72], [2.36, 0.34, 0.17], 0.012);
    f.block(GLOSSY, red, [0., 0.13, -2.45], [1.60, 0.14, 0.14], 0.01);
    stripes(f, near, [0., 0.90, -0.632], [1.44, 0.30]);
    board(f, near, 1.40, -0.382, 1.05);
    f.block(METAL, ZINC, [0., 1.09, -0.52], [0.08, 0.02, 0.40], 0.);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::storefronts::testing::batch;

    /// Most triangles near and far.
    const COSTS: [(Trackside, usize, usize); 11] = [
        (RelayCase, 1500, 330),
        (JunctionBox, 700, 260),
        (PowerRoom, 5200, 940),
        (Trough, 900, 220),
        (Railing, 420, 180),
        (CurvePost, 160, 160),
        (SpeedPost, 420, 160),
        (PointMachine, 1300, 420),
        (BufferConcrete, 720, 400),
        (BufferRail, 2400, 1300),
        (BufferHydraulic, 2300, 900),
    ];

    #[test]
    fn costs_and_volumes() {
        let mut wrong = vec![];
        for (kind, near, far) in COSTS {
            for (lod, most) in [(Lod::Near, near), (Lod::Mid, far)] {
                let made = mesh(kind, lod);
                println!("{kind:?} {lod:?} {:.3?} {}", made.bounds(), made.triangles());
                if made.triangles() > most || form::volume(&made) <= 0. {
                    wrong.push(format!("{kind:?} {lod:?} {} of {most}, {}", made.triangles(), form::volume(&made)));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
        assert_eq!(COSTS.map(|c| c.0), Trackside::ALL);
    }
    /// The first thing a train meets is the pad, exactly at the origin.
    #[test]
    fn buffers_meet_the_train_with_their_pads() {
        for kind in [BufferConcrete, BufferHydraulic] {
            for lod in [Lod::Near, Lod::Mid] {
                let [low, high] = mesh(kind, lod).bounds();
                let front = if kind == BufferHydraulic { 0.10 } else { BUFFER_FACE };
                assert!(high[2] <= front + 1e-6 && low[2] < -1., "{kind:?} {high:?}");
            }
        }
        // The bent rails start flush with the running rails ahead of the pads.
        let [_, high] = mesh(BufferRail, Lod::Near).bounds();
        assert!((high[2] - 0.75).abs() < 0.01, "{high:?}");
    }
    /// Nothing of the machine rises over the rail head or enters the wheels'
    /// way, and its case is clear of the rail.
    #[test]
    fn point_machine_stays_below_the_rail() {
        let [_, high] = mesh(PointMachine, Lod::Near).bounds();
        assert!(high[1] <= 0.012, "{high:?}");
        assert!(high[0] < 1.95);
    }
    /// `track.rs` puts the post 0.23 m below the rail, and the deck of a viaduct
    /// lies at 0.41 m.
    #[test]
    fn speed_post_stands_in_the_bed() {
        for lod in [Lod::Near, Lod::Mid] {
            let [low, _] = mesh(SpeedPost, lod).bounds();
            assert!(low[1] - 0.23 < -0.41, "{low:?}");
        }
    }
    #[test]
    fn repeated_units_meet_and_share_draws() {
        let fixture = batch();
        let b = Batch::new(&fixture.course, &fixture.kit, "trackside");
        for i in 0..4 {
            model(&b, v3(i as f64 * TROUGH, 0., 0.), 0., Lod::Near, Trough);
        }
        let draws = b.finish().draws;
        assert!(draws.iter().all(|d| d.instances.len() == 4));
        let [low, high] = mesh(Trough, Lod::Near).bounds();
        assert!((high[0] - low[0] - TROUGH).abs() < 0.02);
    }
    #[test]
    fn plates_return_a_place_for_lettering() {
        let b = batch();
        for kind in Trackside::ALL {
            let placed = model(&b, v3(1., 2., 3.), 0.7, Lod::Near, kind);
            let lettered = matches!(kind, CurvePost | SpeedPost | BufferConcrete | BufferRail | BufferHydraulic);
            assert_eq!(placed.face.is_some(), lettered, "{kind:?}");
        }
    }
}
