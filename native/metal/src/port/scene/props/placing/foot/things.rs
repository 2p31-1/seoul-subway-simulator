//! Things of shops and markets that stand on the ground: a folding sign frame,
//! plastic stools, handcarts and air-filled pillars. Sizes are estimates from
//! photographs. The signs bear bars for the lines of writing and no letters.
use super::*;
use crate::geom::{Geometry, Has, Quaternion, Vertex, color, rgb};
use crate::scene::korean_stalls::COUNTERS;
use crate::scene::props::form::{Form, GLOSSY, MATTE, METAL, Made};
use crate::scene::props::street_kr::mesh_of;
use crate::scene::street_finish::{LED, lamp_pool};
use std::sync::{Arc, LazyLock};

/// Frame, panel and ink.
const BOARDS: [(&str, [u32; 3]); 4] = [
    // #17562.
    ("street board red", [0xd9991f, 0xb8372c, 0xe9dfc8]),
    // #13724.
    ("street board yellow", [0xd9991f, 0xe9e7df, 0xb3302b]),
    // #3260, #17515.
    ("street board white", [0xe6e4dd, 0xefede7, 0xbf3f3a]),
    // #3277.
    ("street board black", [0x26292c, 0x1d1f22, 0xd6d4cc]),
];
/// #27744, and #3408 with the red legs.
const STOOLS: [(&str, u32); 2] = [("blue stool", 0x2b62a5), ("red stool", 0xa8322e)];
/// From the middle to each stool.
const APART: f64 = 0.26;

/// One leaf, drawn upright from its feet with the front at z = 0 and laid
/// against the other. 0.54 × 1.0 m.
fn leaf(f: &mut Form, near: bool, [frame, panel, ink]: [u32; 3]) {
    let (s, c) = (0.26, 0.9656);
    let edge = if near { 0.004 } else { 0. };
    f.moved(
        |[x, y, z]| [x, 0.006 + y * c + z * s, 0.28 - y * s + z * c],
        |f| {
            for x in [-0.25, 0.25] {
                f.block(GLOSSY, frame, [x, 0.5, -0.0125], [0.035, 1., 0.025], edge);
            }
            if near {
                for y in [0.1, 0.975] {
                    f.block(GLOSSY, frame, [0., y, -0.0125], [0.47, 0.045, 0.022], edge);
                }
            }
            f.block(GLOSSY, panel, [0., 0.57, -0.0135], [0.47, 0.77, 0.015], 0.);
            // A heading, a picture and lines too short to be read.
            let marks =
                [(0.87, 0.36, 0.06), (0.71, 0.32, 0.16), (0.55, 0.38, 0.03), (0.47, 0.3, 0.03), (0.39, 0.36, 0.03), (0.31, 0.24, 0.03)];
            for (y, w, h) in marks.into_iter().take(if near { 6 } else { 2 }) {
                let (x, low, high) = (w / 2., y - h / 2., y + h / 2.);
                f.quad(GLOSSY, ink, [[-x, low, -0.002], [x, low, -0.002], [x, high, -0.002], [-x, high, -0.002]]);
            }
        },
    );
}
fn board_of(variant: usize, lod: Lod) -> Arc<Made> {
    let (name, tints) = BOARDS[variant];
    mesh_of(name, lod, |f, near| {
        leaf(f, near, tints);
        f.at([0.; 3], js::PI, |f| leaf(f, near, tints));
        if near {
            for x in [-0.25, 0.25] {
                f.rod(GLOSSY, tints[0], [x, 0.45, -0.15], [x, 0.45, 0.15], 0.005, 5);
            }
        }
    })
}
/// The two faces look along +Z and -Z.
pub(super) fn board(b: &Batch, p: Vector3, yaw: f64, seed: u32, lod: Lod) -> Vector3 {
    board_of((seed >> 5) as usize % BOARDS.len(), lod).put(b, p, yaw);
    v3(0.54, 0.98, 0.56)
}

