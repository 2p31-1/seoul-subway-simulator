//! River silhouettes beyond the ordinary 1,210 m building cutoff.
//! References: Wikimedia Commons 63_Building.jpg and Yeouido2025.jpg.
use super::{Land, Mesh, REFLECT, Vec3, building_axes, tile};

// Atlas centres, not additional footprints. Keep the same models up close.
const SQUARE_63: (i32, i32) = (-3337, 5122);
const TOWERS: [(i32, i32); 3] = [SQUARE_63, (-4487, 4366), (-4432, 4323)];

pub(super) fn replaces(row: &[f32; 8]) -> bool {
    TOWERS.contains(&(row[0] as i32, row[1] as i32))
}

pub(super) fn skyline(m: &mut Mesh, land: &Land, lo: Vec3, hi: Vec3) {
    for centre in TOWERS {
        let (x, z) = (centre.0 as f32, centre.1 as f32);
        if x < lo.x - 4500. || x > hi.x + 4500. || z < lo.z - 4500. || z > hi.z + 4500. {
            continue;
        }
        let Some(row) = land
            .atlas
            .buildings
            .get(&tile(x, z))
            .and_then(|rows| rows.iter().find(|row| row.0[0] == x && row.0[1] == z))
        else {
            continue;
        };
        let [_, _, w, l, yaw, h, _, _] = row.0;
        let base = Vec3::new(x, land.ground(x, z), z);
        let (right, front) = building_axes(yaw);
        let up = Vec3::Y;
        if centre == SQUARE_63 {
            // Approximate the WebGL tower63 bronze wall's exponential flare
            // with just a few sections at river viewing distances.
            let half = right * (w * 0.48);
            let depth = |y: f32| front * (14. + (l * 0.5 - 14.) * (-y.max(0.) / 29.).exp());
            let mut bottom = -2.;
            for top in [12., 30., 60., 110., h - 14., h - 10., h] {
                let a = base + up * bottom;
                let b = base + up * top;
                let (p, q) = (depth(bottom), depth(top));
                let glass = if top == h - 10. { 0x343e47 } else { 0xd9a260 };
                for s in [-1., 1.] {
                    m.quad(
                        a + (p - half) * s,
                        a + (p + half) * s,
                        b + (q + half) * s,
                        b + (q - half) * s,
                        REFLECT | glass,
                    );
                    m.quad(
                        a + (half + p) * s,
                        a + (half - p) * s,
                        b + (half - q) * s,
                        b + (half + q) * s,
                        0x916b49,
                    );
                }
                bottom = top;
            }
            let roof = base + up * h;
            let edge = depth(h);
            m.quad(
                roof - half - edge,
                roof - half + edge,
                roof + half + edge,
                roof + half - edge,
                0x67594c,
            );
            let mast = roof + half * 0.84;
            m.beam(mast, mast + up * 22., 1.5, 1.5, 0x784541);
        } else {
            // Parc1: red external columns frame the recessed blue glazing.
            let mid = base + up * (h * 0.5 - 1.);
            m.cuboid(
                mid,
                right,
                up,
                front,
                Vec3::new(w - 4., h + 2., l - 4.),
                REFLECT | 0x809bad,
            );
            for i in [-1., 1.] {
                for j in [-1., 1.] {
                    let corner = right * (i * (w * 0.5 - 2.)) + front * (j * (l * 0.5 - 2.));
                    m.cuboid(
                        mid + corner,
                        right,
                        up,
                        front,
                        Vec3::new(4., h + 2., 4.),
                        0xa22b39,
                    );
                }
            }
            let roof = base + up * h;
            m.cuboid(
                roof + up * 3.,
                right,
                up,
                front,
                Vec3::new(16., 6., 16.),
                0x57636d,
            );
            m.cuboid(
                roof + up * 7.,
                right,
                up,
                front,
                Vec3::new(32., 2., 32.),
                0x98a6ae,
            );
        }
    }
}
