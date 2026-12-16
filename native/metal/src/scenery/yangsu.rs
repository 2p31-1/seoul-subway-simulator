use super::{CAST, Frame, Land, Mesh, Route, Vec3, axis, block, offset};

// Paldang reservoir, not the downstream Seoul water plane. The cover
// raster intermittently classifies the two decks as dry 32 m islands.
pub(super) const POOL: f32 = 28.;
const WEST: Vec3 = Vec3::new(29649., 39., 1511.);
const EAST: Vec3 = Vec3::new(30190., 39., 1768.);

pub(super) fn channel(x: f32, z: f32) -> bool {
    if !(29500.0..30350.).contains(&x) || !(1250.0..1900.).contains(&z) {
        return false;
    }
    let along = (EAST - WEST).normalize();
    let delta = Vec3::new(x, WEST.y, z) - WEST;
    (0.0..WEST.distance(EAST)).contains(&delta.dot(along))
        && (-116.0..40.).contains(&delta.dot(along.cross(Vec3::Y)))
}

// The new double-track crossing has an open top. Follow the estimated
// K129 chainages in src/scene/jungang.ts, including the dry east approach.
const WEST_END: f32 = 310.;
const TRANSITION: f32 = 1048.;
const EAST_END: f32 = 1466.;

fn depth(s: f32) -> f32 {
    let bay = (TRANSITION - WEST_END) / 8.;
    let t = ((s - WEST_END) / bay).clamp(0., 8.).fract();
    2.85 + 3.16 * (2. * t - 1.).powi(2)
}

fn pier_at(i: i32) -> f32 {
    if i <= 8 {
        WEST_END + (TRANSITION - WEST_END) * i as f32 / 8.
    } else {
        TRANSITION + (EAST_END - TRANSITION) * (i - 8) as f32 / 9.
    }
}

pub(super) fn segment(
    m: &mut Mesh,
    route: &Route,
    station: f32,
    d: f32,
    a: Frame,
    b: Frame,
    land: &Land,
) -> bool {
    let dir = route.dir as f32;
    let s = (d - station) * dir;
    let mid = s + dir * 2.5;
    if !(WEST_END..EAST_END).contains(&mid) {
        return false;
    }
    let profile = |f: Frame, h: f32| {
        let mid = offset(f) * 0.5;
        [(-3.6, -1.48), (-3.3, -h), (3.3, -h), (3.6, -1.48)].map(|(x, y)| f.at(mid + x, y, 0.))
    };
    let mut start = (a, s);
    let mut girder = |(a, s): (Frame, f32), (b, t): (Frame, f32)| {
        let h = |d| {
            if (s + t) * 0.5 < TRANSITION {
                depth(d)
            } else {
                2.85
            }
        };
        let left = profile(a, h(s));
        let right = profile(b, h(t));
        for i in 0..3 {
            m.quad(left[i], right[i], right[i + 1], left[i + 1], 0xaaa99e);
        }
    };
    // Split the 5 m strip at the pier so the haunch actually meets its cap.
    for i in 0..=8 {
        let at = pier_at(i);
        if (at - mid).abs() < 2.5 {
            let joint = (route.sample(station + dir * at), at);
            girder(start, joint);
            start = joint;
            break;
        }
    }
    girder(start, (b, s + dir * 5.));
    // Assign each pier to the nearest segment centre in either direction.
    for i in 0..=17 {
        let at = pier_at(i);
        let owner = at.clamp(WEST_END + 2.5, EAST_END - 2.5);
        if !(owner - 2.5..owner + 2.5).contains(&mid) {
            continue;
        }
        let f = route.sample(station + dir * at);
        let p = axis(f);
        let x = offset(f) * 0.5;
        let top = if i <= 8 { -depth(at) } else { -2.85 };
        if i == 8 {
            block(m, f, [x, -4.25, 0.], [6.65, 3.55, 1.2], 0xaaa99e);
        }
        let foot = (land.ground(p.x, p.z) - p.y - 1.).min(top - 2.);
        block(m, f, [x, top - 0.44, 0.], [7.6, 1., 3.8], 0xb9b7a9);
        block(
            m,
            f,
            [x, (foot + top - 0.9) / 2., 0.],
            [6.1, top - 0.9 - foot, 3.1],
            CAST | 0xaaa899,
        );
        block(m, f, [x, foot + 0.6, 0.], [8.3, 1.6, 5.1], 0x716f65);
    }
    true
}

#[test]
fn haunches_align_with_channel_piers() {
    for i in 0..8 {
        assert!((depth(pier_at(i)) - 6.01).abs() < 0.001);
        assert_eq!(depth((pier_at(i) + pier_at(i + 1)) / 2.), 2.85);
    }
    assert_eq!(pier_at(8), TRANSITION);
    assert_eq!(pier_at(17), EAST_END);
    assert!(channel(29861., 1538.)); // double track
    assert!(channel(29920., 1640.)); // cycleway
    assert!(!channel(29339., 1242.)); // Ungilsan
}

// Former Yangsu railway bridge, now the Bukhangang cycle crossing.
// World Imagery (z18, 223778..223783 / 101528..101531) projected into
// Seoul metres: the old line converges on Kc, from ~83 to ~40 m south.
// Seven short bays west, three through trusses, five short bays east.
// Deck and ironwork reference: https://m.blog.naver.com/bl85219/222268269896
pub(super) fn bridge(m: &mut Mesh, land: &Land) {
    let (west, east) = (WEST, EAST);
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
        0x79695e,
    );
    // Transverse timber joints, white walking lane and yellow centre line.
    for i in 1..1800 {
        let z = i as f32 * bay / 100.;
        m.quad(
            at(-2.4, 0.004, z),
            at(2.4, 0.004, z),
            at(2.4, 0.004, z + 0.012),
            at(-2.4, 0.004, z + 0.012),
            0x594436,
        );
    }
    for (x, color) in [
        (-0.82, 0xe5dccb),
        (0.8, 0xd7b868),
        (-2.25, 0xe5dccb),
        (2.25, 0xe5dccb),
    ] {
        m.beam(at(x, 0.01, 0.), at(x, 0.01, 18. * bay), 0.065, 0.008, color);
    }
    for x in [-2.4, 2.4] {
        for (y, width, height, color) in [
            (-0.94, 0.4, 1.55, 0x775747),
            (-1.7, 0.55, 0.12, 0x554132),
            (1.25, 0.1, 0.1, 0x444448),
            (0.14, 0.08, 0.07, 0x444448),
        ] {
            m.beam(at(x, y, 0.), at(x, y, 18. * bay), width, height, color);
        }
        for i in 0..=180 {
            let z = i as f32 * bay / 10.;
            m.beam(at(x, 0., z), at(x, 1.25, z), 0.08, 0.08, 0x444448);
            m.cuboid(
                at(x, -0.96, z),
                across,
                Vec3::Y,
                along,
                Vec3::new(0.58, 1.45, 0.11),
                0x554132,
            );
            if i < 180 {
                let end = z + bay / 10.;
                m.beam(at(x, 0.14, z), at(x, 1.2, end), 0.055, 0.055, 0x515759);
                for k in 1..8 {
                    let u = z + k as f32 * bay / 80.;
                    m.beam(at(x, 0.14, u), at(x, 1.2, u), 0.025, 0.025, 0x52595c);
                }
            }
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
