//! Station details in local metres. The calling station owns the site, the
//! opening around the object and the choice of distance band. A track-relative
//! call uses b.coord(d, x, y) and b.frame(d).yaw + turn * b.layout_sign(d).
//! Local +Z faces the viewer and +X is the viewer's right.
use super::{Batch, Euler, Frame, Lod, Mat, Matrix4, Order, Quaternion, UNITS, Vector3, v3};

pub mod entry_a;
pub mod entry_b;
pub mod entry_c;
pub mod hall_a;
pub mod hall_b;
pub mod other;
pub mod platform_a;
pub mod platform_b;

/// Roofs of single street exits. `p` is the middle of the threshold and +Z of `yaw`
/// faces the street.
fn roof(station: &str, exit: &str) -> Option<fn(&Batch, Vector3, f64, Lod)> {
    match (station, exit) {
        ("정발산", "1") => Some(entry_a::grid_visor),
        ("화정", "4") => Some(entry_a::rolled_shoulder),
        ("대곡", "8") => Some(glazed_house),
        _ => None,
    }
}
pub fn has_roof(station: &str, exit: &str) -> bool {
    !crate::material::WEB_LOOK && roof(station, exit).is_some()
}
/// The low house of Daegok exit 8 behind its portal (43357, 43361). Its depth, the glass at
/// the sides and the flat roof are estimates.
fn glazed_house(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    entry_c::square_glass_portal(b, p, yaw, lod);
    let f = Frame::new(b, p, yaw);
    f.block(0., 3.02, -3.75, 6.72, 0.2, 7.3, 0xd0ceca);
    f.block(0., 1.5, -7.4, 6.72, 3., 0.16, 0xb9b8b4);
    for s in [-1., 1.] {
        f.block(s * 3.28, 0.2, -3.75, 0.14, 0.4, 7.3, 0xb4b1aa);
        let o = f.at(s * 3.28, 1.65, -3.75);
        b.block(Mat::GLASS, o.x, o.y, o.z, 0.04, 2.5, 7.3, 0x6f8488, yaw);
        for i in 0..5 {
            f.block(s * 3.28, 1.65, -0.2 - 1.78 * f64::from(i), 0.09, 2.5, 0.07, 0xc9cbca);
        }
    }
}
/// They are seen from far away, so they do not end with the reach of a detail.
pub fn exit_roof(b: &Batch, station: &str, exit: &str, p: Vector3, yaw: f64) {
    if let Some(build) = roof(station, exit) {
        build(b, p, yaw, Lod::Near);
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

    const GROUPS: [(&str, &[Sample]); 8] = [
        ("entry_a", entry_a::SAMPLES),
        ("entry_b", entry_b::SAMPLES),
        ("entry_c", entry_c::SAMPLES),
        ("hall_a", hall_a::SAMPLES),
        ("hall_b", hall_b::SAMPLES),
        ("platform_a", platform_a::SAMPLES),
        ("platform_b", platform_b::SAMPLES),
        ("other", other::SAMPLES),
    ];

    fn measure(fixture: &Batch, draw: Build, p: Vector3, yaw: f64, lod: Lod) -> (usize, [f64; 6]) {
        let b = Batch::new(&fixture.course, &fixture.kit, "station detail");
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
    fn all_details_fit_their_budgets_and_follow_the_anchor() {
        let fixture = crate::scene::storefronts::testing::batch();
        let mut names = std::collections::HashSet::new();
        for (group, samples) in GROUPS {
            for &(name, draw) in samples {
                assert!(!name.is_empty() && names.insert((group, name)), "{group}::{name}");
                let mut near = usize::MAX;
                for (lod, budget) in [(Lod::Near, 1600), (Lod::Mid, 800)] {
                    let (n, local) = measure(&fixture, draw, v3(0., 0., 0.), 0., lod);
                    assert!(n > 0 && n <= budget && n <= near, "{group}::{name} {lod:?} {n}");
                    near = n;
                    for axis in 0..3 {
                        let size = local[axis + 3] - local[axis];
                        assert!(size > 0.0009 && size < 200., "{group}::{name} {lod:?} {axis} {size}");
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
        assert!(!names.is_empty());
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

    /// Glass is already double sided. A second coincident pane darkens it
    /// even when its vertex order is reversed. Compare unordered triangles
    /// at the origin where rounding a coordinate to 10 microns is sufficient.
    #[test]
    fn transparent_faces_are_emitted_once() {
        let fixture = crate::scene::storefronts::testing::batch();
        for (group, samples) in GROUPS {
            for &(name, draw) in samples {
                for lod in [Lod::Near, Lod::Mid] {
                    let mut panes = std::collections::HashSet::new();
                    let b = Batch::new(&fixture.course, &fixture.kit, "station glass");
                    draw(&b, v3(0., 0., 0.), 0., lod);
                    for d in &b.finish().draws {
                        if d.material != Mat::GLASS {
                            continue;
                        }
                        let Shape::Standard(g) = &d.shape else { panic!("unexpected glass geometry") };
                        let count = if g.indices.is_empty() { g.vertices.len() } else { g.indices.len() };
                        for i in 0..d.instances.len().max(1) {
                            let m = d.instances.get(i).map_or_else(Matrix4::new, |ins| ins.matrix());
                            for j in (0..count).step_by(3) {
                                let mut tri = [j, j + 1, j + 2].map(|k| {
                                    let vertex = g.indices.get(k).map_or(k, |&v| v as usize);
                                    let p = *g.vertices[vertex].p().apply_matrix4(m);
                                    [p.x, p.y, p.z].map(|v| (v * 100000.).round() as i64)
                                });
                                tri.sort_unstable();
                                assert!(panes.insert(tri), "{group}::{name} {lod:?} {tri:?}");
                            }
                        }
                    }
                }
            }
        }
    }
}
