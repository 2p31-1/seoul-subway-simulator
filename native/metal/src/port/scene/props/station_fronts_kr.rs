//! Street-facing parts of elevated and ground-level stations, measured in metres.
//! The caller replaces the corresponding section of the shared wall. These
//! models do not select sites or draw signs. The wall datum is the bottom
//! centre of its main face. Local +Z looks out from the building into the street.
use super::{Batch, Euler, Frame, Lod, Mat, Matrix4, Order, Quaternion, UNITS, Vector3, v3};

pub mod balgok;
pub mod beomgol;
pub mod bopyeong;
pub mod buramsan;
pub mod chodang;
pub mod city_hall_uijeongbu;
pub mod city_hall_yongin;
pub mod dongbaek;
pub mod dongjak;
pub mod dongo;
pub mod donong;
pub mod dunjeon;
pub mod eocheon;
pub mod eojeong;
pub mod eoryong;
pub mod eungbong;
pub mod galmae;
pub mod gimnyangjang;
pub mod gonjiam;
pub mod heungseon;
pub mod hogupo;
pub mod jiseok;
pub mod jukjeon;
pub mod jungnang;
pub mod myeongji;
pub mod namchuncheon;
pub mod nowon;
pub mod saemal;
pub mod samga;
pub mod sanggye;
pub mod sareung;
pub mod sari;
pub mod songdo;
pub mod songsan;
pub mod tapseok;
pub mod uijeongbu;
pub mod uijeongbu_jungang;
pub mod wanggil;
pub mod yangpyeong;
pub mod yongin_market;

/// A rectangular section following a diagonal or a chord in the wall plane.
/// The local Z axis stays normal to the wall, even on a rotated building.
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

/// Opaque reflection for a dark window backed by a solid wall. Openings
/// through to a concourse use separate panes in the individual station.
fn glazing(f: &Frame<'_>, [x, y, z]: [f64; 3], [w, h]: [f64; 2], [cols, rows]: [usize; 2], [glass, metal]: [u32; 2], lod: Lod) {
    debug_assert!(cols > 0 && rows > 0 && w > 0. && h > 0.);
    let bar = 0.072_f64.min(w / cols as f64 * 0.2).min(h / rows as f64 * 0.2);
    f.face(x, y, z, w, h, glass);
    for i in 1..cols {
        f.face(x + w * (i as f64 / cols as f64 - 0.5), y, z + 0.022, bar, h, metal);
    }
    for i in 1..rows {
        f.face(x, y + h * (i as f64 / rows as f64 - 0.5), z + 0.012, w, bar, metal);
    }
    if lod == Lod::Near {
        for s in [-0.5, 0.5] {
            f.face(x + s * (w - bar), y, z + 0.022, bar, h, metal);
            f.face(x, y + s * (h - bar), z + 0.012, w, bar, metal);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Shape;
    type Front = fn(&Batch, Vector3, f64, Lod);

    const FRONTS: [(&str, Front); 40] = [
        ("Kc/K115", eungbong::front),
        ("Kc/K119", jungnang::front),
        ("Kc/K124", donong::front),
        ("Kc/K135", yangpyeong::front),
        ("Kf/P123", galmae::front),
        ("Kf/P126", sareung::front),
        ("Kf/P139", namchuncheon::front),
        ("Kh/K415", gonjiam::front),
        ("K4/409", buramsan::front),
        ("K4/410", sanggye::front),
        ("Kd/K233", jukjeon::front),
        ("Kd/K248", eocheon::front),
        ("Kd/K250", sari::front),
        ("Kd/K263", hogupo::front),
        ("Kj/U114", city_hall_uijeongbu::front),
        ("Kd/K267", songdo::front),
        ("Kj/U110", balgok::front),
        ("Kj/U112", beomgol::front),
        ("Kj/U113", uijeongbu::front),
        ("Kj/U115", heungseon::front),
        ("Kj/U117", uijeongbu_jungang::front),
        ("Kj/U118", dongo::front),
        ("Kj/U123", eoryong::front),
        ("Kj/U124", songsan::front),
        ("Kk/Y112", jiseok::front),
        ("Kk/Y113", eojeong::front),
        ("Kk/Y114", dongbaek::front),
        ("Kk/Y115", chodang::front),
        ("Kk/Y117", city_hall_yongin::front),
        ("Kk/Y118", myeongji::front),
        ("Kk/Y119", gimnyangjang::front),
        ("Kk/Y122", bopyeong::front),
        ("Kb/I202", wanggil::front),
        ("Kk/Y116", samga::front),
        ("Kk/Y120", yongin_market::front),
        ("K4/411", nowon::front),
        ("K4/431", dongjak::front),
        ("Kk/Y123", dunjeon::front),
        ("Kj/U119", saemal::front),
        ("Kj/U125", tapseok::front),
    ];

    fn measure(fixture: &Batch, draw: Front, p: Vector3, yaw: f64, lod: Lod) -> (usize, [f64; 6]) {
        let b = Batch::new(&fixture.course, &fixture.kit, "station front");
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
        (triangles, bounds)
    }

    #[test]
    fn station_fronts_keep_shape_at_both_distances() {
        let fixture = crate::scene::storefronts::testing::batch();
        let mut keys = std::collections::HashSet::new();
        for (name, draw) in FRONTS {
            assert!(keys.insert(name));
            let mut near = usize::MAX;
            for (lod, budget) in [(Lod::Near, 1600), (Lod::Mid, 800)] {
                let (n, base) = measure(&fixture, draw, v3(0., 0., 0.), 0., lod);
                let (m, rotated) = measure(&fixture, draw, v3(-276., 21., 133.), -1.23, lod);
                assert_eq!(n, m, "{name} {lod:?}");
                assert!(n > 12 && n <= budget && n <= near, "{name} {lod:?} {n}");
                near = n;
                for axis in 0..3 {
                    let size = -base[axis + 3] - base[axis];
                    assert!(size > 0.01 && size < 200., "{name} {lod:?} {axis} {size}");
                }
                for (a, b) in base.into_iter().zip(rotated) {
                    assert!((a - b).abs() < 0.001, "{name} {lod:?} {a} {b}");
                }
            }
        }
    }

    #[test]
    fn framing_stays_within_the_glass() {
        let fixture = crate::scene::storefronts::testing::batch();
        let sample: Front =
            |b, p, yaw, lod| glazing(&Frame::new(b, p, yaw), [0., 2., 0.], [3., 4.], [3, 2], [0x405767, 0xcdd7d5], lod);
        for (lod, expected) in [(Lod::Near, 16), (Lod::Mid, 8)] {
            let (n, bounds) = measure(&fixture, sample, v3(0., 0., 0.), 0., lod);
            assert_eq!(n, expected);
            for (a, b) in bounds.into_iter().zip([-1.5, 0., 0., -1.5, -4., -0.022]) {
                assert!((a - b).abs() < 1e-5);
            }
        }
    }
}
