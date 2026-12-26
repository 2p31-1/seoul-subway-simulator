//! Optional floor fan by the lift at Unseo. Photograph 412 shows a round
//! metal guard, dark paddles and a slim post. Four paddles, the mesh pitch,
//! swivel, motor and shape of the foot are estimates. The rotor is static.
use super::{Anchor, Detail, Fan};
use crate::geom::{Geometry, Matrix4, Vector3, v3};
use crate::material::Mat;
use crate::scene::geometry::{Batch, UNITS};
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, TAU};
use std::sync::{Arc, OnceLock};

type Point = [f64; 3];

// Local coordinates in guard diameters. +Z is the airflow. Keep the fine
// wires in model space, away from the large map coordinates at the airport.
#[derive(Default)]
struct Mesh {
    positions: Vec<f64>,
    indices: Vec<usize>,
}

impl Mesh {
    fn quad(&mut self, face: [Point; 4]) {
        let i = self.positions.len() / 3;
        self.positions.extend(face.into_iter().flatten());
        self.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
    }

    fn sheet(&mut self, face: [Point; 4]) {
        self.quad(face);
        self.quad([face[0], face[3], face[2], face[1]]);
    }

    fn finish(self) -> Arc<Geometry> {
        Arc::new(Geometry::from_lists(&self.indices, &self.positions, None, None, None).compute_vertex_normals().bound())
    }
}

fn polar((sin, cos): (f64, f64), radius: f64, across: f64, z: f64) -> Point {
    [radius * cos - across * sin, radius * sin + across * cos, z]
}

fn guard(detail: Detail) -> Arc<Geometry> {
    let mut m = Mesh::default();
    let (n, inner, wire) = match detail {
        Detail::Near => (32, 0.48, 0.0026),
        Detail::Mid => (16, 0.476, 0.005),
        Detail::Far => (12, 0.467, 0.008),
    };
    for i in 0..n {
        let dir = |k: f64| (TAU * k / n as f64).sin_cos();
        let (a, b) = (dir(i as f64), dir((i + 1) as f64));
        let band = |r, z, s, t| [polar(a, r, 0., z), polar(b, r, 0., z), polar(b, s, 0., t), polar(a, s, 0., t)];
        // Rolled edge with a return on each side.
        m.quad(band(0.5, -0.034, 0.5, 0.034));
        m.quad(band(0.5, 0.034, inner, 0.034));
        m.quad(band(inner, -0.034, 0.5, -0.034));
        if detail != Detail::Far {
            m.quad(band(inner, 0.034, inner, -0.034));
        } else if i % 3 != 0 {
            continue; // retain the four main stays
        }
        for sign in [-1., 1.] {
            let spoke = |angle, r, z: f64, s, t: f64| {
                [
                    polar(angle, r, -wire, sign * z),
                    polar(angle, s, -wire, sign * t),
                    polar(angle, s, wire, sign * t),
                    polar(angle, r, wire, sign * z),
                ]
            };
            if detail == Detail::Near {
                // Extra short spokes round the front edge, where full rays
                // would otherwise diverge. The rear basket is coarser.
                m.sheet(spoke(a, 0.061, 0.106, 0.265, 0.086));
                m.sheet(spoke(a, 0.265, 0.086, 0.484, 0.032));
                if sign > 0. {
                    m.sheet(spoke(dir(i as f64 + 0.5), 0.265, 0.086, 0.484, 0.032));
                    m.sheet(band(0.16 - wire, 0.0962, 0.16 + wire, 0.0962));
                }
                for (r, z) in [(0.265, 0.086), (0.391, 0.055)] {
                    m.sheet(band(r - wire, sign * z, r + wire, sign * z));
                }
            } else {
                m.sheet(spoke(a, 0.061, 0.106, 0.484, 0.032));
                if detail == Detail::Mid {
                    m.sheet(band(0.266, sign * 0.069, 0.276, sign * 0.069));
                }
            }
        }
    }
    m.finish()
}

// Radius, backwards sweep, half chord, axial rise from the chord centre.
// The tip is rounded and pitched more shallowly than the root.
const BLADE: [[f64; 4]; 6] = [
    [0.050, 0., 0.032, 0.019],
    [0.140, 0.010, 0.067, 0.034],
    [0.292, 0.004, 0.092, 0.034],
    [0.382, 0.026, 0.096, 0.026],
    [0.424, 0.037, 0.063, 0.016],
    [0.437, 0.046, 0.026, 0.009],
];