/// 0.31 m wide at the seat, 0.45 m high, the legs spread.
fn stool(f: &mut Form, near: bool, tint: u32) {
    f.tapered(GLOSSY, tint, [0., 0.43, 0.], [0.31, 0.04, 0.31], [0.29, 0.29], if near { 0.012 } else { 0. });
    for (x, z) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
        f.rod(GLOSSY, tint, [x * 0.165, 0.004, z * 0.165], [x * 0.125, 0.415, z * 0.125], 0.02, if near { 8 } else { 4 });
    }
    if near {
        for i in 0..4 {
            f.at([0.; 3], f64::from(i) * js::PI / 2., |f| {
                f.block(GLOSSY, tint, [0., 0.385, 0.132], [0.24, 0.06, 0.018], 0.);
                f.block(GLOSSY, tint, [0., 0.14, 0.152], [0.28, 0.035, 0.018], 0.);
            });
        }
    }
}
fn stool_of(variant: usize, lod: Lod) -> Arc<Made> {
    let (name, tint) = STOOLS[variant];
    mesh_of(name, lod, |f, near| stool(f, near, tint))
}
/// Up to 0.2 rad either way.
fn turn(seed: u32) -> f64 {
    f64::from(seed % 5) * 0.1 - 0.2
}
pub(super) fn stools(b: &Batch, p: Vector3, yaw: f64, seed: u32, lod: Lod) -> Vector3 {
    let f = Frame::new(b, p, yaw);
    for (x, bits) in [(-APART, seed >> 5), (APART, seed >> 6)] {
        stool_of(bits as usize % STOOLS.len(), lod).put(b, f.at(x, 0., 0.), yaw + turn(bits));
    }
    v3(0.96, 0.45, 0.44)
}

#[derive(Clone, Copy, PartialEq)]
enum Cart {
    /// Two spoked wheels and a railed bed, at rest on its handles.
    Barrow,
    Truck,
}
const CARTS: [Cart; 2] = [Cart::Barrow, Cart::Truck];

/// 1.62 m long with the handles, the wheels 0.6 m high. The bed and the
/// spokes are as in #27668, the width of the bed is estimated.
fn barrow(f: &mut Form, near: bool) {
    const AXLE: f64 = 0.3;
    let (pipe, board, n) = (0x5b5f60, 0x9a7b56, if near { 6 } else { 3 });
    let (s, c) = js::sin_cos(0.32);
    // Drawn level about the axle.
    f.moved(
        |[x, y, z]| [x * c + y * s - 0.2, AXLE + y * c - x * s, z],
        |f| {
            f.block(MATTE, board, [0., 0.06, 0.], [1.2, 0.02, 0.62], 0.);
            for z in [-0.32, 0.32] {
                f.block(MATTE, board, [0., 0.2, z], [1.18, 0.26, 0.012], 0.);
                f.rod(METAL, pipe, [-0.6, 0.045, z], [1.05, 0.045, z], 0.014, n);
                f.rod(METAL, pipe, [-0.6, 0.45, z], [0.6, 0.45, z], 0.012, n);
                if near {
                    for x in [-0.6, 0., 0.6] {
                        f.rod(METAL, pipe, [x, 0.045, z], [x, 0.45, z], 0.012, n);
                    }
                }
            }
            for x in [-0.6, 0.6] {
                f.block(MATTE, board, [x, 0.2, 0.], [0.012, 0.26, 0.62], 0.);
                f.rod(METAL, pipe, [x, 0.45, -0.32], [x, 0.45, 0.32], 0.012, n);
            }
            f.rod(METAL, pipe, [1.05, 0.045, -0.32], [1.05, 0.045, 0.32], 0.014, n);
            if near {
                f.rod(METAL, pipe, [0., 0., -0.41], [0., 0., 0.41], 0.012, n);
            }
        },
    );
    let round = if near { 16 } else { 8 };
    for z in [-0.39, 0.39] {
        let on = |a: f64, r: f64| [js::cos(a) * r - 0.2, AXLE + js::sin(a) * r, z];
        let path: Vec<_> = (0..=round).map(|i| on(f64::from(i) / f64::from(round) * 2. * js::PI, 0.278)).collect();
        f.tube(MATTE, 0x232425, &path, [0.021; 2], if near { 5 } else { 3 });
        let spokes = if near { 8 } else { 2 };
        for i in 0..spokes {
            let a = f64::from(i) * js::PI / f64::from(spokes);
            f.rod(METAL, 0xa9adae, on(a, -0.265), on(a, 0.265), 0.003, 3);
        }
    }
}
/// 0.46 × 1.2 m, upright on its plate (#5527).
fn truck(f: &mut Form, near: bool) {
    let (blue, n) = (0x2a63ad, if near { 8 } else { 4 });
    for x in [-0.15, 0.15] {
        f.rod(GLOSSY, blue, [x, 0.03, -0.04], [x, 1.19, -0.04], 0.014, n);
        f.rod(MATTE, 0x262728, [x * 1.2, 0.11, -0.14], [x * 1.5, 0.11, -0.14], 0.11, if near { 18 } else { 8 });
        if near {
            f.rod(GLOSSY, blue, [x, 0.11, -0.14], [x, 0.4, -0.04], 0.01, 6);
            f.rod(METAL, 0xb4b8b9, [x * 1.47, 0.11, -0.14], [x * 1.51, 0.11, -0.14], 0.045, 10);
        }
    }
    for y in [0.3, 0.6, 0.9, 1.19] {
        f.rod(GLOSSY, blue, [-0.15, y, -0.04], [0.15, y, -0.04], 0.012, n);
    }
    f.rod(METAL, 0x8d9294, [-0.18, 0.11, -0.14], [0.18, 0.11, -0.14], 0.01, n);
    f.block(GLOSSY, blue, [0., 0.012, 0.07], [0.34, 0.012, 0.24], 0.);
}
fn cart_of(kind: Cart, lod: Lod) -> Arc<Made> {
    match kind {
        Cart::Barrow => mesh_of("street barrow", lod, barrow),
        Cart::Truck => mesh_of("street hand truck", lod, truck),
    }
}
pub(super) fn cart(b: &Batch, p: Vector3, yaw: f64, seed: u32, lod: Lod) -> Vector3 {
    cart_of(CARTS[(seed >> 5) as usize % CARTS.len()], lod).put(b, p, yaw);
    v3(1.66, 1.21, 0.84)
}

