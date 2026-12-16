//! Sinchon’s station and cinema span the tracks, so the ordinary building
//! clearance filter drops both footprints. See Commons: Shch03.jpg, Shch04.jpg
//! and Korail-P314-Sinchon-station-platform-20191022-182627.jpg.
use super::{Land, Mesh, REFLECT, Route, Stop, Vec3, building_axes};

pub(super) fn landmark(m: &mut Mesh, route: &Route, stop: &Stop, land: &Land) {
    if route.code != "KcS" || stop.code != "P314" {
        return;
    }
    // Projected centres, dimensions and milliradian bearings from
    // seoul-buildings.bin. Keep the track level open under the concourse.
    let rail = route.sample(stop.d).p.y;
    let (east, south) = building_axes(-12.);
    let centre = Vec3::new(-3148., rail, 687.);
    let mut panel = |x, y, z, w, h, d, color| {
        m.cuboid(
            centre + east * x + Vec3::Y * y + south * z,
            east,
            Vec3::Y,
            south,
            Vec3::new(w, h, d),
            color,
        );
    };
    panel(0., 11., 0., 169., 6., 68., 0xc8cdce);
    for z in [-33., 33.] {
        let p = centre + south * z;
        let base = (land.ground(p.x, p.z) - rail).min(-1.);
        panel(0., (8. + base) / 2., z, 169., 8. - base, 2., 0x92989b);
    }
    // Green glazed south elevation east of the cinema.
    panel(57., 11., 34., 52., 5., 0.2, REFLECT | 0x397779);
    for i in -2..=2 {
        panel(57., 11. + i as f32, 34.12, 52., 0.09, 0.1, 0x455255);
    }
    let (east, south) = building_axes(-6.);
    m.cuboid(
        Vec3::new(-3153., rail + 23., 685.),
        east,
        Vec3::Y,
        south,
        Vec3::new(70., 18., 60.),
        0xd4d4d2,
    );
}
