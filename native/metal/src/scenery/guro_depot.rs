//! Guro EMU depot, south of the junction in src/scene/guro-junction.ts.
//! https://i.ytimg.com/vi/9fFUazqa5Wk/maxresdefault.jpg — Guro-gu's southward
//! view: open centre, trains on both flanks, grass median, lattice portals,
//! converging ladders and a bank of pale gables beyond the pinch point.
//! https://m.blog.naver.com/korailblog/220723500002 — daily/light inspection
//! capacity (12/2). Bay grouping, heights and occupancy are illustrative.
//! Axes are the same OSM seoul-yards.bin rows as web SeoulLand.sidetrack,
//! not a second fan offset from whichever running line the player chose.
use super::{BALLAST, City, INNER_RAIL, Land, Mesh, RAIL_HEAD, Vec3, tile};

const NORTH: f32 = 7600.;
const SOUTH: f32 = 8690.;
const RAIL: f32 = 16.6;

// The east edge follows the gap to the Gyeongbu tracks, not their centre.
// Keep the two incoming leads north of the first split in the junction.
fn east(z: f32) -> f32 {
    let main = -8720. + 0.06 * (z - 7870.).min(410.);
    main.min(-8785. + (z - NORTH) * 0.32)
}

pub(super) fn replaces_yard(&[x, z, u, v]: &[f32; 4]) -> bool {
    let z = (z + v) * 0.5;
    (NORTH..=SOUTH).contains(&z) && (-8890. ..east(z)).contains(&((x + u) * 0.5))
}

// Level the working area, easing back to the DEM over one terrain cell.
// Outside the yard only lower high ground, never lift a running line cut.
pub(super) fn ground(x: f32, z: f32, grade: f32) -> f32 {
    let outside = (NORTH - z).max(z - SOUTH).max(-8890. - x).max(x - east(z));
    let delta = RAIL - 1.24 - grade;
    let blend = if delta > 0. { -outside } else { 32. - outside };
    grade + delta * (blend / 32.).clamp(0., 1.)
}

pub(super) fn build(m: &mut Mesh, land: &Land<'_>, city: City) {
    let distance = |x, z| city.lod_distance(x, z, || land.nearest(x, z).1);
    if distance(-8790., 8145.) > 1480. {
        return;
    }
    let (west, north) = tile(-8890., NORTH);
    let (east, south) = tile(east(SOUTH), SOUTH);
    for i in west..=east {
        for j in north..=south {
            let Some(rows) = land.atlas.yards.get(&(i, j)) else {
                continue;
            };
            for row in rows {
                if replaces_yard(&row.0) {
                    let [x, z, u, v] = row.0;
                    siding(
                        m,
                        Vec3::new(x, RAIL, z),
                        Vec3::new(u, RAIL, v),
                        distance(x, z),
                    );
                }
            }
        }
    }
    storage(m);
    inspection(m);
}

fn siding(m: &mut Mesh, a: Vec3, b: Vec3, distance: f32) {
    let f = (b - a).normalize_or_zero();
    let r = Vec3::Y.cross(f);
    // Long ribbons rather than six faces per beam across the entire yard.
    let bed = Vec3::Y * 0.24;
    let edge = r * 1.76;
    m.quad(
        a - edge - bed,
        b - edge - bed,
        b + edge - bed,
        a + edge - bed,
        BALLAST | 0xb9afa0,
    );
    for sign in [-1., 1.] {
        let shoulder = edge * sign - bed;
        let toe = shoulder + r * sign * 0.6 - Vec3::Y * 4.;
        m.quad(
            a + shoulder,
            b + shoulder,
            b + toe,
            a + toe,
            BALLAST | 0x958775,
        );
        let rail = r * sign * (INNER_RAIL + RAIL_HEAD * 0.5);
        let w = r * (RAIL_HEAD * 0.5);
        m.quad(
            a + rail - w,
            b + rail - w,
            b + rail + w,
            a + rail + w,
            0x705c4e,
        );
    }
    if distance < 145. {
        let count = (a.distance(b) / 0.73).ceil() as usize;
        for i in 0..count {
            let p = a.lerp(b, (i as f32 + 0.5) / count as f32) - Vec3::Y * 0.17;
            let w = r * 1.18;
            let d = f * 0.115;
            m.quad(p - w - d, p - w + d, p + w + d, p + w - d, 0x887d70);
        }
    }
}

