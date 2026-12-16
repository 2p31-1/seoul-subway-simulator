//! Wolgot–Soraepogu. Photo: https://www.ohmynews.com/NWS_Web/View/img_pg.aspx?CNTN_CD=IE003111353
//! Projected from © OpenStreetMap contributors, ways 226702950 (footway),
//! 412290392 (tidal flat), 189305430 and 1322828341 (banks).
use super::{CAST, GROUND, Land, Mesh, Vec3};

const NORTH: Vec3 = Vec3::new(-21152.7, 9.8, 18752.3);
const SOUTH: Vec3 = Vec3::new(-21101.9, 9.8, 18885.3);

pub(super) fn build(m: &mut Mesh, land: &Land) {
    let mid = NORTH.midpoint(SOUTH);
    if land.nearest(mid.x, mid.z).1 > 900. {
        return;
    }
    let f = (SOUTH - NORTH).normalize();
    let r = f.cross(Vec3::Y);
    // Incheon Tourism gives 126.5 m x 1.2 m for the original railway.
    // The mapped pedestrian path includes the landings at both ends.
    let span = 126.5 / 10.;
    m.beam(NORTH, SOUTH, 1.4, 0.18, CAST | 0xb2aaa0);
    for side in [-1., 1.] {
        let edge = mid + r * side * 0.6;
        let girder = edge - Vec3::Y * 0.64;
        m.beam(girder - f * 63.25, girder + f * 63.25, 0.24, 1.1, 0xa3462c);
        let rail = r * side * 0.64;
        for y in [0.46, 1.19] {
            let offset = rail + Vec3::Y * y;
            m.beam(NORTH + offset, SOUTH + offset, 0.06, 0.06, 0xa4aaa8);
        }
        for i in 0..=90 {
            let post = NORTH.lerp(SOUTH, i as f32 / 90.) + rail;
            m.beam(post, post + Vec3::Y * 1.2, 0.05, 0.05, 0x848b8b);
            if (6..=84).contains(&i) {
                m.beam(post, post - Vec3::Y * 1.1, 0.24, 0.12, 0x843923);
            }
        }
    }
    for i in -5..=5 {
        let p = mid + f * (i as f32 * span);
        // Round concrete piers with dark intertidal staining at the foot.
        for j in 0..12 {
            let rim = |k: i32| {
                let (s, c) = (k as f32 * std::f32::consts::TAU / 12.).sin_cos();
                p + r * s * 1.35 + f * c * 1.35
            };
            let (a, b) = (rim(j + 1), rim(j));
            for (lo, hi, color) in [(-1., 2.1, 0x484c47), (2.1, 8.6, 0x9a9991)] {
                m.quad(
                    a.with_y(lo),
                    b.with_y(lo),
                    b.with_y(hi),
                    a.with_y(hi),
                    CAST | color,
                );
            }
        }
        m.cuboid(
            p - Vec3::Y * 1.33,
            r,
            Vec3::Y,
            f,
            Vec3::new(2.8, 0.32, 2.8),
            CAST | 0x989691,
        );
    }
}

// The coarse DEM carries the quay height out across the estuary. Refine
// only the crossing, retaining the original mesh along its outside edges.
pub(super) fn terrain(m: &mut Mesh, [a, b, c, d]: [Vec3; 4]) -> bool {
    if !(-21344.0..-21024.).contains(&a.x) || !(18688.0..18944.).contains(&a.z) {
        return false;
    }
    let point = |i: usize, j: usize| {
        let (u, v) = (i as f32 / 8., j as f32 / 8.);
        let p = a.lerp(d, u).lerp(b.lerp(c, u), v);
        let (x, z) = (p.x, p.z);
        let edge = (x + 21344.)
            .min(-21024. - x)
            .min(z - 18688.)
            .min(18944. - z);
        let north =
            18766. - ((-21200. - x) * 1.5).clamp(0., 44.) - ((x + 21148.) * 1.3).clamp(0., 56.);
        let south = 18878. + ((-21104. - x) * 2.).max(0.);
        let inland = (north - z).max(z - south);
        let flat = x < -21204. && z < 18778. + (-21204. - x) * 0.46;
        let h = if inland > 0. {
            // Keep the low Wolgot shore low beyond the bridge landing.
            let bank = if z > south {
                (9.65 - SOUTH.with_y(0.).distance(p.with_y(0.)) * 0.32).max(1.)
            } else {
                9.65
            };
            (inland * 1.4).min(bank)
        } else if flat {
            (1.2 + inland * 0.016).max(0.)
        } else {
            0.
        };
        p.with_y(p.y + (h - p.y) * (edge / 32.).clamp(0., 1.))
    };
    for i in 0..8 {
        for j in 0..8 {
            let q = [
                point(i, j),
                point(i, j + 1),
                point(i + 1, j + 1),
                point(i + 1, j),
            ];
            let color = if q.iter().all(|p| p.y < 0.01) {
                0x084a7889
            } else if q.iter().all(|p| p.y < 1.5) {
                GROUND | 0x766f64
            } else {
                GROUND | 0x938b7e
            };
            m.quad(q[0], q[1], q[2], q[3], color);
        }
    }
    true
}