/// Cloth, marks, and whether these are discs rather than lines.
const PILLARS: [(&str, u32, u32, bool); 3] = [
    // #45912.
    ("air pillar yellow", 0xeed32a, 0xd2342b, true),
    ("air pillar pink", 0xe03a80, 0xf4ecd6, false),
    // #45916.
    ("air pillar white", 0xe9e7e1, 0x6d3f90, true),
];
/// The radius of the cloth.
const ROUND: f64 = 0.305;

/// From the drum to the top: radius and height.
const SKIN: [(f64, f64); 7] = [(0.24, 0.2), (0.295, 0.27), (ROUND, 0.5), (ROUND, 1.7), (0.285, 1.82), (0.2, 1.91), (0., 1.93)];
/// How far the glow and the marks lie before the cloth. The glow is behind the
/// marks, so these stay dark on it.
const GLOW: f64 = 0.008;
const MARKS: f64 = 0.015;
/// Its sides, near and further off.
fn sides(near: bool) -> usize {
    if near { 20 } else { 10 }
}

/// The light that comes through the cloth. The lamp is inside, so all of the
/// cloth is alike and the drum stays dark (#10381, #48667, #28814).
fn glow(near: bool) -> Arc<Geometry> {
    static BOTH: LazyLock<[Arc<Geometry>; 2]> = LazyLock::new(|| {
        [false, true].map(|near| {
            let n = sides(near);
            let mut g = Geometry { has: Has { normal: true, uv: true, ..Has::default() }, ..Geometry::default() };
            for (r, y) in SKIN {
                for i in 0..=n {
                    let (s, c) = js::sin_cos(i as f64 / n as f64 * js::PI * 2.);
                    let up = if y > 1.75 { GLOW } else { 0. };
                    // All of it takes the middle of the picture, where the light is even.
                    g.vertices.push(Vertex::at([s * (r + GLOW), y + up, c * (r + GLOW)], [0.5, 0.5]).with_normal([s, 0., c]));
                }
            }
            for (j, i) in (0..SKIN.len() - 1).flat_map(|j| (0..n).map(move |i| (j, i))) {
                let at = |j: usize, i: usize| (j * (n + 1) + i) as u32;
                let corners = [at(j, i), at(j, i + 1), at(j + 1, i + 1), at(j + 1, i)];
                g.indices.extend([0, 1, 2, 0, 2, 3].map(|k: usize| corners[k]));
            }
            Arc::new(g.bound())
        })
    });
    BOTH[near as usize].clone()
}

