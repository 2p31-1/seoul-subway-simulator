//! Independent replacement parts for Bosan and Geumjeong. The station owns
//! the track, walking surfaces and the choice of what to replace. Do not call
//! a second time from an adjoining line or on top of an existing roof.
//!
//! All parts use metres, world yaw and local +Y up. The front is +Z and
//! +X points right as seen from the front. Reanchor short bays separately on
//! curves. Use one distance centre for the whole group, even on a curve.
pub use super::Lod;
use super::platform_korail::TextFace;
use super::{Batch, Euler, Frame, Mat, Matrix4, Order, Quaternion, UNITS, Vector3, v3};

pub mod bosan;
pub mod geumjeong;

/// Same station-scale transition as the large terminal shed at Jangam.
const DETAIL: f64 = 175.;

/// Convert a site [chainage, lateral offset, height above rail] and an
/// extra turn in radians exactly once, including the route's layout sign.
/// Resolve on the owning batch before entering the distance forms.
pub fn anchor(b: &Batch, [d, x, y]: [f64; 3], turn: f64) -> (Vector3, f64) {
    (b.coord(d, x, y), b.frame(d).yaw + turn * b.layout_sign(d))
}

/// Emit both bands. Draw only on the supplied inner batch. The simplified
/// silhouette stays visible up to the station's own streaming boundary.
pub fn near_and_mid(b: &Batch, center: Vector3, build: impl Fn(&Batch, Lod)) {
    b.in_forms(center, DETAIL, |part, plain| build(part, if plain { Lod::Mid } else { Lod::Near }));
}

/// Local centre on the finished backing, clear print size and additional
/// yaw. The station supplies its existing artwork separately.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NameFace {
    pub center: [f64; 3],
    pub size: [f64; 2],
    pub turn: f64,
}

impl NameFace {
    /// Includes the 12 mm mounting gap and the same extra clearance as
    /// Batch::grid_gap, evaluated here at the actual face's world position.
    pub fn plane(self, b: &Batch, p: Vector3, yaw: f64) -> TextFace {
        let [x, y, z] = self.center;
        let mount = Frame::new(b, p, yaw).at(x, y, z);
        let yaw = yaw + self.turn;
        let gap = if mount.x.abs().max(mount.z.abs()) >= 32768. { 0.027 } else { 0.012 };
        let center = Frame::new(b, mount, yaw).at(0., 0., gap);
        TextFace { center, yaw, width: self.size[0], height: self.size[1] }
    }

    /// For the Bosan entrance, pass labels.line1_entrance only when present
    /// and omit the old band. Roof and pole nameplates remain independent.
    pub fn paint(self, b: &Batch, p: Vector3, yaw: f64, key: Mat) {
        let face = self.plane(b, p, yaw);
        Frame::new(b, face.center, face.yaw).panel(key, 0., 0., 0., face.width, face.height, 0xffffff);
    }
}

/// A rectangular section following a chord in the local XY plane.
/// The local Z axis stays normal to that plane, even on a rotated building.
fn ribbon(f: &Frame<'_>, [x0, y0]: [f64; 2], [x1, y1]: [f64; 2], z: f64, thickness: f64, depth: f64, color: u32) {
    let (dx, dy) = (x1 - x0, y1 - y0);
    let length = dx.hypot(dy);
    if length < 1e-5 {
        return;
    }
    let center = f.at((x0 + x1) * 0.5, (y0 + y1) * 0.5, z);
    let q = *Quaternion::default().set_from_euler(Euler::ordered(0., f.yaw, dy.atan2(dx), Order::YXZ));
    let matrix = *Matrix4::new().compose(center, q, v3(length, thickness, depth));
    f.batch.add(&UNITS.unit_box, Mat::BASE, &matrix, color);
}

/// BASE is double-sided. Emit folded cladding and soffits only once.
fn sheet(f: &Frame<'_>, points: [[f64; 3]; 4], color: u32) {
    let [a, b, c, d] = points.map(|[x, y, z]| f.at(x, y, z));
    f.batch.quad(Mat::BASE, a, b, c, d, color, 2.);
}

