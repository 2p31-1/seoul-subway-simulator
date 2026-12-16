//! Missing long banks in Jamsil Park and the Guui reach of Ttukseom.
//! Seoul Hangang gallery /www/rvrPhoto/detail.do?mid=490&photoSn=63 and 65:
//! grey sloping stone, a pale path and a planted verge. Widths are estimates,
//! not surveyed paths. Use oksu-park.ts's toe/lip section and ttukseom.ts's
//! short paving panels, not those parks' site-specific fixtures.
use super::{ASPHALT, Cell, GROUND, Land, Mesh, River, Vec3, hash, shade};

// Both ends must lie on the open main channel, not the Tancheon return,
// the special Cheongdam north bank, or east of the Seongnae inlet.
fn reach(p: Vec3) -> bool {
    (7973. ..=10644.).contains(&p.x) && (4759. ..=5280.).contains(&p.z)
        || (10315. ..=11180.).contains(&p.x) && (2804. ..=3728.).contains(&p.z)
}

fn selected(a: Vec3, b: Vec3) -> bool {
    reach(a) && reach(b) && a.distance_squared(b) > 240. * 240.
}

// A constant submerged vertex height makes steep 32 m terrain triangles
// poke through the path. Use riverside.ts's signed 1:10 bed on both sides
// of the same edge, blending back beyond one terrain-cell diagonal.
pub(super) fn bed(han: &River, p: Vec3, wet: bool) -> Vec3 {
    if !(7920. ..11240.).contains(&p.x) || !(2750. ..5340.).contains(&p.z) {
        return p;
    }
    let cell = ((p.x / 96.).floor() as i32, (p.z / 96.).floor() as i32);
    let Some(edges) = han.shore.get(&cell) else {
        return p;
    };
    for &[x, z, u, v] in edges {
        let a = Vec3::new(x, p.y, z);
        let b = Vec3::new(u, p.y, v);
        if !selected(a, b) {
            continue;
        }
        let ab = b - a;
        let t = ((p - a).dot(ab) / ab.length_squared()).clamp(0., 1.);
        let distance = p.distance(a.lerp(b, t));
        if distance < 64. {
            let d = han.distance(p.x, p.z);
            let height = 5.7 + if wet { -0.1 * d } else { 0.1 * d };
            return p.with_y(height + (p.y - height) * ((distance - 46.) / 18.).max(0.));
        }
    }
    p
}

pub(super) fn missing(m: &mut Mesh, land: &Land, cell: Cell, a: Vec3, b: Vec3) {
    if !selected(a, b) {
        return;
    }
    let han = &land.atlas.river;
    let along = (b - a).normalize();
    let mut inland = along.cross(Vec3::Y);
    let probe = (a + b) * 0.5 + inland;
    if han.wet(probe.x, probe.z) {
        inland = -inland;
    }
    // Long edges occur in many shore buckets. Give each panel to its
    // midpoint bucket so an endpoint can stream in before the edge centre.
    let count = (a.distance(b) / 12.).ceil() as usize;
    for i in 0..count {
        let start = a.lerp(b, i as f32 / count as f32);
        let end = a.lerp(b, (i + 1) as f32 / count as f32);
        let p = (start + end) * 0.5;
        if ((p.x / 96.).floor() as i32, (p.z / 96.).floor() as i32) != cell {
            continue;
        }
        let (_, distance) = land.nearest(p.x, p.z);
        let path = p + inland * 10.;
        if !(40. ..900.).contains(&distance) || land.water(path.x, path.z) {
            continue;
        }
        // Blend end panels into the neighbouring short-edge path grade.
        let point = |base: Vec3, offset: f32, height: f32| {
            if (base == a || base == b) && offset > 0. {
                let x = offset * (10.6 / 12.5);
                (base + inland * x).with_y(height.min(5.98 + x * 0.19))
            } else {
                (base + inland * offset).with_y(height)
            }
        };
        let mut band = |x, y, u, v, color| {
            m.quad(
                point(start, x, y),
                point(start, u, v),
                point(end, u, v),
                point(end, x, y),
                color,
            );
        };
        let seed = hash(p.x as i32, p.z as i32);
        band(-1.7, 5.25, 0.6, 6.21, 0x656359);
        let stone = shade(0x999587, 0.91 + (seed % 9) as f32 * 0.02);
        band(0.6, 6.21, 2.4, 6.9, shade(stone, 0.79));
        band(2.4, 6.9, 2.6, 6.9, 0x726e61);
        band(2.6, 6.9, 4.5, 7.52, stone);
        band(4.5, 7.52, 4.8, 7.64, 0xd0cbb9);
        let paving = shade(0xb3b1a6, 0.96 + (seed % 5) as f32 * 0.02);
        band(4.8, 7.64, 8.1, 7.71, paving);
        band(8.1, 7.71, 9.1, 8.02, GROUND | 0x778043);
        band(9.1, 8.02, 10.74, 8.09, ASPHALT | 0x605651);
        band(10.74, 8.09, 10.86, 8.09, 0xf0be51);
        band(10.86, 8.09, 12.5, 8.16, ASPHALT | 0x605651);
        band(12.5, 8.16, 16., 8.5, GROUND | 0x758146);
        band(16., 8.5, 19., 5.4, GROUND | 0x656c40);
    }
}

#[test]
fn only_six_open_channel_gaps_get_a_signed_bed() {
    let han = River::load();
    let mut count = 0;
    for (&cell, edges) in &han.shore {
        for &[x, z, u, v] in edges {
            let a = Vec3::new(x, 0., z);
            let b = Vec3::new(u, 0., v);
            let p = (a + b) * 0.5;
            if !selected(a, b) || cell != ((p.x / 96.) as i32, (p.z / 96.) as i32) {
                continue;
            }
            count += 1;
            let r = (b - a).normalize().cross(Vec3::Y);
            for q in [p + r * 10., p - r * 10.] {
                let wet = han.wet(q.x, q.z);
                let y = bed(&han, q, wet).y;
                assert!((y - if wet { 4.7 } else { 6.7 }).abs() < 0.01);
            }
        }
    }
    assert_eq!(count, 6);
    let landing = Vec3::new(7827., 8., 4093.);
    assert_eq!(bed(&han, landing, false), landing);
}
