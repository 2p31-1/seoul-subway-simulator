//! Route-S 4kj120, O2w-twbAeRQ, at the last two bends in Singil.
//! Match changes in direction, not elapsed time at constant speed. The
//! three support locations only identify which power tile owns the work.
//! The walk confirms the order and side of the road. Coordinates and
//! dimensions are estimates, checked against the local OSM road axes and
//! the Overture building outlines in the town survey, not surveyed doors.
use super::{Batch, Frame, Lod, Mat, Vector3, add_detail, cable, drum, masonry, unplaced};
use crate::geom::{CylinderGeometry, Geometry, v3};
use crate::js;
use crate::scene::verge::{VergeLand, verge_land};
use std::sync::{Arc, LazyLock};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Site {
    White,
    Brick,
    Upper,
    Sill,
    Steps,
}

impl Site {
    fn frame(self, b: &Batch, y: f64) -> Frame<'_> {
        // OSM alley through (-5186.9,5571.5) and (-5155.8,5586.8).
        // +Z faces the lane. The two freestanding boundaries sit north of
        // it. The other two sites require a wall at the given outline edge.
        let (x, z, yaw) = match self {
            Self::White => (-5189.56, 5566.78, -0.49),
            Self::Brick => (-5151.45, 5585.0, -0.458),
            // 549–555 s, first upper floor behind the white gate.
            Self::Upper => (-5188.74, 5566.78, -0.526),
            // 498–522 s, repeated near-grade windows on the left. 528 s
            // confirms the form, not the use or identity of this room.
            Self::Sill => (-5213.97, 5609.56, 0.895),
            // 624–630 s, outside steps on the left of the next alley.
            Self::Steps => (-5150.5, 5600.81, -2.017),
        };
        Frame::new(b, v3(x, y, z), yaw)
    }

    // Width of the host contact. For the window and stairs, find the
    // transition from occupied to exposed across the full attachment.
    fn needs_wall(self) -> Option<f64> {
        match self {
            Self::White | Self::Brick => None,
            Self::Upper => Some(1.11),
            Self::Sill => Some(0.85),
            Self::Steps => Some(0.69),
        }
    }

    fn base(self, b: &Batch, land: &VergeLand) -> Option<Vector3> {
        let ground = land.ground.as_ref()?;
        let roof = land.roof_at.as_ref()?;
        let mut f = self.frame(b, 0.);
        let y = ground(f.p.x, f.p.z);
        if !y.is_finite() {
            return None;
        }
        if let Some(half) = self.needs_wall() {
            // Match the actual wall, to within 20 mm. Reject a skewed
            // footprint or no host. Leave the alley clear in either case.
            let front = |x| {
                let occupied = |z| {
                    let q = f.at(x, 0., z);
                    roof(q.x, q.z) > y + if self == Self::Upper { 5.4 } else { 2.4 }
                };
                if !occupied(-0.36) || occupied(0.36) {
                    return None;
                }
                let (mut lo, mut hi) = (-0.36, 0.36);
                for _ in 0..8 {
                    let mid = (lo + hi) * 0.5;
                    if occupied(mid) {
                        lo = mid;
                    } else {
                        hi = mid;
                    }
                }
                Some(lo)
            };
            let edge = front(0.)?;
            for x in [-half, -0.5 * half, 0.5 * half, half] {
                if (front(x)? - edge).abs() > 0.018 {
                    return None;
                }
            }
            f.p = f.at(0., 0., edge - 0.019);
        }
        // Never borrow the elevation of a pole across the street. Check
        // both edges of each strip, including the return at the brick gate.
        let mut high = f64::NEG_INFINITY;
        let mut low = f64::INFINITY;
        let mut strip = |x0: f64, x1: f64, z0: f64, z1: f64, nx: i32, nz: i32| {
            for i in 0..=nx {
                for j in 0..=nz {
                    let q = f.at(
                        x0 + (x1 - x0) * f64::from(i) / f64::from(nx),
                        0.,
                        z0 + (z1 - z0) * f64::from(j) / f64::from(nz),
                    );
                    let h = ground(q.x, q.z);
                    if !h.is_finite()
                        || !(land.planting_clear)(q.x, q.z, 0.24)
                        || roof(q.x, q.z) != f64::NEG_INFINITY
                        || land.water.as_ref().is_some_and(|water| water(q.x, q.z))
                        || land.yard.as_ref().is_some_and(|yard| yard(q.x, q.z))
                        || land.street.as_ref().is_some_and(|street| street(q.x, q.z))
                    {
                        return false;
                    }
                    high = high.max(h);
                    low = low.min(h);
                }
            }
            true
        };
        let clear = match self {
            Self::White => strip(-1.91, 2.62, -0.18, 0.3, 14, 2),
            Self::Brick => strip(-0.17, 6.43, -0.39, 0.32, 21, 3) && strip(-0.3, 0.3, -3.87, -0.32, 2, 12),
            Self::Upper => strip(-1.11, 1.11, 0.05, 0.68, 7, 2),
            Self::Sill => strip(-0.86, 0.86, 0.05, 0.26, 6, 1),
            Self::Steps => strip(-0.68, 0.73, 0.05, 1.44, 5, 5),
        };
        if !clear || high - low > if self.needs_wall().is_some() { 0.055 } else { 0.24 } {
            return None;
        }
        f.p.y = high + if self == Self::Upper { 2.9 } else { 0. };
        Some(f.p)
    }

    fn build(self, f: &Frame<'_>, lod: Lod) {
        match self {
            Self::White => white(f, lod),
            Self::Brick => boundary(f, lod),
            Self::Upper => unplaced::balcony_shell(f, lod),
            Self::Sill => {
                unplaced::model(f.batch, f.p, f.yaw, 0, lod, unplaced::Study::Low);
                f.block(0., -0.032, 0.114, 1.653, 0.073, 0.221, 0x8e9089);
            }
            Self::Steps => {
                unplaced::steps(f, lod, true);
                f.block(-0.098, -0.038, 0.69, 1.13, 0.082, 1.38, 0x84817c);
            }
        }
    }
}

