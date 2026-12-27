//! Things of the pavement that several stations have and `street_kr` lacks:
//! posts without yellow, a steel hoop against cars, pots and a bus shelter.
//! Drawn after photographs. Metres. Sizes were scaled from doors, steps and
//! paving in the pictures, so they are estimates. Every board is left blank.
//! p is on the ground and +Z is the front.
use super::form::{Form, GLOSSY, LENS, MATTE, METAL, Made, P};
use super::square_kr::FOOT;
use super::street_kr::{self, Street, mesh_of};
use super::*;
use crate::geom::{Has, Vertex, color, rgb};
use crate::material::WEB_LOOK;
use crate::scene::clipped_leaves::LEAVES;
use crate::scene::flora::{Shrub, pose};
use crate::scene::korean_stalls::COUNTERS;
use crate::scene::street_finish::{LED, lamp_pool};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum More {
    /// A dark post with three pale bands under its top.
    Ringed,
    /// A dark post without any colour.
    Dark,
    /// A steel hoop with a white board between its legs.
    Hoop,
    /// A round pot with a clipped shrub.
    Pot,
    /// A wide dark tub with low plants, which are gone in winter.
    Tub,
    /// The red box for letters of `street_kr`, without its lettering.
    Letters,
    /// A bus shelter with an arched roof, a town map and two boards that are lit
    /// after dark.
    Shelter,
}
use More::*;

impl More {
    pub const ALL: [Self; 7] = [Ringed, Dark, Hoop, Pot, Tub, Letters, Shelter];
    /// Half the width and half the depth on the ground.
    pub fn half(self) -> [f64; 2] {
        match self {
            Ringed | Dark => [0.09, 0.09],
            Hoop => [0.56, 0.05],
            Pot => [0.56, 0.56],
            Tub => [0.52, 0.52],
            Letters => [0.24, 0.27],
            Shelter => [1.62, 0.76],
        }
    }
    pub fn draw(self, b: &Batch, p: Vector3, yaw: f64, seed: u32, lod: Lod) {
        // No two pots turn the same side to the front.
        let turned = yaw + f64::from(seed % 16) * js::PI / 8.;
        match self {
            Pot => {
                mesh(self, lod).put(b, p, turned);
                Shrub::Mound.over(b, &pose(p, turned, [1.; 3]), [0., 0.5, 0.], 0., [0.98, 1.06, 0.98], 1., lod != Lod::Near);
            }
            Tub => {
                mesh(self, lod).put(b, p, yaw);
                plants(lod).clad(b, p, turned, if b.kit.has(LEAVES) { LEAVES } else { MATTE });
                Shrub::Azalea.over(b, &pose(p, turned, [1.; 3]), [0., 0.44, 0.], 0., [0.92, 0.34, 0.92], 1.05, lod != Lod::Near);
            }
            Shelter => {
                mesh(self, lod).lit(b, p, yaw, TUBE);
                below(lod).sheltered(b, p, yaw, 0xffffff);
                if b.kit.has(LED) {
                    let turn = *Quaternion::default().set_from_axis_angle(v3(0., 1., 0.), yaw);
                    lamp_pool(b, v3(p.x, p.y + 0.08, p.z), turn, 5., 4.);
                }
                let f = Frame::new(b, p, yaw);
                // `street_lighting` shows it only after dark.
                if !WEB_LOOK && b.kit.has(COUNTERS) && b.kit.has(LED) {
                    for ([x, y, z], [w, h], tint) in FACES {
                        let (q, c) = (f.at(x, y, z + THIN / 2. + GLOW), color(tint));
                        // A little over white where the face is white, est. The picture of
                        // this light is warm, which the tint takes back.
                        b.solid(&glow(), COUNTERS, q.x, q.y, q.z, w, h, 1., rgb(c.r * 2., c.g * 2.9, c.b * 5.8), yaw);
                    }
                }
                for (x, z, w, d) in [(0., -0.62, 2.8, 0.012), (1.45, -0.25, 0.012, 0.66)] {
                    let q = f.at(x, 1.2, z);
                    b.block(Mat::GLASS, q.x, q.y, q.z, w, 1.8, d, 0xb8d1cf, yaw);
                }
            }
            _ => mesh(self, lod).put(b, p, yaw),
        }
    }
}