fn rotor(detail: Detail) -> Arc<Geometry> {
    let mut m = Mesh::default();
    let steps: &[usize] = match detail {
        Detail::Near => &[0, 1, 2, 3, 4, 5],
        Detail::Mid => &[0, 2, 3, 5],
        Detail::Far => &[0, 2, 5],
    };
    for i in 0..4 {
        let dir = (FRAC_PI_4 + i as f64 * FRAC_PI_2).sin_cos();
        let section = |k: usize| {
            let [r, t, w, pitch] = BLADE[k];
            let p = |side: f64, layer: f64| polar(dir, r, t + w * side, pitch * side + layer * 0.003);
            [p(-1., 1.), p(1., 1.), p(1., -1.), p(-1., -1.)]
        };
        for pair in steps.windows(2) {
            let (a, b) = (section(pair[0]), section(pair[1]));
            if detail == Detail::Near {
                for j in 0..4 {
                    let k = (j + 1) % 4;
                    m.quad([a[j], b[j], b[k], a[k]]);
                }
            } else {
                m.sheet([a[0], b[0], b[1], a[1]]);
            }
        }
        if detail == Detail::Near {
            m.quad(section(0));
            let [a, b, c, d] = section(5);
            m.quad([a, d, c, b]);
        }
    }
    m.finish()
}

struct Head {
    guard: Arc<Geometry>,
    rotor: Arc<Geometry>,
}

fn head(detail: Detail) -> &'static Head {
    let build = || Head { guard: guard(detail), rotor: rotor(detail) };
    static NEAR: OnceLock<Head> = OnceLock::new();
    static MID: OnceLock<Head> = OnceLock::new();
    static FAR: OnceLock<Head> = OnceLock::new();
    match detail {
        Detail::Near => &NEAR,
        Detail::Mid => &MID,
        Detail::Far => &FAR,
    }
    .get_or_init(build)
}

const ALLOY: u32 = 0x9da6ab;
const POST: u32 = 0x737f86;
const DARK: u32 = 0x303943;
const RUBBER: u32 = 0x23272c;

fn parts(spec: Fan, detail: Detail, mut emit: impl FnMut(&Arc<Geometry>, Matrix4, u32)) {
    let d = spec.diameter;
    let axis = spec.hub / d;
    let face = head(detail);
    let upright = Matrix4::new();
    let forward = *Matrix4::new().make_rotation_x(FRAC_PI_2);
    let mut add = |shape: &Arc<Geometry>, [x, y, z]: Point, dims: Point, mut rotation: Matrix4, tone| {
        let [w, h, l] = dims.map(|v| d * v);
        rotation.scale(v3(w, h, l)).set_position(d * x, d * y, d * z);
        emit(shape, rotation, tone);
    };
    add(&face.guard, [0., axis, 0.145], [1.; 3], upright, POST);
    add(&face.rotor, [0., axis, 0.145], [1.; 3], upright, 0x233345);
    let (tube, block) = (&UNITS.tube, &UNITS.unit_box);
    if detail == Detail::Far {
        add(tube, [0., axis, 0.053], [0.196, 0.412, 0.196], forward, DARK);
        add(block, [0., axis / 2., 0.], [0.056, axis - 0.060, 0.056], upright, ALLOY);
        add(block, [0., 0.037, 0.], [0.57, 0.074, 0.54], upright, DARK);
        return;
    }

    // Two runners carry the crossbar. The near version has individual
    // rubber pads. Contact remains at y=0 when changing detail.
    let near = detail == Detail::Near;
    for x in [-0.25, 0.25] {
        let bottom = if near { 0.024 } else { 0. };
        add(block, [x, (0.07 + bottom) / 2., 0.], [0.052, 0.07 - bottom, 0.59], upright, POST);
        if near {
            for z in [-0.26, 0.26] {
                add(block, [x, 0.015, z], [0.068, 0.03, 0.082], upright, RUBBER);
            }
        }
    }
    add(block, [0., 0.064, 0.], [0.54, 0.056, 0.09], upright, ALLOY);
    let high = axis - 0.104;
    add(tube, [0., (high + 0.07) / 2., 0.], [0.044, high - 0.07, 0.044], upright, ALLOY);
    add(tube, [0., axis, 0.251], [0.151, 0.026, 0.151], forward, DARK);
    if !near {
        add(tube, [0., axis, 0.037], [0.195, 0.346, 0.195], forward, DARK);
        add(block, [0., high, 0.], [0.135, 0.078, 0.072], upright, POST);
        return;
    }
    let joint = *Matrix4::new().make_rotation_z(FRAC_PI_2);
    add(tube, [0., high, 0.], [0.084, 0.148, 0.084], joint, DARK);
    add(tube, [0., 0.099, 0.], [0.108, 0.055, 0.108], upright, POST);
    add(tube, [0., 0.32 * high + 0.05, 0.], [0.056, 0.64 * high - 0.05, 0.056], upright, POST);
    add(tube, [0., 0.64 * high + 0.025, 0.], [0.07, 0.042, 0.07], upright, DARK);
    // Motor, short exposed shaft and blade boss. The logo-free front
    // button above is fixed to the basket, clear of the rotating boss.
    add(tube, [0., axis, -0.042], [0.20, 0.234, 0.20], forward, POST);
    add(tube, [0., axis, 0.082], [0.052, 0.046, 0.052], forward, ALLOY);
    add(tube, [0., axis, 0.145], [0.164, 0.116, 0.164], forward, DARK);
    for i in -2i32..=2 {
        add(block, [0., axis + i as f64 * 0.025, -0.16], [0.144 - 0.012 * i.abs() as f64, 0.009, 0.006], upright, RUBBER);
    }
}