fn sites(x: f64, z: f64) -> &'static [Site] {
    match (x, z) {
        (-5198.5, 5570.5) => &[Site::White, Site::Upper],
        (-5162.6, 5587.7) => &[Site::Brick, Site::Steps],
        (-5206.9, 5599.6) => &[Site::Sill],
        _ => &[],
    }
}

pub(super) fn at_support(b: &Batch, p: Vector3) {
    let work = sites(p.x, p.z);
    if work.is_empty() {
        return;
    }
    let Some(land) = verge_land(&b.course) else { return };
    for &site in work {
        let Some(foot) = site.base(b, &land) else { continue };
        let yaw = site.frame(b, 0.).yaw;
        add_detail(b, foot, "Singil alley boundary", |b, lod| {
            site.build(&Frame::new(b, foot, yaw), lod);
        });
    }
}

// 546, 549, 552, 555, 558 s. White opening at the outside of the bend,
// square piers, two embossed leaves, then black rails and clipped shrubs.
pub(super) fn white(f: &Frame<'_>, lod: Lod) {
    static CROWN: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(CylinderGeometry(&[0.31, 0.5, 1., 8., 1.]).bound()));
    let ivory = 0xe3e0d9;
    let iron = 0x4b504d;
    for sign in [-1., 1.] {
        f.block(sign * 0.934, 0.528, 0., 0.163, 1.616, 0.21, ivory);
        f.block(sign * 0.426, 0.644, 0., 0.842, 1.154, 0.06, ivory);
        // Recesses between perforated sheets and the raised top rail.
        f.face(sign * 0.426, 0.531, 0.032, 0.715, 0.632, 0x858b7c);
        if lod == Lod::Near {
            f.block(sign * 0.934, 1.33, 0., 0.199, 0.047, 0.231, 0xd3d1c6);
            f.block(sign * 0.426, 0.925, 0.046, 0.814, 0.046, 0.033, ivory);
            for x in [0.248, 0.604] {
                for y in [0.37, 0.689] {
                    let u = sign * x;
                    cable(
                        f,
                        &[
                            [u - 0.169, y, 0.043],
                            [u, y + 0.163, 0.043],
                            [u + 0.169, y, 0.043],
                            [u, y - 0.163, 0.043],
                            [u - 0.169, y, 0.043],
                        ],
                        0.029,
                        ivory,
                    );
                }
            }
        }
    }
    f.block(0., -0.107, 0., 1.775, 0.307, 0.295, 0xbab6a9);
    f.block(-0.936, 1.055, 0.149, 0.236, 0.223, 0.12, 0x804437);
    if lod == Lod::Near {
        f.face(-0.936, 1.099, 0.211, 0.178, 0.019, iron);
        f.block(0.074, 0.89, 0.065, 0.028, 0.168, 0.048, iron);
    }
    for (start, end, count) in [(-1.883, -1.009, 2), (1.009, 2.593, 4)] {
        let mid = (start + end) * 0.5;
        f.block(mid, -0.062, 0., end - start, 0.424, 0.223, 0xb6b3a7);
        f.block(mid, 1.066, 0.044, end - start, 0.032, 0.038, iron);
        for i in 0..count {
            let x = start + (end - start) * (i as f64 + 0.5) / count as f64;
            let green = [0x465536, 0x596735, 0x434f2b][i % 3];
            if lod == Lod::Near {
                f.block(x, 0.566, 0.043, 0.019, 0.863, 0.027, iron);
                drum(f, x, 0.238, 0.09, 0.212, 0.206, 0x806854);
                let p = f.at(x, 0.677, 0.036);
                f.batch.solid(&CROWN, Mat::BASE, p.x, p.y, p.z, 0.34, 0.685, 0.305, green, f.yaw);
                let top = f.at(x + 0.011, 1.113, 0.036);
                f.batch
                    .solid(&CROWN, Mat::BASE, top.x, top.y, top.z, 0.209, 0.216, 0.21, green, f.yaw);
            } else {
                f.block(x, 0.648, 0.02, 0.293, 0.997, 0.263, green);
            }
        }
    }
}