/// The white tube under the roof of the shelter.
const TUBE: u32 = 0xe9eff0;
/// The pale faces of its boards: middle, width and height, and colour. The left
/// board has one, the red one on the right two.
const FACES: [(P, [f64; 2], u32); 3] = [
    ([-1.05, 1.14, 0.162], [0.66, 1.56], 0xa9c3d3),
    ([1.12, 0.94, 0.336], [0.64, 1.1], 0xdfe5e6),
    ([1.12, 1.77, 0.336], [0.64, 0.42], 0x7f9a93),
];
/// How thick a face is, and how far before it its glow lies.
const THIN: f64 = 0.012;
const GLOW: f64 = 0.008;
/// The light that comes through a face, all of it alike (#24171, #14603). One
/// metre square, to the front.
fn glow() -> Arc<Geometry> {
    static PANE: LazyLock<Arc<Geometry>> = LazyLock::new(|| {
        let mut g = Geometry { has: Has { normal: true, uv: true, ..Has::default() }, ..Geometry::default() };
        for [x, y] in [[-0.5, -0.5], [0.5, -0.5], [0.5, 0.5], [-0.5, 0.5]] {
            // The middle of the picture, where the light is even.
            g.vertices.push(Vertex::at([x, y, 0.], [0.5, 0.5]).with_normal([0., 0., 1.]));
        }
        g.indices.extend([0, 1, 2, 0, 2, 3]);
        Arc::new(g.bound())
    });
    PANE.clone()
}

pub fn mesh(more: More, lod: Lod) -> Arc<Made> {
    match more {
        Ringed => mesh_of("ringed post", lod, |f, near| post(f, near, true)),
        Dark => mesh_of("dark post", lod, |f, near| post(f, near, false)),
        Hoop => mesh_of("hoop against cars", lod, hoop),
        Pot => mesh_of("pot with a clipped shrub", lod, pot),
        Tub => mesh_of("wide dark tub", lod, tub),
        Letters => street_kr::mesh(Street::PostBox, lod),
        Shelter => mesh_of("blank bus shelter", lod, shelter),
    }
}
/// The bench and the boards below the roof of `Shelter`, for the finishes that stay dry.
pub fn below(lod: Lod) -> Arc<Made> {
    mesh_of("bench and boards of a shelter", lod, furniture)
}
/// What grows in a tub.
pub fn plants(lod: Lod) -> Arc<Made> {
    mesh_of("low plants of a tub", lod, low_plants)
}

/// 0.9 m high and 0.12 m across, est. Pale bands: #20764, #4719, #24739. None,
/// but two grooves: #20831.
fn post(f: &mut Form, near: bool, pale: bool) {
    let sides = if near { 20 } else { 8 };
    let (r, tint) = (0.06, if pale { 0x363b41 } else { 0x2b2725 });
    let side = [(r, -FOOT), (r, 0.87), (0.054, 0.888), (0.03, 0.898), (0., 0.9)];
    f.turned(MATTE, tint, [0.; 3], &side, sides);
    let mut band = |finish, tint, y: f64, high: f64| {
        let side = [(r - 0.002, 0.), (r + 0.002, 0.002), (r + 0.002, high - 0.002), (r - 0.002, high)];
        f.turned(finish, tint, [0., y, 0.], &side, sides);
    };
    if pale {
        for y in [0.70, 0.76, 0.82] {
            band(GLOSSY, 0xd6d8d2, y, 0.036);
        }
    } else if near {
        for y in [0.76, 0.81] {
            band(MATTE, 0x171514, y, 0.012);
        }
    }
}

/// 1.1 m wide and 0.8 m high, est. (#28607).
fn hoop(f: &mut Form, near: bool) {
    let (steel, half, high, bend) = (0xc3c7c8, 0.52, 0.77, 0.13);
    let steps = if near { 4 } else { 2 };
    let sides = if near { 10 } else { 5 };
    let mut path = vec![[-half, -FOOT, 0.]];
    for x in [-1., 1.] {
        for i in 0..=steps {
            // Up into the bend on the left, down out of it on the right.
            let k = f64::from(i) / f64::from(steps);
            let (s, c) = js::sin_cos(js::PI / 2. * if x < 0. { k } else { 1. - k });
            path.push([x * (half - bend + bend * c), high - bend + bend * s, 0.]);
        }
    }
    path.push([half, -FOOT, 0.]);
    f.tube(METAL, steel, &path, [0.028; 2], sides);
    for x in [-half, half] {
        for (y, tint) in [(0.34, 0xe9b52c), (0.55, 0xc23b33)] {
            f.rod(GLOSSY, tint, [x, y, 0.], [x, y + 0.05, 0.], 0.031, sides);
        }
    }
    f.block(GLOSSY, 0xe4e6e2, [0., 0.47, 0.], [2. * half - 0.05, 0.14, 0.014], 0.);
}

