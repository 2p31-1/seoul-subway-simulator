use super::{Land, Mesh, REFLECT, Vec3, building_axes};
use std::f32::consts::TAU;

// Wikimedia Commons: Yeoju_Station_Plaza.jpg. The mapped building's bounding
// circle reaches the tracks, but the long, narrow hall clears the railway.
pub(super) fn hall(m: &mut Mesh, land: &Land, row: &[f32; 8]) -> bool {
    let [x, z, length, _, yaw, ..] = *row;
    if (x, z) != (57521., 31471.) {
        return false;
    }
    let (frame, distance) = land.nearest(x, z);
    if frame.tunnel || distance > 490. {
        return true;
    }
    let (along, front) = building_axes(yaw);
    let base = Vec3::new(x, land.ground(x, z), z);
    let mut panel = |t, y, q, l, h, w, color| {
        m.cuboid(
            base + along * t + Vec3::Y * y + front * q,
            along,
            Vec3::Y,
            front,
            Vec3::new(l, h, w),
            color,
        );
    };
    panel(0., 3., 0., length, 10., 17., 0xdad9cf);
    panel(0., 8., 0., length + 0.6, 0.4, 17.6, 0x989b97);
    for side in [-1., 1.] {
        for i in -10..=10 {
            panel(
                i as f32 * 4.,
                5.6,
                side * 8.53,
                1.4,
                1.8,
                0.12,
                REFLECT | 0x50636b,
            );
        }
    }
    panel(0., 2., 8.55, 26., 4., 0.2, REFLECT | 0x426669);
    panel(0., 4.2, 10., 27., 0.45, 4., 0xb74232);
    panel(29., 1.3, 10., 31., 5.6, 3., 0x915f4d);

    // From the south plaza the glazed drum is left of the doors.
    let center = base + front * 9. - along * 18.;
    let ivory = 0xe8e5cd;
    let glass = REFLECT | 0x466675;
    let point = |i: usize, y: f32| {
        let (sin, cos) = (TAU * i as f32 / 40.).sin_cos();
        center + Vec3::new(9. * cos, y, 9. * sin)
    };
    for i in 0..40 {
        for (y, h, color) in [
            (-2., 3., glass),
            (3., 5., ivory),
            (5., 8., glass),
            (8., 9.5, ivory),
            (9.5, 10.3, glass),
        ] {
            m.quad(
                point(i, y),
                point(i, h),
                point(i + 1, h),
                point(i + 1, y),
                color,
            );
        }
        if i % 2 == 0 {
            let y = 10.3;
            m.quad(
                center + Vec3::Y * y,
                point(i + 2, y),
                point(i + 1, y),
                point(i, y),
                ivory,
            );
        }
    }
    true
}