#[cfg(test)]
type Build = fn(&Batch, Vector3, f64, Lod);
#[cfg(test)]
type Sample = (&'static str, Build);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Shape;

    const GROUPS: [(&str, &[Sample]); 2] = [("bosan", bosan::SAMPLES), ("geumjeong", geumjeong::SAMPLES)];

    fn measure(fixture: &Batch, draw: Build, p: Vector3, yaw: f64, lod: Lod) -> (usize, [f64; 6]) {
        let b = Batch::new(&fixture.course, &fixture.kit, "station structure");
        draw(&b, p, yaw, lod);
        let model = b.finish();
        assert!(model.signs.is_empty());
        let inverse = *Matrix4::new().make_rotation_y(-yaw);
        let mut bounds = [f64::INFINITY; 6];
        let mut triangles = 0;
        for d in &model.draws {
            let Shape::Standard(g) = &d.shape else { panic!("unexpected vehicle geometry") };
            let n = if g.indices.is_empty() { g.vertices.len() } else { g.indices.len() };
            assert_eq!(n % 3, 0);
            assert!(g.indices.iter().all(|&i| (i as usize) < g.vertices.len()));
            let copies = d.instances.len().max(1);
            triangles += n / 3 * copies;
            for i in 0..copies {
                let m = d.instances.get(i).map_or_else(Matrix4::new, |ins| ins.matrix());
                for vertex in &g.vertices {
                    assert!(vertex.normal.iter().chain(&vertex.uv).chain(&vertex.color).all(|v| v.is_finite()));
                    let q = *vertex.p().apply_matrix4(m);
                    let local = *v3(q.x - p.x, q.y - p.y, q.z - p.z).apply_matrix4(inverse);
                    for (axis, v) in [local.x, local.y, local.z].into_iter().enumerate() {
                        assert!(v.is_finite());
                        bounds[axis] = bounds[axis].min(v);
                        bounds[axis + 3] = bounds[axis + 3].min(-v);
                    }
                }
            }
        }
        for v in &mut bounds[3..] {
            *v = -*v;
        }
        (triangles, bounds)
    }

    #[test]
    fn all_structures_fit_their_budgets_and_follow_the_anchor() {
        let fixture = crate::scene::storefronts::testing::batch();
        let mut names = std::collections::HashSet::new();
        for (group, samples) in GROUPS {
            assert!(!samples.is_empty(), "{group}");
            for &(name, draw) in samples {
                assert!(!name.is_empty() && names.insert((group, name)), "{group}::{name}");
                let mut near = usize::MAX;
                for (lod, budget) in [(Lod::Near, 10000), (Lod::Mid, 4000)] {
                    let (n, local) = measure(&fixture, draw, v3(0., 0., 0.), 0., lod);
                    assert!(n > 0 && n <= budget && n <= near, "{group}::{name} {lod:?} {n}");
                    near = n;
                    for axis in 0..3 {
                        let size = local[axis + 3] - local[axis];
                        assert!(size > 0.0009 && size < 240., "{group}::{name} {lod:?} {axis} {size}");
                    }
                    // The angle of the first facet of a round tube can change
                    // with its direction. Allow for that and world-space f32.
                    for (p, yaw) in [(v3(-46., 17., 231.), -1.17), (v3(65001., -15., -32001.), 0.72)] {
                        let (m, shifted) = measure(&fixture, draw, p, yaw, lod);
                        assert_eq!(n, m, "{group}::{name} {lod:?}");
                        for (a, b) in local.into_iter().zip(shifted) {
                            assert!((a - b).abs() < 0.022, "{group}::{name} {lod:?} {a} {b}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn profiles_use_local_axes_and_single_sheets() {
        let fixture = crate::scene::storefronts::testing::batch();
        let sample: Build = |b, p, yaw, _| {
            let f = Frame::new(b, p, yaw);
            ribbon(&f, [-1., 0.], [2., 4.], 0.5, 0.2, 0.4, 0x506677);
            sheet(&f, [[-1., 0., 0.], [2., 0., 0.], [2., 3., 0.], [-1., 3., 0.]], 0xbbbdbe);
        };
        for yaw in [-1.27, 0., 0.69] {
            let (n, bounds) = measure(&fixture, sample, v3(0., 0., 0.), yaw, Lod::Near);
            assert_eq!(n, 14);
            for (a, b) in bounds.into_iter().zip([-1.08, -0.06, 0., 2.08, 4.06, 0.7]) {
                assert!((a - b).abs() < 1e-5, "{a} {b}");
            }
        }
    }

    #[test]
    fn route_anchor_matches_placement_in_either_direction() {
        let fixture = crate::scene::storefronts::testing::batch();
        for flip in [None, Some([400., 3.8])] {
            for (x, turn) in [(-8.5, -std::f64::consts::FRAC_PI_2), (7.5, std::f64::consts::FRAC_PI_2)] {
                let b = Batch::new(&fixture.course, &fixture.kit, "anchor").turned(flip);
                let (p, yaw) = anchor(&b, [370., x, 1.1], turn);
                // Compare the same local basis placed once by the station
                // and once by the modular structure, including both turns.
                b.place_r(&UNITS.unit_box, Mat::BASE, 370., x, 1.1, 4., 2., 5., 0xffffff, turn, 0., 0.);
                Frame::new(&b, p, yaw).block(0., 0., 0., 4., 2., 5., 0xffffff);
                let model = b.finish();
                assert_eq!(model.draws.len(), 1);
                let parts = &model.draws[0].instances;
                assert_eq!(parts.len(), 2);
                assert_eq!(parts[0].columns, parts[1].columns);
            }
        }
    }

    #[test]
    fn common_distance_switch_keeps_the_outer_structure() {
        let b = crate::scene::storefronts::testing::batch();
        let center = v3(5., 3., 2.);
        let mut counts = [0; 2];
        for x in [-2., 2.] {
            near_and_mid(&b, center, |part, lod| {
                let f = Frame::new(part, center, 0.);
                f.block(x, 1., 0., 0.4, 2., 0.4, 0x667788);
                if lod == Lod::Near {
                    f.block(x, 2.1, 0., 0.5, 0.2, 0.5, 0x556677);
                }
            });
        }
        for draw in b.finish().draws {
            let range = draw.range.expect("all parts belong to a distance band");
            assert_eq!(range.center, center);
            let mid = range.near == DETAIL;
            assert_eq!((range.near, range.far), if mid { (DETAIL, f64::INFINITY) } else { (0., DETAIL) });
            let Shape::Standard(g) = draw.shape else { panic!("unexpected vehicle geometry") };
            counts[usize::from(mid)] += g.triangles() * draw.instances.len().max(1);
        }
        assert_eq!(counts, [48, 24]);
    }

    #[test]
    fn entrance_artwork_is_one_outward_facing_plane() {
        let b = crate::scene::storefronts::testing::batch();
        let name = bosan::NAME_FACE;
        assert!((140. * name.size[0] - 1200. * name.size[1]).abs() < 1e-6);
        let paint: Build = |part, p, yaw, _| bosan::NAME_FACE.paint(part, p, yaw, Mat::BASE);
        for (p, yaw, z) in [
            (v3(0., 0., 0.), 0., 2.112),
            (v3(7., 1., 2.), -std::f64::consts::FRAC_PI_2, 2.112),
            (v3(0., -7., 65001.), std::f64::consts::PI, 2.127),
        ] {
            let face = name.plane(&b, p, yaw);
            assert_eq!(face.yaw, yaw);
            let expected = Frame::new(&b, p, yaw).at(0., 3.52, z);
            assert!((face.center.x - expected.x).abs() < 1e-8);
            assert!((face.center.y - expected.y).abs() < 1e-8);
            assert!((face.center.z - expected.z).abs() < 1e-8);
            let (triangles, bounds) = measure(&b, paint, p, yaw, Lod::Near);
            assert_eq!(triangles, 2);
            for (a, b) in bounds.into_iter().zip([-2.1, 3.275, z, 2.1, 3.765, z]) {
                assert!((a - b).abs() < 0.004, "{a} {b}");
            }
        }
    }
}