/// 0.61 m across and 1.93 m high, on the black drum of its fan.
fn column(f: &mut Form, near: bool, cloth: u32, ink: u32, discs: bool) {
    let n = sides(near);
    f.turned(MATTE, 0x242526, [0.; 3], &[(0.27, 0.), (0.285, 0.03), (0.285, 0.19), (0.24, 0.21)], n);
    f.turned(GLOSSY, cloth, [0.; 3], &SKIN, n);
    // A mark follows the cloth in upright strips. `high` is half its height
    // at a place from -1 to 1 across it.
    let strips = if near { 6 } else { 3 };
    let mut mark = |y: f64, wide: f64, high: &dyn Fn(f64) -> f64| {
        let at = |i: i32| f64::from(i) / f64::from(strips) * 2. - 1.;
        let on = |t: f64, up: f64| {
            let (s, c) = js::sin_cos(t * wide / ROUND);
            [s * (ROUND + MARKS), y + up, c * (ROUND + MARKS)]
        };
        for i in 0..strips {
            let (t, u) = (at(i), at(i + 1));
            let corners = [on(t, -high(t)), on(u, -high(u)), on(u, high(u)), on(t, high(t))];
            f.quad(GLOSSY, ink, corners);
            f.quad(GLOSSY, ink, corners.map(|[x, y, z]| [-x, y, -z]));
        }
    };
    if discs {
        for y in [0.72, 1.05, 1.38] {
            mark(y, 0.12, &|t| 0.12 * js::sqrt(js::max(0., 1. - t * t)));
        }
    } else {
        for (y, w) in [(0.8, 0.13), (1., 0.17), (1.2, 0.11), (1.42, 0.18)] {
            mark(y, w, &|_| 0.045);
        }
    }
    if near {
        for (y, w) in [(1.6, 0.17), (0.5, 0.15)] {
            mark(y, w, &|_| 0.022);
        }
    }
}
fn pillar_of(variant: usize, lod: Lod) -> Arc<Made> {
    let (name, cloth, ink, discs) = PILLARS[variant];
    mesh_of(name, lod, |f, near| column(f, near, cloth, ink, discs))
}
/// The marks look along +Z and -Z.
pub(super) fn pillar(b: &Batch, p: Vector3, yaw: f64, seed: u32, lod: Lod) -> Vector3 {
    let variant = (seed >> 5) as usize % PILLARS.len();
    pillar_of(variant, lod).put(b, p, yaw);
    // `street_lighting` shows both only after dark.
    if !WEB_LOOK && b.kit.has(COUNTERS) && b.kit.has(LED) {
        // A little over white where the cloth is white, est. The picture of this
        // light is warm, which the tint takes back.
        let cloth = color(PILLARS[variant].1);
        let tint = rgb(cloth.r * 2., cloth.g * 2.9, cloth.b * 5.8);
        b.solid(&glow(lod == Lod::Near), COUNTERS, p.x, p.y, p.z, 1., 1., 1., tint, yaw);
        // It falls on the pavement around too, 2.6 m across, est. (#10381).
        lamp_pool(b, v3(p.x, p.y + 0.06, p.z), Quaternion::default(), 2.6, 2.6);
    }
    v3(0.64, 1.94, 0.64)
}

#[cfg(test)]
mod tests {
    use super::super::super::listed;
    use super::*;
    use crate::scene::props::form::volume;
    use std::collections::BTreeSet;

    #[test]
    fn models_fit_the_room_they_ask_for() {
        for lod in [Lod::Near, Lod::Mid] {
            let most = if lod == Lod::Near { 900 } else { 250 };
            let check = |made: &Made| {
                assert!(made.triangles() <= most && volume(made) > 0., "{}", made.triangles());
                let [low, high] = made.bounds();
                assert!(low[1] > -0.01 && high[1] < 2., "{low:?} {high:?}");
                [0, 2].map(|i| js::max(-low[i], high[i]))
            };
            let ([long, deep], beside) = room(Left::Board);
            assert!(beside - long > 0.35);
            for i in 0..BOARDS.len() {
                let [x, z] = check(&board_of(i, lod));
                assert!(z < long && x < deep, "{x} {z}");
            }
            // A pillar turns with the street and is as deep as it is long.
            for (kind, all) in [
                (Left::Cart, CARTS.map(|c| cart_of(c, lod)).to_vec()),
                (Left::Pillar, (0..PILLARS.len()).map(|i| pillar_of(i, lod)).collect()),
            ] {
                let ([long, deep], beside) = room(kind);
                assert!(beside - long > 0.35);
                for made in &all {
                    let [x, z] = check(made);
                    assert!(x < long && z < deep, "{x} {z}");
                }
            }
            let ([long, deep], beside) = room(Left::Stools);
            assert!(beside - long > 0.35);
            for i in 0..STOOLS.len() {
                let [x, z] = check(&stool_of(i, lod));
                for seed in 0..5 {
                    let (s, c) = js::sin_cos(js::abs(turn(seed)));
                    assert!(APART + x * c + z * s < long && x * s + z * c < deep, "{x} {z}");
                }
            }
        }
    }

