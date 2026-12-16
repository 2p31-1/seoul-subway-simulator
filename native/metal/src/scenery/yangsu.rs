use super::{CAST, Land, Mesh, Vec3};

// Former Yangsu railway bridge, now the Bukhangang cycle crossing.
// World Imagery (z18, 223778..223783 / 101528..101531) projected into
// Seoul metres: the old line converges on Kc, from ~83 to ~40 m south.
// Seven short bays west, three through trusses, five short bays east.
// Deck and ironwork reference: https://m.blog.naver.com/bl85219/222268269896
pub(super) fn bridge(m: &mut Mesh, land: &Land) {
    let west = Vec3::new(29649., 39., 1511.);
    let east = Vec3::new(30190., 39., 1768.);
    let centre = (west + east) * 0.5;
    if land.nearest(centre.x, centre.z).1 > 1150. {
        return;
    }

    let along = (east - west).normalize();
    let across = along.cross(Vec3::Y);
    let at = |x: f32, y: f32, z: f32| west + across * x + Vec3::Y * y + along * z;
    let bay = west.distance(east) / 18.;
    let rust = 0xa96d4e;
    let cream = 0xd3c2a1;
    for i in 0..=18 {
        if matches!(i, 8 | 10 | 12) {
            continue;
        }
        let z = i as f32 * bay;
        m.cuboid(
            at(0., -8., z),
            across,
            Vec3::Y,
            along,
            Vec3::new(6.6, 13., 2.6),
            CAST | 0x938d82,
        );
        m.beam(
            at(-3.5, -1.4, z),
            at(3.5, -1.4, z),
            3.,
            0.6,
            CAST | 0xb1ada4,
        );
    }

    m.beam(
        at(0., -0.15, 0.),
        at(0., -0.15, 18. * bay),
        5.,
        0.3,
        0x92725c,
    );
    for x in [-2.4, 2.4] {
        for (y, width, height, color) in [(-0.7, 0.4, 1., 0x714a37), (1.25, 0.1, 0.1, 0x444448)] {
            m.beam(at(x, y, 0.), at(x, y, 18. * bay), width, height, color);
        }
        for i in 0..=180 {
            let z = i as f32 * bay / 10.;
            m.beam(at(x, 0., z), at(x, 1.25, z), 0.08, 0.08, 0x444448);
        }
    }

    for start in [7., 9., 11.] {
        let node = |x, y, k: i32| at(x, y, bay * (start + k as f32 / 4.));
        for x in [-2.8, 2.8] {
            m.beam(node(x, -0.55, 0), node(x, -0.55, 8), 0.52, 1.2, rust);
        }
        for k in 0..8 {
            let portal = k == 1 || k == 7;
            if k > 0 {
                let depth = if portal { 0.86 } else { 0.24 };
                m.beam(node(-2.8, 7.5, k), node(2.8, 7.5, k), 0.32, depth, cream);
            }
            for x in [-2.8, 2.8] {
                let low = node(x, 0., k);
                let high = node(x, 7.5, k);
                if k > 0 {
                    m.beam(low, high, 0.3, 0.3, cream);
                }
                if k == 0 || (4..7).contains(&k) {
                    m.beam(low, node(x, 7.5, k + 1), 0.34, 0.38, rust);
                } else {
                    m.beam(high, node(x, 0., k + 1), 0.34, 0.38, rust);
                }
                if (1..7).contains(&k) {
                    m.beam(high, node(x, 7.5, k + 1), 0.4, 0.46, cream);
                    m.beam(high, node(-x, 7.5, k + 1), 0.15, 0.15, rust);
                }
            }
        }
    }
}
