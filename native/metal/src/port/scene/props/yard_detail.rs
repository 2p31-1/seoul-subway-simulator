//! Depot fixture kit. All positions are world metres, yaw turns local +Z
//! toward +X. Bounds are full local spans, not radii. Near is 0..25 m and
//! Mid 25..=80 m, measured from the fixture, not from the whole shed.
//! Replace the corresponding coarse fixture in these bands. Keep the far
//! silhouette in the yard mesh. Nothing here chooses a depot or a track.
//! Sizes follow depots/hall.rs proportions where possible. Other dimensions
//! and surface details are estimates, not site measurements.

use super::*;
mod lighting;
mod machinery;
mod roof;
mod rooms;

pub use lighting::{light_tower, work_light};
pub use machinery::{disconnector, washer};
pub use roof::{roof_vent, skylight, weathering};
pub use rooms::annex;

type Point = [f64; 3];
const STEEL: u32 = 0x929b9d;
const TRIM: u32 = 0x525f61;

fn piece(f: &Frame, mesh: &Arc<Geometry>, [x, y, z]: Point, [w, h, d]: Point, [pitch, yaw, roll]: Point, paint: u32) {
    let rotation = *Quaternion::default().set_from_euler(Euler::ordered(pitch, f.yaw + yaw, roll, Order::YXZ));
    let m = *Matrix4::new().compose(f.at(x, y, z), rotation, v3(w, h, d));
    f.batch.add(mesh, Mat::BASE, &m, paint);
}

// Rotate the square cross section with the fixture even for vertical bars.
fn bar(f: &Frame, a: Point, b: Point, width: f64, color: u32) {
    let [x, y, z] = std::array::from_fn(|i| b[i] - a[i]);
    let mid = std::array::from_fn(|i| (a[i] + b[i]) * 0.5);
    let run = x.hypot(z);
    piece(
        f,
        &UNITS.unit_box,
        mid,
        [width, run.hypot(y), width],
        [run.atan2(y), x.atan2(z), 0.],
        color,
    );
}

#[cfg(test)]
pub(super) fn samples(test: &mut impl FnMut(&str, usize, &dyn Fn(&Batch, Vector3, f64, u32, Lod) -> Vector3)) {
    test("Yard-Vent", 600, &roof_vent);
    test("Yard-Skylight", 600, &|b, p, y, s, l| skylight(b, p, y, s, l, -0.06, 4., 2.2));
    test("Yard-Rust", 150, &|b, p, y, s, l| weathering(b, p, y, s, l, 0.06));
    test("Yard-Tower", 1500, &|b, p, y, s, l| light_tower(b, p, y, s, l, true));
    test("Yard-Light", 150, &|b, p, y, s, l| work_light(b, p, y, s, l, true));
    test("Yard-Washer", 1500, &washer);
    test("Yard-Isolator", 600, &|b, p, y, s, l| disconnector(b, p, y, s, l, false));
    test("Yard-IsolatorOpen", 600, &|b, p, y, s, l| disconnector(b, p, y, s, l, true));
    test("Yard-Annex", 1500, &annex);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Shape;
    use crate::scene::storefronts::testing::batch;

    #[test]
    fn parked_brushes_leave_a_door_width_in_both_bands() {
        for lod in [Lod::Near, Lod::Mid] {
            let b = batch();
            washer(&b, v3(0., 0., 0.), 0., 17, lod);
            let mut sides = [false; 2];
            for draw in b.finish().draws {
                let Shape::Standard(g) = &draw.shape else {
                    panic!("fixture geometry")
                };
                for item in &draw.instances {
                    let m = item.matrix();
                    let mut left = true;
                    let mut right = true;
                    for v in &g.vertices {
                        let x = v.p().apply_matrix4(m).x;
                        left &= x < -2.1;
                        right &= x > 2.1;
                    }
                    // Test whole instances: an arch across both sides would
                    // pass a test that considered only individual vertices.
                    assert!(left || right);
                    sides[0] |= left;
                    sides[1] |= right;
                }
            }
            assert_eq!(sides, [true, true]);
        }
    }

    #[test]
    fn roof_panels_follow_either_pitch_and_rust_flows_downhill() {
        for slope in [-0.3, 0., 0.3] {
            let b = batch();
            let p = v3(0., 0., 0.);
            skylight(&b, p, 0., 42, Lod::Near, slope, 4., 2.2);
            let mut ends = [false; 2];
            for draw in b.finish().draws {
                let Shape::Standard(g) = &draw.shape else {
                    panic!("fixture geometry")
                };
                for item in &draw.instances {
                    for v in &g.vertices {
                        let q = *v.p().apply_matrix4(item.matrix());
                        assert!((-0.01..0.13).contains(&(q.y - q.x * slope)));
                        ends[0] |= q.x < -1.9;
                        ends[1] |= q.x > 1.9;
                    }
                }
            }
            assert_eq!(ends, [true, true]);
            let b = batch();
            weathering(&b, p, 0., 42, Lod::Near, slope);
            let mut runoff = false;
            for draw in b.finish().draws {
                let Shape::Standard(g) = &draw.shape else {
                    panic!("fixture geometry")
                };
                for item in &draw.instances {
                    for v in &g.vertices {
                        let q = *v.p().apply_matrix4(item.matrix());
                        if q.x.abs() > 0.05 {
                            assert!(q.x * slope <= 0.);
                            assert!((0.006..0.02).contains(&(q.y - q.x * slope)));
                            runoff = true;
                        }
                    }
                }
            }
            assert!(runoff);
        }
    }

    #[test]
    fn lamps_only_use_emissive_lenses_when_requested() {
        for lit in [false, true] {
            let b = batch();
            light_tower(&b, v3(0., 0., 0.), 0., 17, Lod::Mid, lit);
            work_light(&b, v3(4., 3., 0.), 0., 17, Lod::Near, lit);
            let lenses: usize = b
                .finish()
                .draws
                .iter()
                .filter(|d| d.material == Mat::LAMP)
                .map(|d| d.instances.len())
                .sum();
            assert_eq!(lenses, if lit { 7 } else { 0 });
        }
    }
}
