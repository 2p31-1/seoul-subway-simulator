//! Smooth steel throws the headlamps back at the driver: a flat part that looks along
//! the track goes white from 12 m to 60 m off. Paint, zinc and rust do not. The tests
//! of the models beside the track ask here.
use super::board_kr::Board;
use super::form::{Form, METAL, Made};
use super::lineside_kr::Lineside;
use super::mast_kr::Mast;
use super::platform::{StopMarker, stop_marker};
use super::speaker_kr::Speaker;
use super::stop_sign_kr::StopSign;
use super::track_gear_kr::Gear;
use super::trackside_kr::Trackside;
use super::verge_kr::Verge;
use super::yard_kr::Yard;
use super::*;
use crate::material::Surfaces;
use crate::model::{Draw, Shape};
use crate::scene::storefronts::testing::batch;

/// Narrower or smaller flat parts are left alone, such as the ends of rods.
const WIDE: f64 = 0.04;
const AREA: f64 = 0.002;
/// The headlamps do not light a mast above this.
const HIGH: f64 = 6.;
/// What really shines, the size of its largest flat part, and why.
const KEPT: [(&str, [f64; 2], &str); 3] = [
    ("hydrant", [0.75, 1.63], "a stainless case, as on the walls of the stations"),
    ("platform end", [0.065, 0.165], "stainless handles of the doors"),
    ("BufferHydraulic", [0.145, 0.145], "the ends of the chromed rams, inside the cylinder and the plate"),
];