// The track's lateral coordinate may be reflected. Build a right-handed
// horizontal frame from a single chord, rather than bending the guard or
// pitching the mast with the track.
fn pose(origin: Vector3, x: f64, z: f64) -> Option<Matrix4> {
    let span = x.hypot(z);
    if !span.is_finite() || span < 1e-8 || ![origin.x, origin.y, origin.z].into_iter().all(f64::is_finite) {
        return None;
    }
    let (x, z) = (x / span, z / span);
    Some(*Matrix4::new().make_basis(v3(z, 0., -x), v3(0., 1., 0.), v3(x, 0., z)).set_position(origin.x, origin.y, origin.z))
}

pub(super) fn draw(b: &Batch, anchor: Anchor, spec: Fan, detail: Detail) -> bool {
    let sample = |ahead| {
        let [d, x] = anchor.at(ahead, 0.);
        b.coord(d, x, anchor.floor)
    };
    let (p, q) = (sample(-0.25), sample(0.25));
    let Some(frame) = pose(sample(0.), q.x - p.x, q.z - p.z) else { return false };
    parts(spec, detail, |mesh, local, tint| b.add(mesh, Mat::STEEL, Matrix4::new().multiply_matrices(frame, local), tint));
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    const VIEWS: [Detail; 3] = [Detail::Near, Detail::Mid, Detail::Far];

    #[test]
    fn bearings_keep_the_mast_vertical_and_the_blades_right_handed() {
        let foot = v3(-38000., 3.75, 5560.);
        for (x, z) in [(1., 0.), (-1., 0.), (0., -1.), (0.3, 0.4)] {
            let m = pose(foot, x, z).unwrap();
            let [_, up, air] = m.extract_basis();
            assert!(up.distance_to(v3(0., 1., 0.)) < 1e-8);
            assert!(air.distance_to(*v3(x, 0., z).normalize()) < 1e-8);
            assert!((m.determinant_affine() - 1.).abs() < 1e-8);
            assert!(v3(0., 0., 0.).apply_matrix4(m).distance_to(foot) < 1e-8);
        }
        assert!(pose(foot, 0., 0.).is_none() && pose(foot, f64::NAN, 0.).is_none());
    }

    #[test]
    fn pitched_tips_clear_the_cage_at_each_detail() {
        for detail in VIEWS {
            let Head { guard, rotor } = head(detail);
            for mesh in [guard, rotor] {
                assert!(mesh.vertices.iter().all(|p| (p.n().length() - 1.).abs() < 1e-5));
            }
            for v in &rotor.vertices {
                let p = v.p();
                let r = p.x.hypot(p.y);
                assert!(r < 0.444 && p.z.abs() < 0.038);
                // Inner envelope of the radial wires from boss to rim.
                assert!(p.z.abs() + 0.01 < 0.106 - (r - 0.061) * 0.074 / 0.423);
            }
            for v in &guard.vertices {
                let p = v.p();
                assert!(p.x.hypot(p.y) <= 0.500001 && p.z.abs() <= 0.107);
            }
        }
    }

    #[test]
    fn foot_stays_on_floor_and_all_vertices_fit_the_bay() {
        for (diameter, hub) in [(0.50, 0.70), (0.86, 0.98), (1., 0.70), (1., 1.45)] {
            for detail in VIEWS {
                let mut bottom = f64::INFINITY;
                let mut top = f64::NEG_INFINITY;
                parts(Fan { diameter, hub }, detail, |g, m, _| {
                    assert!(m.determinant_affine() > 0.);
                    for vertex in &g.vertices {
                        let p = *vertex.p().apply_matrix4(m);
                        bottom = bottom.min(p.y);
                        top = top.max(p.y);
                        assert!(p.x.abs() <= diameter * 0.500001 && p.z.abs() <= diameter * 0.36);
                        assert!(p.x.hypot(p.z) < 0.62 * diameter);
                    }
                });
                assert!(bottom.abs() < 1e-6 && (top - hub - diameter * 0.5).abs() < 1e-6);
            }
        }
    }

    #[test]
    fn shared_meshes_and_detail_cost() {
        for (detail, expected) in VIEWS.into_iter().zip([2216, 600, 200]) {
            let view = head(detail);
            assert!(Arc::ptr_eq(&view.guard, &head(detail).guard) && Arc::ptr_eq(&view.rotor, &head(detail).rotor));
            let mut triangles = 0;
            parts(Fan { diameter: 0.86, hub: 0.98 }, detail, |g, _, _| triangles += g.triangles());
            assert_eq!(triangles, expected);
        }
    }
}