/// 1 m across and 1.6 m high with its shrub, est. (#28408).
fn pot(f: &mut Form, near: bool) {
    let shell = [(0.3, -FOOT), (0.3, 0.04), (0.37, 0.1), (0.46, 0.34), (0.5, 0.52), (0.5, 0.56), (0.45, 0.56), (0.45, 0.5)];
    f.turned(MATTE, 0x353230, [0.; 3], &shell, if near { 18 } else { 9 });
    let shrub = [(0.14, 0.48), (0.38, 0.64), (0.49, 0.9), (0.47, 1.2), (0.3, 1.45), (0., 1.55)];
    f.turned(MATTE, 0x34502b, [0.; 3], &shrub, if near { 12 } else { 7 });
    for i in 0..if near { 40 } else { 0 } {
        // Tufts break the outline. A spiral spreads them evenly.
        let t = (f64::from(i) + 0.5) / 20. - 1.;
        let (s, c) = js::sin_cos(f64::from(i) * 2.4);
        let r = 0.47 * js::sqrt(1. - t * t);
        let tint = [0x46663a, 0x2f4826, 0x52733f][i as usize % 3];
        f.turned(MATTE, tint, [r * s, 1.04 + 0.45 * t, r * c], &[(0.06, 0.), (0.045, 0.05), (0., 0.11)], 4);
    }
}

/// 1 m across and 0.5 m high without the plants, est. (#19130).
fn tub(f: &mut Form, near: bool) {
    let sides = if near { 20 } else { 10 };
    let shell = [(0.36, -FOOT), (0.36, 0.), (0.45, 0.43), (0.5, 0.44), (0.5, 0.5), (0.46, 0.5), (0.45, 0.4)];
    f.turned(MATTE, 0x2e3b35, [0.; 3], &shell, sides);
    f.turned(MATTE, 0x4d4034, [0.; 3], &[(0.448, 0.4), (0.448, 0.43)], sides);
}
/// Their red is stronger than their blue, by which the shader of the leaves
/// tells what falls.
fn low_plants(f: &mut Form, near: bool) {
    let mound = [(0.3, 0.42), (0.35, 0.52), (0.2, 0.62), (0., 0.66)];
    f.turned(MATTE, 0x587a3b, [0.; 3], &mound, if near { 10 } else { 6 });
    for i in 0..if near { 18 } else { 0 } {
        let r = 0.38 * js::sqrt((f64::from(i) + 0.5) / 18.);
        let (s, c) = js::sin_cos(f64::from(i) * 2.4);
        let tint = [0x6b8746, 0x4f6d34, 0x7a9150][i as usize % 3];
        let high = 0.16 + 0.03 * f64::from(i % 4);
        f.turned(MATTE, tint, [r * s, 0.52, r * c], &[(0.06, 0.), (0.05, high * 0.5), (0., high)], 4);
    }
}