type P = [f64; 3];
fn dot(a: P, b: P) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: P, b: P) -> P {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn sub(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn unit(a: P) -> P {
    let l = dot(a, a).sqrt();
    a.map(|v| v / l)
}

/// Triangles of one plane that touch each other.
struct Part {
    normal: P,
    points: Vec<P>,
    area: f64,
}
impl Part {
    fn meets(&self, other: &Self) -> bool {
        let near = |p: &P| other.points.iter().any(|q| dot(sub(*p, *q), sub(*p, *q)) < 1e-8_f64);
        dot(self.normal, other.normal) > 0.9999_f64 && self.points.iter().any(near)
    }
    /// Width and height. A bar that lies askew is as wide as its area says.
    fn size(&self) -> [f64; 2] {
        let across = if self.normal[1].abs() > 0.9_f64 { [1_f64, 0_f64, 0_f64] } else { unit(cross([0_f64, 1_f64, 0_f64], self.normal)) };
        let extent = |axis: P| {
            let along = || self.points.iter().map(|p| dot(*p, axis));
            along().fold(f64::MIN, f64::max) - along().fold(f64::MAX, f64::min)
        };
        let (w, h) = (extent(across), extent(cross(self.normal, across)));
        let thin = 1.3_f64 * self.area / w.max(h);
        if w < h { [w.min(thin), h] } else { [w, h.min(thin)] }
    }
}
/// The parts of a shape that are shaded flat. A round or bent one has normals of its own
/// at every corner.
fn flat_parts(shape: &Geometry, place: Matrix4) -> Vec<Part> {
    let order: Vec<usize> =
        if shape.indices.is_empty() { (0..shape.vertices.len()).collect() } else { shape.indices.iter().map(|i| *i as usize).collect() };
    let mut parts: Vec<Part> = vec![];
    for t in order.chunks_exact(3) {
        let corners = [t[0], t[1], t[2]].map(|i| &shape.vertices[i]);
        let [a, b, c] = corners.map(|v| v.position.map(f64::from));
        let own = cross(sub(b, a), sub(c, a));
        if dot(own, own) < 1e-18_f64 || corners.iter().any(|v| dot(unit(own), v.normal.map(f64::from)) < 0.9945_f64) {
            continue;
        }
        let points = corners.map(|v| {
            let p = *v.p().apply_matrix4(place);
            [p.x, p.y, p.z]
        });
        let normal = cross(sub(points[1], points[0]), sub(points[2], points[0]));
        let twice = dot(normal, normal).sqrt();
        if twice < 1e-9_f64 {
            continue;
        }
        let mut whole = Part { normal: unit(normal), points: points.to_vec(), area: twice / 2_f64 };
        let (joined, others): (Vec<Part>, Vec<Part>) = parts.into_iter().partition(|p| p.meets(&whole));
        for p in joined {
            whole.points.extend(p.points);
            whole.area += p.area;
        }
        parts = others;
        parts.push(whole);
    }
    parts
}
fn shines(kit: &Surfaces, key: Mat) -> bool {
    if [Mat::STEEL, Mat::CHROME, METAL].contains(&key) {
        return true;
    }
    kit.has(key) && {
        let m = kit.material(key);
        m.metalness > 0.5_f64 && m.roughness < 0.45_f64
    }
}
/// The sizes of the upright flat parts that shine. With the direction of the track only
/// those that look along it, else all of them up to `HIGH`.
fn mirrors(draws: &[Draw], kit: &Surfaces, track: Option<[f64; 2]>) -> Vec<[f64; 2]> {
    let mut out = vec![];
    for draw in draws.iter().filter(|d| shines(kit, d.material)) {
        let Shape::Standard(shape) = &draw.shape else { continue };
        let alone = draw.instances.is_empty().then(Matrix4::new);
        for place in draw.instances.iter().map(|i| i.matrix()).chain(alone) {
            for part in flat_parts(shape, place) {
                let [x, y, z] = part.normal;
                let seen = match track {
                    Some([dx, dz]) => (x * dx + z * dz).abs() > 0.5_f64,
                    None => part.points.iter().any(|p| p[1] < HIGH),
                };
                let size = part.size();
                if y.abs() <= 0.5_f64 && seen && size[0].min(size[1]) > WIDE - 1e-4_f64 && part.area > AREA {
                    out.push(size);
                }
            }
        }
    }
    out
}
/// Fails if a flat part of these draws is a mirror and not in `KEPT`.
pub(crate) fn dull(name: &str, draws: &[Draw], kit: &Surfaces, track: Option<[f64; 2]>) {
    let kept = |size: &[f64; 2]| KEPT.iter().any(|k| k.0 == name && size[0] <= k.1[0] && size[1] <= k.1[1]);
    let wrong: Vec<_> = mirrors(draws, kit, track).into_iter().filter(|size| !kept(size)).collect();
    assert!(wrong.is_empty(), "{name}: flat parts that throw the headlamps back, in metres: {wrong:.3?}");
}
/// `dull` for a model by itself, whichever way it is turned.
pub(crate) fn dull_model(name: &str, made: &Made) {
    let b = batch();
    let kit = b.kit.clone();
    made.put(&b, v3(0_f64, 0_f64, 0_f64), 0_f64);
    dull(name, &b.finish().draws, &kit, None);
}

/// The check sees a sheet and a box, and lets rods, thin bars and paint pass.
#[test]
fn a_sheet_of_steel_is_a_mirror() {
    let found = |draw: &dyn Fn(&mut Form)| {
        let (b, mut f) = (batch(), Form::default());
        let kit = b.kit.clone();
        draw(&mut f);
        f.done().put(&b, v3(3_f64, 0_f64, 2_f64), 0.4_f64);
        mirrors(&b.finish().draws, &kit, None).len()
    };
    let at = [0_f64, 1_f64, 0_f64];
    assert_eq!(found(&|f| f.block(METAL, 0xb9bcba, at, [0.3_f64, 0.3_f64, 0.004_f64], 0_f64)), 2_usize);
    assert_eq!(found(&|f| f.block(METAL, 0xb9bcba, at, [0.05_f64, 0.05_f64, 0.05_f64], 0_f64)), 4_usize);
    assert_eq!(found(&|f| f.block(METAL, 0xb9bcba, at, [0.3_f64, 0.03_f64, 0.03_f64], 0_f64)), 0_usize);
    assert_eq!(found(&|f| f.rod(METAL, 0xb9bcba, at, [0_f64, 3_f64, 0_f64], 0.06_f64, 12)), 0_usize);
    assert_eq!(found(&|f| f.block(form::MATTE, 0xb9bcba, at, [0.3_f64, 0.3_f64, 0.004_f64], 0_f64)), 0_usize);
    let b = batch();
    let (kit, f) = (b.kit.clone(), b.frame(100_f64));
    b.box_(Mat::STEEL, 100_f64, 2_f64, 1_f64, 0.05_f64, 1_f64, 0.06_f64, 0xb4b9bb);
    assert_eq!(mirrors(&b.finish().draws, &kit, Some([f.dx, f.dz])).len(), 2_usize);
}
#[test]
fn models_beside_the_track_are_no_mirrors() {
    use super::speaker_kr::{BEIGE, BLACK, GREY};
    for lod in [Lod::Near, Lod::Mid] {
        Trackside::ALL.into_iter().for_each(|kind| dull_model(&format!("{kind:?}"), &trackside_kr::mesh(kind, lod)));
        Lineside::ALL.into_iter().for_each(|kind| dull_model(&format!("{kind:?}"), &lineside_kr::mesh(kind, lod)));
        StopSign::ALL.into_iter().for_each(|kind| dull_model(&format!("{kind:?}"), &stop_sign_kr::mesh(kind, lod)));
        Verge::ALL.into_iter().for_each(|kind| dull_model(&format!("{kind:?}"), &verge_kr::mesh(kind, lod)));
        Yard::ALL.into_iter().for_each(|kind| dull_model(&format!("{kind:?}"), &yard_kr::mesh(kind, lod)));
        for kind in [Board::WireEndWall, Board::WireEndRoof, Board::Bands, Board::End] {
            dull_model(&format!("{kind:?}"), &board_kr::mesh(kind, lod));
        }
        for kind in [Speaker::Case(BLACK), Speaker::Case(GREY), Speaker::Case(BEIGE), Speaker::Tall, Speaker::Horn] {
            dull_model(&format!("{kind:?}"), &speaker_kr::mesh(kind, lod));
        }
        for kind in [Mast::Portal, Mast::Single] {
            dull_model(&format!("{kind:?}"), &mast_kr::mesh(kind, lod));
        }
        let b = batch();
        let kit = b.kit.clone();
        stop_marker(&b, v3(0_f64, 0_f64, 0_f64), 0_f64, 1_u32, lod, 10_u8, StopMarker::Disc);
        dull("stop disc", &b.finish().draws, &kit, None);
    }
    Gear::ALL.into_iter().for_each(|kind| dull_model(&format!("{kind:?}"), &track_gear_kr::mesh(kind)));
}
