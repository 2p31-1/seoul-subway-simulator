//! 경찰병원 351 문 위 한 등. 사진 5057의 은색 테와 흰 확산판, 18762·32077의
//! 통로등과 떨어진 두 등, 41442의 둥근 끝을 기준으로 치수를 추정했다.
//! 좌표는 Batch::place 기준이다. X는 폭, Z는 선로 방향, Y는 위를 향한다.
use super::{Detail, LENGTH, WIDTH};
use crate::geom::{Geometry, Vertex};
use crate::material::Mat;
use crate::scene::geometry::Batch;
use std::f64::consts::FRAC_PI_2;
use std::sync::{Arc, LazyLock};

const COOL: u32 = 0xe8f0ff;
const LENS: f64 = 0.018;
const LIP: f64 = 0.034;
const THICKNESS: f64 = 0.010;
const CENTRE: f64 = LENS - THICKNESS / 2.;
const APERTURE: f64 = WIDTH * 0.56;
const RADIUS: f64 = WIDTH * 0.13;
const CORE: f64 = LENGTH * 0.72 - 2. * RADIUS;

/// Only the straight part of the diffuser registers as a light for floor
/// reflections and passengers. Its two rounded ends share the same plane.
/// Called once on the parent batch, outside the distance selection.
pub(super) fn source(b: &Batch, d: f64, x: f64, h: f64) {
    b.box_(Mat::LAMP, d, x, h - CENTRE, APERTURE, THICKNESS, CORE, COOL);
}

type Point = [f64; 3];

/// An outline seen from below. Start at the right edge near +Z and
/// proceed in positive XZ winding, so a filled face points down.
fn outline(steps: usize, [dx, dz, r, drop]: [f64; 4]) -> Vec<Point> {
    let mut points = Vec::with_capacity(4 * (steps + 1));
    let (x, z) = (WIDTH * 0.5 - dx - r, LENGTH * 0.5 - dz - r);
    for (q, [a, b]) in [[x, z], [-x, z], [-x, -z], [x, -z]].into_iter().enumerate() {
        for i in 0..=steps {
            let (s, c) = (FRAC_PI_2 * (q * steps + i) as f64 / steps as f64).sin_cos();
            points.push([a + r * c, CENTRE - drop, b + r * s]);
        }
    }
    points
}

/// Keep the vertices of each change of slope separate. Within each
/// curved strip the triangles share normals up to the straight tangent.
fn fold(g: &mut Geometry, outer: &[Point], inner: &[Point]) {
    let start = g.vertices.len() as u32;
    let n = outer.len() as u32;
    for &p in outer.iter().chain(inner) {
        g.vertices.push(Vertex::at(p, [0.; 2]));
    }
    for i in 0..n {
        let (a, b) = (start + i, start + (i + 1) % n);
        g.indices.extend([a, b, b + n, a, b + n, a + n]);
    }
}

fn close(g: &mut Geometry, points: &[Point], up: bool) {
    let start = g.vertices.len() as u32;
    for &p in points {
        g.vertices.push(Vertex::at(p, [0.; 2]));
    }
    for j in 1..points.len() as u32 - 1 {
        let i = start + j;
        g.indices.extend(if up {
            [start, i + 1, i]
        } else {
            [start, i, i + 1]
        });
    }
}

// Inset in X and Z, corner radius, distance below the ceiling. Neither
// the lip nor the diffuser runs to a semicircle at the short ends.
const RINGS: [[f64; 4]; 8] = [
    [0., 0., 0.085, 0.001],
    [0., 0., 0.085, 0.014],
    [0.004, 0.004, 0.081, 0.021],
    [0.012, 0.012, 0.073, LIP],
    [0.029, 0.030, 0.058, LIP],
    [0.033, 0.034, 0.054, 0.030],
    [0.042, 0.047, 0.045, 0.030],
    [
        (WIDTH - APERTURE) / 2.,
        (LENGTH - CORE) / 2. - RADIUS,
        RADIUS,
        LENS,
    ],
];