// 603–621 s. Meter bank on the left before the junction. After turning
// left, the same corner has pale panels, stepped brick insets and a dark
// gate under a pitched coping. Keep the rendered panel blank.
pub(super) fn boundary(f: &Frame<'_>, lod: Lod) {
    let brick = 0x7e4538;
    let iron = 0x4d3a34;
    let roof = 0x56453d;
    let render = 0xd2c7b3;
    let wall = |f: &Frame<'_>, x: f64, width: f64, top: f64| {
        f.block(x, (top - 0.28) / 2., -0.121, width, top + 0.28, 0.24, brick);
        // Match the existing metre UVs, with one mesh face per wall.
        let (a, d) = (x - width / 2., x + width / 2.);
        f.batch.quad(
            masonry(&f.batch.kit),
            f.at(a, -0.16, 0.),
            f.at(d, -0.16, 0.),
            f.at(d, top, 0.),
            f.at(a, top, 0.),
            0x997865,
            1.,
        );
        f.block(x, top + 0.025, -0.117, width + 0.03, 0.072, 0.38, roof);
        if lod == Lod::Near {
            f.block(x, top + 0.083, -0.117, width + 0.03, 0.078, 0.13, 0x725849);
            f.block(x, top - 0.055, 0.014, width, 0.048, 0.052, iron);
        }
    };
    wall(f, 2.17, 4.34, 1.964);
    wall(f, 6.10, 0.54, 1.964);
    for i in 0..3 {
        let x = 0.773 + i as f64 * 1.397;
        f.block(x, 1.134, 0.005, 1.237, 1.179, 0.019, render);
        if lod == Lod::Near {
            for (y, width) in [(1.04, 0.225), (1.12, 0.491), (1.20, 0.225)] {
                f.block(x, y, 0.023, width, 0.079, 0.021, brick);
            }
        }
    }
    f.block(5.085, -0.092, -0.09, 1.52, 0.332, 0.396, 0x92867b);
    f.block(5.085, 2.185, -0.108, 1.96, 0.123, 0.473, roof);
    for s in [-1., 1.] {
        f.block(5.085 + s * 0.799, 2.026, -0.11, 0.137, 0.249, 0.298, brick);
        f.block(5.085 + s * 0.367, 1.108, -0.12, 0.723, 2.024, 0.076, 0x66352c);
        if lod == Lod::Near {
            for y in [0.3, 1.164, 1.936] {
                f.block(5.085 + s * 0.367, y, -0.077, 0.726, 0.039, 0.034, iron);
            }
            for i in 1..6 {
                f.face(5.085 + s * (0.054 + i as f64 * 0.106), 1.103, -0.079, 0.011, 1.906, 0x442522);
            }
            f.block(5.085 + s * 0.09, 1.101, -0.044, 0.033, 0.221, 0.067, 0x927354);
        }
    }
    // On the return, +X points from the meters towards the street corner.
    let r = Frame::new(f.batch, f.at(0., 0., -0.244), f.yaw - js::PI * 0.5);
    wall(&r, -1.791, 3.582, 2.332);
    r.block(-1.791, 0.318, 0.012, 3.577, 1.147, 0.04, 0x938e83);
    r.block(-0.596, 1.393, 0.01, 0.874, 0.796, 0.023, render);
    let rust = 0x83493a;
    for y in [1.022, 1.621] {
        r.block(-2.259, y, 0.119, 2.612, 0.041, 0.041, rust);
    }
    for i in 0..4 {
        let x = -1.341 - i as f64 * 0.334;
        if lod == Lod::Near {
            unplaced::meter(&r, lod, x, 1.318);
            for (u, y) in [(x - 0.061, 1.106), (x + 0.061, 1.534)] {
                r.block(u, y, 0.119, 0.036, 0.177, 0.036, rust);
                r.block(u, y, 0.119, 0.057, 0.034, 0.057, 0x988067);
            }
        } else {
            r.face(x, 1.32, 0.142, 0.237, 0.265, 0xaaa392);
        }
    }
    if lod == Lod::Near {
        for x in [-3.453, -2.69, -1.119] {
            for y in [1.022, 1.621] {
                r.block(x, y, 0.071, 0.03, 0.059, 0.142, iron);
            }
        }
        r.block(-0.971, 1.147, 0.077, 0.052, 2.324, 0.059, 0xabab9d);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::storefronts::testing::batch;
    use crate::scene::verge::set_verge_land;

    fn land() -> VergeLand {
        VergeLand {
            planting_clear: Box::new(|_, _, _| true),
            ground: Some(Box::new(|_, _| 3.125)),
            rail_pier_clear: None,
            under: None,
            water: None,
            roof_at: Some(Box::new(|_, _| f64::NEG_INFINITY)),
            street: None,
            yard: None,
            joins: None,
            bores: None,
        }
    }

    #[test]
    fn frontage_requires_a_wall_or_empty_courtyard_as_appropriate() {
        let b = batch();
        for site in [Site::Steps, Site::Sill, Site::Upper] {
            let f = site.frame(&b, 0.);
            let mut area = land();
            assert!(site.base(&b, &area).is_none());
            let (p, s, c) = (f.p, f.sin, f.cos);
            area.roof_at = Some(Box::new(move |x, z| {
                if (x - p.x) * s + (z - p.z) * c < 0.1 {
                    10.
                } else {
                    f64::NEG_INFINITY
                }
            }));
            let v = site.base(&b, &area).expect("straight wall");
            assert_eq!(v.y, 3.125 + if site == Site::Upper { 2.9 } else { 0. });
            let plane = (v.x - p.x) * s + (v.z - p.z) * c;
            assert!((0.077..0.082).contains(&plane));
            area.roof_at = Some(Box::new(|_, _| 8.));
            assert!(site.base(&b, &area).is_none());
        }
        for site in [Site::White, Site::Brick] {
            let f = site.frame(&b, 0.);
            let mut area = land();
            assert_eq!(site.base(&b, &area), Some(f.at(0., 3.125, 0.)));
            let x0 = f.p.x;
            area.ground = Some(Box::new(move |x, _| 3.125 + (x - x0) * 0.2));
            assert!(site.base(&b, &area).is_none());
            let mut area = land();
            area.roof_at = Some(Box::new(|_, _| 8.));
            assert!(site.base(&b, &area).is_none());
            let mut area = land();
            area.street = Some(Box::new(|_, _| true));
            assert!(site.base(&b, &area).is_none());
            let mut area = land();
            area.planting_clear = Box::new(|_, _, _| false);
            assert!(site.base(&b, &area).is_none());
        }
    }

    #[test]
    fn gates_follow_local_grade_and_camera_not_the_support_elevation() {
        let fixture = batch();
        set_verge_land(&fixture.course, land());
        for (x, z, site) in [(-5198.5, 5570.5, Site::White), (-5162.6, 5587.7, Site::Brick)] {
            let b = Batch::new(&fixture.course, &fixture.kit, "entry");
            at_support(&b, v3(x, 27., z));
            let center = site.frame(&b, 3.125).p;
            let model = b.finish();
            let mut bands = [false; 2];
            for draw in model.draws {
                let r = draw.range.unwrap();
                assert_eq!(center, r.center);
                assert!(fixture.kit.has(draw.material));
                match (r.near, r.far) {
                    (0., 25.) => bands[0] = true,
                    (25., 80.) => bands[1] = true,
                    _ => panic!("unexpected range"),
                }
            }
            assert_eq!(bands, [true; 2]);
            assert!(sites(x + 0.1, z).is_empty());
        }
        assert!(sites(3173.5, -6029.7).is_empty());
        assert!(sites(8599., -3451.4).is_empty());
    }
}