// Storage section between the two ladders. Sample both curves as well as
// the tangent so even the leading bogies stay on their own storage road.
const SECTIONS: [f32; 6] = [7780., 7820., 7920., 7940., 7960., 7975.];
const SETS: [[f32; 6]; 7] = [
    [-8874., -8874.1, -8868.5, -8866.9, -8864.6, -8861.6],
    [-8864.9, -8865.2, -8859.5, -8857.9, -8855.5, -8852.9],
    [-8860.6, -8860.7, -8855., -8853.3, -8850.6, -8847.7],
    [-8844.6, -8842.5, -8836.9, -8835.7, -8834., -8832.1],
    [-8836.1, -8833.9, -8828.4, -8827.2, -8825.9, -8824.4],
    [-8772.9, -8770.5, -8764.6, -8763.5, -8762.3, -8761.6],
    [-8764.1, -8761.6, -8755.8, -8754.7, -8754.3, -8755.1],
];

fn position(xs: &[f32; 6], car: usize) -> Vec3 {
    let z = SECTIONS[0] + car as f32 * 19.5;
    let i = SECTIONS.partition_point(|&s| s < z).saturating_sub(1);
    let k = (z - SECTIONS[i]) / (SECTIONS[i + 1] - SECTIONS[i]);
    Vec3::new(xs[i] + (xs[i + 1] - xs[i]) * k, RAIL, z)
}

fn storage(m: &mut Mesh) {
    let median = |z| Vec3::new(-8802. + (z - 7780.) * 0.056, RAIL, z);
    m.beam(
        median(7780.) - Vec3::Y,
        median(7980.) - Vec3::Y,
        5.8,
        1.3,
        0x808e54,
    );
    for i in 0..5 {
        let p = median(7780. + i as f32 * 48.);
        for x in [-87., 0., 77.] {
            let base = p + Vec3::X * x;
            m.beam(
                base - Vec3::Y * 3.,
                base + Vec3::Y * 7.,
                0.28,
                0.28,
                0x808179,
            );
        }
        for h in [6.4, 7.] {
            let top = p + Vec3::Y * h;
            m.beam(
                top - Vec3::X * 87.,
                top + Vec3::X * 77.,
                0.18,
                0.14,
                0x868986,
            );
        }
        let node = |j: i32| {
            p + Vec3::X * (-87. + j as f32 * 2.) + Vec3::Y * if j % 2 == 0 { 6.4 } else { 7. }
        };
        for j in 0..82 {
            m.beam(node(j), node(j + 1), 0.07, 0.07, 0x777b76);
        }
    }
    // Contact lines over the open central roads on both sides of the median.
    for x in [-23.2, -18.7, -14.3, -9.7, -5.2, 5., 9.3, 13.6, 17.9, 22.2] {
        let contact = |z| median(z) + Vec3::new(x, 5.28, 0.);
        m.beam(contact(7780.), contact(7972.), 0.042, 0.042, 0x514937);
        for i in 0..5 {
            let p = contact(7780. + i as f32 * 48.);
            m.beam(p, p + Vec3::Y * 1.12, 0.09, 0.09, 0x68645e);
        }
    }
    for (i, xs) in SETS.iter().enumerate() {
        for car in 0..10 {
            let a = position(xs, car);
            let b = position(xs, car + 1);
            let p = (a + b) * 0.5;
            let f = (b - a).normalize();
            m.beam(
                a + Vec3::Y * 5.28,
                b + Vec3::Y * 5.28,
                0.042,
                0.042,
                0x514937,
            );
            let mut part = |y, z, w, h, l, c| {
                m.cuboid(
                    p + Vec3::Y * y + f * z,
                    f.cross(Vec3::Y),
                    Vec3::Y,
                    f,
                    Vec3::new(w, h, l),
                    c,
                );
            };
            for z in [-6.7, 6.7] {
                part(0.5, z, 2.36, 0.98, 2.7, 0x393938);
                part(4.16, z, 1.85, 0.32, 3.6, 0x797875);
            }
            part(2.45, 0., 3.08, 3.1, 19.15, 0xbabbb9);
            part(2.68, 0., 3.1, 1.0, 18.5, 0x38454f);
            part(1.52, 0., 3.11, 0.38, 19.1, 0x325d86);
            for z in [-7.2, -2.4, 2.4, 7.2] {
                part(
                    2.32,
                    z,
                    3.13,
                    2.05,
                    1.32,
                    if i % 3 == 0 { 0xb55149 } else { 0x929b9f },
                );
            }
            if car == 0 || car == 9 {
                let sign = if car == 0 { -1. } else { 1. };
                part(2.84, sign * 9.58, 2.8, 1.45, 0.12, 0x243448);
                part(1.76, sign * 9.59, 3., 0.53, 0.13, 0xb33838);
            }
        }
    }
}