struct Parts {
    // Batch::place uses instance colours. Reuse each finish across all
    // lamps in a batch, including the two separated bands of dark trim.
    rim: Vec<(Arc<Geometry>, Mat, u32)>,
    ends: Arc<Geometry>,
}

fn build(detail: Detail) -> Parts {
    // The flat dark shoulder, polished bevel, brushed rim, recessed
    // gasket and the reflector taper to the same opening in all views.
    const SILVER: usize = 0;
    const POLISHED: usize = 1;
    const SEAL: usize = 2;
    let (n, layers): (usize, &[(usize, usize)]) = match detail {
        Detail::Near => (
            5,
            &[
                (1, SEAL),
                (2, SILVER),
                (3, POLISHED),
                (4, SILVER),
                (5, SILVER),
                (6, SEAL),
                (7, POLISHED),
            ],
        ),
        Detail::Mid => (2, &[(3, SILVER), (4, POLISHED), (7, SILVER)]),
        Detail::Far => (1, &[(3, SILVER), (7, SILVER)]),
    };
    let mut trims: [Geometry; 3] = std::array::from_fn(|_| Geometry::default());
    let mut ring = outline(n, RINGS[0]);
    close(&mut trims[layers[0].1], &ring, true);
    for &(i, finish) in layers {
        let next = outline(n, RINGS[i]);
        fold(&mut trims[finish], &ring, &next);
        ring = next;
    }
    // Split on the two chords at ±CORE/2, so the light box and end
    // faces meet only along an edge. place() does not register new lamps.
    let mut ends = Geometry::default();
    for arc in ring.chunks_exact(2 * (n + 1)) {
        close(&mut ends, arc, false);
    }
    let mesh = |g: Geometry| Arc::new(g.compute_vertex_normals().bound());
    let finishes = [
        (Mat::STEEL, 0xbec5c8),
        (Mat::STEEL, 0xe1e6ed),
        (Mat::BASE, 0x39424b),
    ];
    let rim = trims
        .into_iter()
        .zip(finishes)
        .filter(|(g, _)| !g.indices.is_empty())
        .map(|(g, (mat, tint))| (mesh(g), mat, tint))
        .collect();
    Parts {
        rim,
        ends: mesh(ends),
    }
}

static NEAR: LazyLock<Parts> = LazyLock::new(|| build(Detail::Near));
static MID: LazyLock<Parts> = LazyLock::new(|| build(Detail::Mid));
static FAR: LazyLock<Parts> = LazyLock::new(|| build(Detail::Far));