/// 3.2 m long, 1.5 m deep and 2.5 m high, est. (#42728). The panes are those
/// of `More::draw`.
fn shelter(f: &mut Form, near: bool) {
    let steel = 0x3b4045;
    // The roof falls a little to both ends.
    let ring = |x: f64| -> Vec<P> {
        let y = 2.44 - 0.06 * x * x;
        vec![[x, y, -0.74], [x, y + 0.05, -0.74], [x, y + 0.05, 0.74], [x, y, 0.74]]
    };
    let steps = if near { 8 } else { 4 };
    let rings: Vec<_> = (0..=steps).map(|i| ring((f64::from(i) / f64::from(steps) * 2. - 1.) * 1.6)).collect();
    f.loft(MATTE, steel, &rings, [true; 2]);
    for x in [-1.45, 0., 1.45] {
        let top = 2.46 - 0.06 * x * x;
        f.block(MATTE, steel, [x, (top - FOOT) / 2., -0.62], [0.09, top + FOOT, 0.09], 0.);
    }
    // A tube under the roof, as others have after dark (#24171, #26968).
    f.block(LENS, TUBE, [0., 2.355, 0.], [2., 0.03, 0.08], 0.);
}
fn furniture(f: &mut Form, near: bool) {
    let (steel, red, pale) = (0x3b4045, 0xb23a35, 0xdfe5e6);
    for y in [0.26, 2.14] {
        f.block(MATTE, steel, [0., y, -0.62], [2.9, 0.08, 0.06], 0.);
    }
    // A board on the left, a map on the panes and a board in red on the right.
    f.block(MATTE, steel, [-1.05, 1.05, 0.1], [0.8, 1.9, 0.12], 0.);
    f.block(GLOSSY, pale, [0.1, 1.45, -0.56], [0.9, 0.9, 0.024], 0.);
    f.block(MATTE, 0x7c4a33, [0.1, 0.78, -0.45], [1.1, 0.1, 0.24], 0.);
    f.block(GLOSSY, red, [1.12, 1.08, 0.3], [0.76, 1.96, 0.07], 0.);
    for (at, [w, h], tint) in FACES {
        f.block(GLOSSY, tint, at, [w, h, THIN], 0.);
    }
    // Feet of the boards.
    for (x, z) in [(-1.4, 0.1), (-0.7, 0.1), (0.8, 0.3), (1.44, 0.3)] {
        f.block(MATTE, steel, [x, (0.12 - FOOT) / 2., z], [0.06, 0.12 + FOOT, 0.06], 0.);
    }
    if near {
        // Fields of the map.
        for (x, y, z, w, h, tint) in
            [(-0.11, 1.6, 0., 0.38, 0.36, 0xb5d3a3), (0.29, 1.36, 0., 0.34, 0.5, 0xc6dcb2), (0.1, 1.45, 0.002, 0.8, 0.03, 0x86b4d0)]
        {
            f.block(GLOSSY, tint, [x, y, z - 0.547], [w, h, 0.01], 0.);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn costs_and_volumes() {
        for more in More::ALL {
            for (lod, most) in [(Lod::Near, 1200), (Lod::Mid, 300)] {
                let made = mesh(more, lod);
                println!("{more:?} {lod:?} {:.3?} {}", made.bounds(), made.triangles());
                assert!(made.triangles() <= most, "{more:?} {lod:?} {}", made.triangles());
                assert!(form::volume(&made) > 0., "{more:?} {lod:?}");
            }
        }
    }
    #[test]
    fn keeps_to_its_room() {
        for more in More::ALL {
            let [half, deep] = more.half();
            for lod in [Lod::Near, Lod::Mid] {
                let [low, high] = mesh(more, lod).bounds();
                assert!(low[0] >= -half && high[0] <= half && low[2] >= -deep && high[2] <= deep, "{more:?} {low:?} {high:?}");
                assert!(low[1] >= -FOOT - 1e-6 && low[1] <= 0. && (0.45..2.6).contains(&high[1]), "{more:?} {low:?} {high:?}");
            }
        }
    }
    /// The faces of both boards shine after dark and only then. The light lies
    /// before the faces and inside the room of the shelter.
    #[test]
    fn the_boards_of_a_shelter_shine_after_dark() {
        use crate::model::Shape;
        use crate::scene::materials::LightMode;
        use crate::scene::street_finish::{street_lighting, street_materials};
        for lod in [Lod::Near, Lod::Mid] {
            let b = crate::scene::storefronts::testing::batch();
            street_materials(&b.kit);
            Shelter.draw(&b, v3(0., 0., 0.), 0., 0, lod);
            let kit = b.kit.clone();
            let draws = b.finish().draws;
            let lit: Vec<_> = draws.iter().filter(|d| d.material == COUNTERS).collect();
            let panes = lit.iter().map(|d| d.instances.len()).sum::<usize>();
            assert_eq!(panes, if WEB_LOOK { 0 } else { FACES.len() }, "{lod:?}");
            if WEB_LOOK {
                continue;
            }
            for draw in lit {
                let Shape::Standard(shape) = &draw.shape else { panic!("a mesh of its own") };
                for m in draw.instances.iter().map(|i| i.matrix()) {
                    let at = |i: usize| *shape.vertices[i].p().apply_matrix4(m);
                    let (low, high) = (at(0), at(2));
                    let middle = [(low.x + high.x) / 2., (low.y + high.y) / 2.];
                    let face = FACES.iter().find(|([x, y, _], ..)| js::hypot(&[x - middle[0], y - middle[1]]) < 1e-3);
                    let ([_, _, z], [w, h], _) = face.unwrap();
                    assert!(js::abs(high.x - low.x - w) < 1e-3 && js::abs(high.y - low.y - h) < 1e-3, "{w} {h}");
                    assert!(low.z > z + THIN / 2. + 0.004 && low.z < Shelter.half()[1], "{}", low.z);
                }
            }
            for (mode, shown) in [(LightMode::Day, false), (LightMode::Dusk, true), (LightMode::Night, true)] {
                street_lighting(&kit, mode, 0.);
                assert_eq!(kit.material(COUNTERS).visible, shown);
            }
        }
    }
    /// The plants stand on the earth of the tub, inside its rim.
    #[test]
    fn plants_stay_in_the_tub() {
        for lod in [Lod::Near, Lod::Mid] {
            let [low, high] = plants(lod).bounds();
            assert!([0, 2].iter().all(|i| low[*i] > -0.46 && high[*i] < 0.46), "{low:?} {high:?}");
            assert!(low[1] < 0.43 && high[1] > 0.6 && high[1] < 0.85, "{low:?} {high:?}");
        }
    }
}