fn inspection(m: &mut Mesh) {
    // Six paired daily bays west of two single light-repair bays. Pier
    // lines fit the inter-track gaps at both z=8450 and z=8668.
    let f = Vec3::new(0.058, 0., 1.).normalize();
    let r = Vec3::Y.cross(f);
    let point = |x, y, z| Vec3::new(-8800., RAIL + y, 8450.) + r * x + f * z;
    let ends = [-39.4, -29.9, -20.75, -10.6, -0.6, 13.5, 27.6, 33.8, 40.5];
    for (i, pair) in ends.windows(2).enumerate() {
        let (l, h) = (pair[0], pair[1]);
        let centre = (l + h) * 0.5;
        let eave = if i < 6 { 7.4 } else { 9.2 };
        for (x, near, far) in [(l, 0., 218.), (h, 218., 0.)] {
            m.quad(
                point(x, eave, near),
                point(x, eave, far),
                point(centre, eave + 1.8, far),
                point(centre, eave + 1.8, near),
                if i % 2 == 0 { 0xb2c9d3 } else { 0xd1d8d6 },
            );
        }
        for z in [0., 218.] {
            let p = point(centre, eave, z);
            m.quad(
                point(l, eave, z),
                point(h, eave, z),
                point(centre + 0.3, eave + 1.8, z),
                point(centre - 0.3, eave + 1.8, z),
                0xd9d8cc,
            );
            m.cuboid(p, r, Vec3::Y, f, Vec3::new(h - l, 1.6, 0.36), 0xe0ded1);
            m.cuboid(
                point(centre, eave * 0.5 - 0.4, z),
                r,
                Vec3::Y,
                f,
                Vec3::new(h - l - 0.32, eave - 0.8, 0.22),
                0x36414a,
            );
            m.cuboid(
                p - Vec3::Y * 0.25 - f * 0.21,
                r,
                Vec3::Y,
                f,
                Vec3::new(h - l - 1., 0.78, 0.12),
                0x536777,
            );
        }
        m.beam(
            point(centre, eave + 1.8, 8.),
            point(centre, eave + 1.8, 210.),
            1.45,
            0.46,
            0x7893a3,
        );
    }
    for (i, x) in ends.into_iter().enumerate() {
        let top = if i < 6 { 7.4 } else { 9.2 };
        for z in [0., 218.] {
            m.beam(point(x, -2., z), point(x, top, z), 0.5, 0.5, 0xe0dcd1);
        }
        if i == 0 || i == 6 || i == 8 {
            let mid = (top - 3.) * 0.5;
            m.beam(
                point(x, mid, 0.),
                point(x, mid, 218.),
                0.4,
                top + 3.,
                0xbdbcb3,
            );
            m.beam(point(x, 5.6, 0.), point(x, 5.6, 218.), 0.46, 1.45, 0x657984);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Rows, read};
    use super::*;

    #[test]
    fn depot_stops_before_the_junction_and_gyeongbu_pair() {
        assert!(!replaces_yard(&[-8815., 7570., -8815., 7586.]));
        assert!(!replaces_yard(&[-8753., 7600., -8750., 7615.]));
        assert!(!replaces_yard(&[-8700., 7870., -8699., 7885.]));
        assert!(!replaces_yard(&[-8664., 8650., -8663., 8667.]));
        assert_eq!(ground(-8664., 8650., 12.), 12.);
        assert_eq!(ground(-8800., 7850., 12.), RAIL - 1.24);
    }

    #[test]
    fn stabled_bogies_follow_owned_atlas_rows() {
        let rows = read::<Rows<4>>("seoul-yards.bin")
            .into_values()
            .flatten()
            .map(|row| row.0)
            .filter(replaces_yard)
            .collect::<Vec<_>>();
        for xs in SETS {
            for car in 0..10 {
                let a = position(&xs, car);
                let b = position(&xs, car + 1);
                for k in [0.16, 0.84] {
                    let p = a.lerp(b, k);
                    assert!(
                        rows.iter().any(|&[x, z, u, v]| {
                            let t = (p.z - z) / (v - z);
                            (0. ..=1.).contains(&t) && (x + t * (u - x) - p.x).abs() < 0.6
                        }),
                        "{p:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn detached_view_builds_the_whole_depot_only_nearby() {
        use super::super::{Atlas, index};
        let atlas = Atlas {
            yards: index(read("seoul-yards.bin")),
            ..Default::default()
        };
        let land = Land {
            atlas: &atlas,
            samples: Vec::new(),
            campus: None,
            konkuk: None,
        };
        let mut mesh = Mesh::default();
        let view = |p| City {
            eye: Some(p),
            buried: false,
        };
        build(&mut mesh, &land, view(Vec3::ZERO));
        assert!(mesh.vertices.is_empty());
        build(&mut mesh, &land, view(Vec3::new(-8790., 50., 7900.)));
        assert!(
            mesh.vertices
                .iter()
                .all(|v| Vec3::from_array(v.position).is_finite())
        );
        for colour in [BALLAST | 0xb9afa0, 0xb33838, 0x7893a3] {
            assert!(mesh.vertices.iter().any(|v| v.color == colour));
        }
    }
}