/// Use the same centre and yaw as source(), even on the reverse track.
pub(super) fn draw(b: &Batch, d: f64, x: f64, h: f64, detail: Detail) {
    let parts = match detail {
        Detail::Near => &*NEAR,
        Detail::Mid => &*MID,
        Detail::Far => &*FAR,
    };
    for (g, mat, tint) in &parts.rim {
        b.place(g, *mat, d, x, h - CENTRE, 1., 1., 1., *tint);
    }
    b.place(&parts.ends, Mat::LAMP, d, x, h - CENTRE, 1., 1., 1., COOL);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::course::Frame;
    use crate::geom::v3;
    use crate::scene::geometry::{UNITS, coord};
    use crate::scene::storefronts::testing::batch;
    use std::f64::consts::PI;

    #[test]
    fn trim_is_closed_and_the_lens_has_no_overlapping_caps() {
        for (parts, count) in [(&*NEAR, 390), (&*MID, 102), (&*FAR, 54)] {
            let mut tris = UNITS.unit_box.triangles();
            let mut half = [0_f64; 2];
            let mut depths = [f64::INFINITY, 0_f64];
            let mut lens = CORE * APERTURE;
            let surfaces = parts
                .rim
                .iter()
                .map(|(g, _, _)| (g, false))
                .chain([(&parts.ends, true)]);
            for (g, end) in surfaces {
                assert!(g.has.normal && g.sphere.is_some());
                tris += g.triangles();
                for v in &g.vertices {
                    let p = v.p();
                    let drop = CENTRE - p.y;
                    half[0] = half[0].max(p.x.abs());
                    half[1] = half[1].max(p.z.abs());
                    depths[0] = depths[0].min(drop);
                    depths[1] = depths[1].max(drop);
                    assert!((v.n().length() - 1.).abs() < 1e-6);
                    if end {
                        assert!((drop - LENS).abs() < 1e-7);
                        assert!(
                            p.z.abs() >= CORE * 0.5 - 1e-7 && p.x.abs() <= APERTURE * 0.5 + 1e-7
                        );
                    }
                }
                for t in g.indices.chunks_exact(3) {
                    let [a, b, c] = [0, 1, 2].map(|i| g.vertices[t[i] as usize]);
                    let area = *b.p().sub(a.p()).cross(*c.p().sub(a.p()));
                    assert!(area.length() > 1e-6);
                    assert!([a, b, c].iter().all(|p| p.n().dot(area) > 0.));
                    if end {
                        assert!(area.y < 0.);
                        assert!(a.p().z * b.p().z > 0. && a.p().z * c.p().z > 0.);
                        lens -= area.y * 0.5;
                    } else if area.y > 1e-8 {
                        // Only the rear cover faces up.
                        assert!(
                            [a, b, c]
                                .iter()
                                .all(|p| (CENTRE - p.p().y - 0.001).abs() < 1e-7)
                        );
                    }
                }
            }
            assert_eq!(tris, count);
            assert!((2. * half[0] - WIDTH).abs() < 1e-7 && (2. * half[1] - LENGTH).abs() < 1e-7);
            assert!((depths[0] - 0.001).abs() < 1e-7 && (depths[1] - LIP).abs() < 1e-7);
            let ideal = APERTURE * (CORE + 2. * RADIUS) - (4. - PI) * RADIUS * RADIUS;
            assert!((lens / ideal - 1.).abs() < 0.021);
        }
    }

    #[test]
    fn both_tracks_keep_the_axis_and_only_one_light_source() {
        fn axis(yaw: f64) -> Frame {
            let (s, c) = yaw.sin_cos();
            Frame {
                x: 2.,
                y: 1.,
                z: -3.,
                dx: -s,
                dz: -c,
                yaw,
                ..Frame::default()
            }
        }
        for (d, x, detail, calls) in [
            (0., -2.22, Detail::Near, 5),
            (PI, 6.22, Detail::Mid, 4),
            (-0.81, -2.22, Detail::Far, 3),
        ] {
            let b = batch();
            b.lamps.replace(Some(Vec::new()));
            b.fittings.replace(Some(Vec::new()));
            let h = 4.45;
            b.on_axis(axis, || {
                source(&b, d, x, h);
                draw(&b, d, x, h, detail);
            });
            let lamps = b.lamps.take().unwrap();
            assert_eq!(lamps.len(), 1);
            assert_eq!(b.fittings.take().unwrap().len(), 1);
            assert!((lamps[0].y - h + LENS).abs() < 1e-8);
            assert_eq!((lamps[0].w, lamps[0].l), (APERTURE, CORE));
            let frame = axis(d);
            let centre = coord(&frame, x, h - CENTRE);
            let model = b.finish();
            assert_eq!(model.draws.len(), calls);
            for part in model.draws {
                assert_eq!(part.instances.len(), 1);
                let m = part.instances[0].matrix();
                let p = *v3(0., 0., 0.).apply_matrix4(m);
                assert!(p.distance_to(centre) < 1e-6);
                let long = *v3(0., 0., 1.).apply_matrix4(m).sub(p).normalize();
                assert!(long.distance_to(v3(-frame.dx, 0., -frame.dz)) < 1e-6);
                let side = *v3(1., 0., 0.).apply_matrix4(m).sub(p).normalize();
                assert!(side.distance_to(v3(-frame.dz, 0., frame.dx)) < 1e-6);
            }
        }
    }
}
