use super::{GROUND, Land, Mesh, Route, Vec3};

pub(super) fn build(m: &mut Mesh, route: &Route, land: &Land, start: f32, end: f32) {
    if !matches!(route.code.as_str(), "Kj" | "KjD") {
        return;
    }
    let Some(stop) = route.stops.iter().find(|s| s.code == "U112") else {
        return;
    };
    let d = stop.d + 68. * route.dir as f32;
    if d < start - 450. || d > end + 450. || route.sample(d).tunnel {
        return;
    }

    // Beomgol's west-side pitch, Esri World Imagery z18, x223581–2,
    // y101365–6. The atlas has the adjoining roofs but no turf cover.
    // Fit one plane to the DEM so all the paint stays on the same surface.
    let (x, z) = (5736., -18148.);
    let dx = (land.ground(x + 24., z) - land.ground(x - 24., z)) / 48.;
    let dz = (land.ground(x, z + 22.) - land.ground(x, z - 22.)) / 44.;
    // Clear the rendered 32 m triangles, not just the DEM at midfield.
    // The difference from the pitch plane is linear on each triangle.
    let mut top = f32::NEG_INFINITY;
    let mut bottom = f32::INFINITY;
    let grid = |centre: f32, half: f32| {
        ((centre - half) / 32.).floor() as i32..=((centre + half) / 32.).ceil() as i32
    };
    for i in grid(x, 24.) {
        for j in grid(z, 22.) {
            let (u, v) = (i as f32 * 32., j as f32 * 32.);
            let y = land.ground(u, v) - dx * (u - x) - dz * (v - z);
            top = top.max(y);
            bottom = bottom.min(y);
        }
    }
    let centre = Vec3::new(x, top + 0.08, z);
    let depth = top - bottom + 0.2;
    let east = Vec3::new(1., dx, 0.);
    let south = Vec3::new(0., dz, 1.);
    m.cuboid(
        centre - Vec3::Y * (depth * 0.5),
        east,
        Vec3::Y,
        -south,
        Vec3::new(48., depth, 44.),
        GROUND | 0x456a48,
    );

    let point = |u: f32, v: f32| centre + east * u + south * v + Vec3::Y * 0.035;
    let mut line = |a: Vec3, b: Vec3| {
        let side = (b - a).cross(south.cross(east)).normalize() * 0.075;
        m.quad(a - side, a + side, b + side, b - side, 0xc3c9ac);
    };
    line(point(0., -15.), point(0., 15.));
    for s in [-1., 1.] {
        line(point(-22., s * 15.), point(22., s * 15.));
        line(point(s * 22., -15.), point(s * 22., 15.));
        line(point(s * 13., -11.), point(s * 13., 11.));
        for v in [-11., 11.] {
            line(point(s * 13., v), point(s * 22., v));
        }
    }
    let ring = |i: i32| {
        let (sin, cos) = (std::f32::consts::TAU * i as f32 / 24.).sin_cos();
        point(cos * 5., sin * 5.)
    };
    for i in 0..24 {
        line(ring(i), ring(i + 1));
    }
}