    /// The cloth shines after dark and only then. The light lies before the cloth
    /// and behind the marks.
    #[test]
    fn a_pillar_shines_through_its_cloth_after_dark() {
        use crate::scene::materials::LightMode;
        use crate::scene::street_finish::{road_light_material, street_lighting, street_materials};
        for (lod, i) in [Lod::Near, Lod::Mid].into_iter().flat_map(|lod| (0..PILLARS.len() as u32).map(move |i| (lod, i))) {
            let b = crate::scene::storefronts::testing::batch();
            street_materials(&b.kit);
            pillar(&b, v3(0., 5., 0.), 0.3, i << 5, lod);
            let kit = b.kit.clone();
            let draws = b.finish().draws;
            let pools = road_light_material(&kit);
            for key in [COUNTERS, pools] {
                let n: usize = draws.iter().filter(|d| d.material == key).map(|d| d.instances.len()).sum();
                assert_eq!(n, usize::from(!WEB_LOOK), "{i} {lod:?} {key:?}");
            }
            if WEB_LOOK {
                continue;
            }
            for (mode, lit) in [(LightMode::Day, false), (LightMode::Dusk, true), (LightMode::Night, true)] {
                street_lighting(&kit, mode, 0.);
                assert!([COUNTERS, pools].iter().all(|key| kit.material(*key).visible == lit));
            }
        }
        for near in [false, true] {
            let shape = glow(near);
            for t in shape.indices.chunks_exact(3) {
                let [a, b, c] = [t[0], t[1], t[2]].map(|i| shape.vertices[i as usize].p());
                // Every face looks away from the lamp, or it would not be drawn.
                let (mut out, mut other) = (b, c);
                out.sub(a).cross(*other.sub(a));
                assert!(out.x * (a.x + b.x + c.x) + out.z * (a.z + b.z + c.z) + out.y.max(0.) > 0., "{a:?} {b:?} {c:?}");
            }
            for v in shape.vertices.iter().map(|v| v.p()).filter(|v| v.y > 0.4 && v.y < 1.75) {
                let r = js::hypot(&[v.x, v.z]);
                assert!(r > ROUND + 0.004 && r < ROUND + MARKS - 0.004, "{r}");
            }
        }
    }

    /// Neither a cycle nor a scooter leaves its room by standing askew.
    #[test]
    fn parked_things_keep_their_room() {
        for (kind, model) in [(Left::Bicycle, None), (Left::Scooter, Some(Alley::Delivery))] {
            let ([long, deep], beside) = room(kind);
            assert!(beside - long > 0.35);
            for lod in [Lod::Near, Lod::Mid] {
                for lean in [-LEAN, 0., LEAN] {
                    let b = crate::scene::storefronts::testing::batch();
                    let p = v3(0., 0., 0.);
                    match model {
                        Some(kind) => alley::model(&b, p, lean, 0, lod, kind),
                        None => super::super::model(&b, p, lean, 0, lod, Street::Cycle),
                    };
                    for d in &b.finish().draws {
                        let crate::model::Shape::Standard(shape) = &d.shape else { panic!() };
                        for q in d.instances.iter().flat_map(|i| shape.vertices.iter().map(move |v| *v.p().apply_matrix4(i.matrix()))) {
                            assert!(js::abs(q.z) < long && js::abs(q.x) < deep, "{lean} {:.3} {:.3}", q.x, q.z);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn stations_have_their_own_shares_and_the_others_keep_theirs() {
        let seeds: Vec<u32> = (0..4000).map(|i| seed(v3((i % 70) as f64 * 3.1, 0., (i / 70) as f64 * 2.7))).collect();
        let mut seen = BTreeSet::new();
        for (i, &(station, kind, share)) in OWN.iter().enumerate() {
            assert!(listed().any(|s| s.station == station), "{station}");
            assert!(seen.insert((station, kind as u32)), "{station} twice");
            // Those of the station that are drawn before it.
            let left: f64 = OWN[..i].iter().filter(|o| o.0 == station).map(|o| 1. - o.2).product();
            let got = seeds.iter().filter(|s| pick(station, **s) == Some(kind)).count() as f64 / seeds.len() as f64;
            assert!(js::abs(got - left * share) < 0.04, "{station}: {got} for {}", left * share);
        }
        for &s in &seeds {
            let common = LEFT.iter().enumerate().skip(1).find(|(i, (_, share))| chance(s, 14 + *i as u32, *share));
            assert!(pick("성수", s) == common.map(|(_, (kind, _))| *kind));
        }
    }
}
