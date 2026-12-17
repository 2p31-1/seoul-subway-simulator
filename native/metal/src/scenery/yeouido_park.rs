//! Yeouido, looking west from the Hangang railway bridge. The window photo
//! sets the low grey toe, bright continuous lip and overlapping dark crowns.
//! Seoul Hangang /www/bbsPost/14/299/detail.do?mid=721 (photo ③) shows the
//! asphalt cycle track, pale edges and open turf. Heights, widths, planting
//! groups and colours are estimates. Buildings belong to distant_city/yeouido.
use super::{ASPHALT, GROUND, HAN_LEVEL, Land, Mesh, Vec3, hash, shade, tree};
use std::f32::consts::FRAC_1_SQRT_2 as K;

// Along the bank towards the Saetgang mouth, then inland, in metres.
// Rotated seoul-han-water.bin bank vertices. Fair the 3 m landing notch
// inland rather than folding a wide path back on itself at its short ends.
const BANK: &[(f32, f32)] = &[
    (230.375, 5664.491),
    (777.959, 5681.886),
    (933.522, 5680.754),
    (1107.329, 5691.644),
    (1127.694, 5692.068),
    (1393.142, 5697.584),
    (1483.793, 5724.878),
    (1534.634, 5747.576),
    (1546.655, 5758.041),
    (1555.988, 5760.870),
];
const BACK: f32 = 5860.; // stop short of Yeouidong-ro
const TURF: f32 = 8.9;

fn point(t: f32, d: f32, y: f32) -> Vec3 {
    Vec3::new((t - d) * K, y, (t + d) * K)
}

fn shore(t: f32) -> f32 {
    let i = BANK
        .partition_point(|&(s, _)| s < t)
        .clamp(1, BANK.len() - 1);
    let (a, u) = BANK[i - 1];
    let (b, v) = BANK[i];
    u + (v - u) * ((t - a) / (b - a)).clamp(0., 1.)
}

pub(super) fn replaces(a: Vec3, b: Vec3) -> bool {
    [a, b].iter().all(|p| {
        let t = (p.x + p.z) * K;
        (230. ..1556.1).contains(&t) && ((p.z - p.x) * K - shore(t)).abs() < 4.
    })
}

pub(super) fn contains(x: f32, z: f32) -> bool {
    let (t, d) = ((x + z) * K, (z - x) * K);
    (BANK[0].0..=BANK[BANK.len() - 1].0).contains(&t) && d <= BACK && d >= shore(t)
}

// Cap (never raise) both the 32 m ground and 128 m horizon vertices. A
// shallow plane across the waterline keeps interpolated triangles below
// the stone even when none of their corners falls on the narrow slope.
pub(super) fn bed(x: f32, z: f32, y: f32) -> f32 {
    let (t, d) = ((x + z) * K, (z - x) * K);
    if !(80. ..1720.).contains(&t) || !(5500. ..5890.).contains(&d) {
        return y;
    }
    y.min((5.05 + (d - shore(t)) * 0.037).clamp(3.5, TURF - 0.35))
}

// © OpenStreetMap contributors, Korea PBF. Project as in han-water.py,
// round to metres and simplify to ~2 m. The large southern loop, fork and
// diagonal links are separate ways, not parallels of the waterfront path.
type Line = &'static [(i16, i16)];
#[rustfmt::skip]
const BIKE: Line = &[
    // 한강남자전거길 1386914392/87/84/83, 925101302/301
    (-3949,4294),(-3866,4343),(-3834,4366),(-3800,4397),(-3764,4442),
    (-3718,4524),(-3693,4559),(-3657,4601),(-3638,4619),(-3569,4668),
    (-3536,4699),(-3526,4713),(-3480,4782),(-3443,4832),(-3326,4950),
    (-3310,4968),(-3294,4987),
];
#[rustfmt::skip]
const WALKS: &[Line] = &[
    // 617983164, 1456463654, 1446520187
    &[(-3877,4238),(-3723,4373),(-3692,4409),(-3652,4464),(-3621,4497),(-3603,4511)],
    &[(-3787,4318),(-3770,4312),(-3752,4336),(-3729,4353),(-3717,4371),(-3671,4414),(-3652,4443),(-3638,4457),(-3647,4469)],
    &[(-3837,4444),(-3723,4373)],
    // 1430203346, 617983174, 617983172 (outer promenade joins here)
    &[(-3384,4700),(-3362,4718),(-3337,4732),(-3273,4801),(-3248,4828)],
    &[(-3349,4726),(-3331,4767),(-3289,4820),(-3234,4878),(-3221,4905),(-3209,4947),(-3204,4995),(-3208,5061),(-3211,5069)],
    &[(-3247,4835),(-3212,4858)],
    // 967754371/373, 1413180620/621/617, 1386092669
    &[(-3260,4850),(-3235,4859),(-3218,4873),(-3064,5041)],
    &[(-3097,5005),(-3152,4998),(-3204,5009)],
    &[(-3150,5017),(-3169,5023),(-3187,5043),(-3186,5061),(-3176,5081),(-3170,5088),(-3154,5094),(-3132,5088),(-3122,5082),(-3111,5063),(-3112,5039),(-3118,5031),(-3128,5023),(-3150,5017)],
    &[(-3095,5007),(-3111,5021),(-3112,5039)],
    &[(-3064,5041),(-3088,5093),(-3099,5106),(-3109,5114),(-3152,5129)],
    &[(-3064,5041),(-3035,5082),(-3023,5107),(-3022,5133),(-3025,5155),(-3034,5180)],
];

fn path_point((x, z): (i16, i16)) -> Vec3 {
    Vec3::new(x as f32, TURF, z as f32)
}

fn paths(m: &mut Mesh, line: Line, cycle: bool) {
    let width = if cycle { 3. } else { 1.55 };
    let side = |i: usize| {
        let p = path_point(line[i]);
        let a = (p - path_point(line[i.saturating_sub(1)])).normalize_or_zero();
        let b = (path_point(line[(i + 1).min(line.len() - 1)]) - p).normalize_or_zero();
        let tangent = (a + b).normalize();
        tangent.cross(Vec3::Y) / tangent.dot(a).max(tangent.dot(b))
    };
    for (i, pair) in line.windows(2).enumerate() {
        let a = path_point(pair[0]);
        let b = path_point(pair[1]);
        let (u, v) = (side(i), side(i + 1));
        let band = |m: &mut Mesh, w, h, color| {
            let p = a + Vec3::Y * h;
            let q = b + Vec3::Y * h;
            m.quad(p - u * w, p + u * w, q + v * w, q - v * w, color);
        };
        band(m, width, if cycle { 0.13 } else { 0.08 }, 0xc9c2ab);
        if cycle {
            band(m, width - 0.35, 0.17, ASPHALT | 0x68675e);
        }
    }
}

fn near(p: Vec3, line: Line, radius: f32) -> bool {
    line.windows(2).any(|pair| {
        let a = path_point(pair[0]);
        let ab = path_point(pair[1]) - a;
        let t = ((p - a).dot(ab) / ab.length_squared()).clamp(0., 1.);
        p.distance_squared(a + ab * t) < radius * radius
    })
}

fn plant(m: &mut Mesh, land: &Land, t: f32, d: f32, h: f32, seed: u32, close: bool) {
    let p = point(t, d, TURF);
    let r = h * 0.7;
    // Keep all crowns out of Wonhyo Bridge's diagonal corridor and the
    // parking/service aisles of OSM 1413180625, not just off the river.
    if !contains(p.x, p.z)
        || d - shore(t) < 14. + r
        || d > BACK - r
        || land.water(p.x, p.z)
        || near(p, &[(-3571, 4800), (-3349, 4651)], 21. + r)
        || (805. ..1150.).contains(&t) && d > 5740.
        || near(p, BIKE, 3. + r)
        || WALKS.iter().any(|line| near(p, line, 1.6 + r))
    {
        return;
    }
    tree(m, p - Vec3::Y * 0.18, h, seed, close);
}

pub(super) fn build(m: &mut Mesh, land: &Land, lo: Vec3, hi: Vec3) {
    let center = Vec3::new(-3468., lo.y, 4568.);
    let distance = center.distance(center.clamp(lo, hi));
    if distance > 4100. {
        return;
    }
    let close = distance < 1100.;
    for &(s, d) in &[BANK[0], BANK[BANK.len() - 1]] {
        let a = point(s, d + 14., TURF);
        let b = point(s, BACK, TURF);
        m.quad(a, b, b.with_y(3.), a.with_y(3.), 0x686e44);
    }
    for pair in BANK.windows(2) {
        let (a, b) = (pair[0].0, pair[1].0);
        let n = ((b - a) / 19.).ceil() as i32;
        for i in 0..n {
            let sample = |j| a + (b - a) * (j as f32 / n as f32);
            let (s, t) = (sample(i), sample(i + 1));
            let seed = hash(s as i32, 63);
            let section = |x: f32, offset: f32, y| point(x, shore(x) + offset, y);
            let mut band = |u, y, v, h, color| {
                m.quad(
                    section(s, u, y),
                    section(s, v, h),
                    section(t, v, h),
                    section(t, u, y),
                    color,
                );
            };
            // A submerged apron meets the coarse blue horizon beyond the
            // normal water mesh. Keep it below the real reflection plane.
            band(-115., HAN_LEVEL - 0.12, 1., HAN_LEVEL - 0.12, 0x08446f84);
            band(-0.8, 5.32, 0.4, 6.1, 0x676967);
            band(
                0.4,
                6.1,
                5.,
                7.82,
                shade(0x999993, 0.94 + (seed % 9) as f32 * 0.015),
            );
            band(5., 7.82, 5.3, 8.5, 0xd5cebc);
            // Ways 1456463668 and 617983172 run ~12–14 m from water.
            // Include their paved margins rather than draw a second stripe.
            band(5.3, 8.5, 9., 8.54, 0xb2aea1);
            band(9., 8.54, 14., TURF, 0xdcd6c2);
            let edge = |x| section(x, 14., TURF);
            let rear = |x| point(x, BACK, TURF);
            let lawn = [edge(s), rear(s), rear(t), edge(t)];
            m.tinted_quad(
                lawn,
                lawn.map(|p| {
                    GROUND
                        | shade(
                            0x89984e,
                            0.93 + (hash(p.x as i32, p.z as i32) % 14) as f32 * 0.01,
                        )
                }),
            );
            m.quad(
                rear(s),
                rear(s).with_y(3.),
                rear(t).with_y(3.),
                rear(t),
                0x686e44,
            );
        }
    }
    paths(m, BIKE, true);
    for line in WALKS {
        paths(m, line, false);
    }
    // Irregular stands leave long views across the meadow. Two depths of
    // overlapping foliage, not a single equally spaced row of tree cards.
    for (start, end, offset, spread) in [
        (244, 379, 21., 17.),
        (400, 581, 28., 22.),
        (623, 838, 23., 21.),
        (950, 1052, 25., 17.),
        (1086, 1275, 19., 23.),
        (1288, 1547, 24., 29.),
        (256, 393, 115., 38.),
        (469, 540, 88., 24.),
        (627, 768, 102., 45.),
        (1159, 1242, 88., 48.),
        (1348, 1495, 73., 39.),
    ] {
        let mut t = start as f32;
        while t < end as f32 {
            let seed = hash(t as i32, start);
            let d = shore(t) + offset + spread * (seed % 101) as f32 * 0.01;
            let h = 8. + ((seed >> 9) % 86) as f32 * 0.1;
            plant(m, land, t, d, h, seed, close);
            // Low thickets gather at the front, with breaks between stands.
            if offset < 40. && hash(start, (t / 19.) as i32) % 4 != 0 {
                for j in 0..3 {
                    let salt = hash(start + j, t as i32);
                    let depth = shore(t) + 16. + ((salt >> 8) % 55) as f32 * 0.1;
                    plant(
                        m,
                        land,
                        t + j as f32 * 1.3,
                        depth,
                        1.2 + (salt % 5) as f32 * 0.1,
                        salt,
                        close,
                    );
                }
            }
            t += 2.3 + (seed >> 20) as f32 * 0.0009;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scenery::{Atlas, River, TREE};

    #[test]
    fn owns_only_the_eleven_atlas_edges_including_the_landing() {
        let river = River::load();
        let mut count = 0;
        for (&cell, edges) in &river.shore {
            for &[x, z, u, v] in edges {
                let a = Vec3::new(x, HAN_LEVEL, z);
                let b = Vec3::new(u, HAN_LEVEL, v);
                let p = (a + b) * 0.5;
                if cell == ((p.x / 96.).floor() as i32, (p.z / 96.).floor() as i32)
                    && replaces(a, b)
                {
                    assert!(replaces(b, a));
                    count += 1;
                }
            }
        }
        assert_eq!(count, 11);
        for t in 231..1556 {
            let t = t as f32;
            let p = point(t, shore(t) + 0.4, 0.);
            assert!(!river.wet(p.x, p.z), "stone at {t}");
            // Same diagonal as Mesh::tinted_quad; assume high dry corners
            // even on the river side to exercise the worst interpolation.
            for step in [32., 128.] {
                let x = (p.x / step).floor() * step;
                let z = (p.z / step).floor() * step;
                let u = (p.x - x) / step;
                let v = (p.z - z) / step;
                let middle = if u < v {
                    bed(x, z + step, 25.)
                } else {
                    bed(x + step, z, 25.)
                };
                let y = bed(x, z, 25.) * (1. - u.max(v))
                    + middle * (u - v).abs()
                    + bed(x + step, z + step, 25.) * u.min(v);
                assert!(y < HAN_LEVEL, "bed at {t} / {step}: {y}");
            }
        }
        assert_eq!(bed(-3337., 5122., 20.), 20.);
    }

    #[test]
    fn bridge_and_flight_keep_the_same_dry_park_beyond_the_terrain_cutoff() {
        let atlas = Atlas {
            river: River::load(),
            ..Atlas::default()
        };
        let land = Land {
            atlas: &atlas,
            samples: vec![],
            campus: None,
            konkuk: None,
        };
        let render = |eye| {
            let mut m = Mesh::default();
            build(&mut m, &land, eye, eye);
            m
        };
        let bridge = render(Vec3::new(-1730., 17., 5120.));
        let flight = render(Vec3::new(-3350., 500., 4750.));
        assert!(render(Vec3::ZERO).vertices.is_empty());
        let trees = |mesh: &Mesh| mesh.vertices.iter().filter(|v| v.color & TREE != 0).count();
        assert!(trees(&bridge) > 150 * 8);
        assert_eq!(trees(&bridge) * 3, trees(&flight) * 2);
        assert_eq!(
            bridge.vertices.len() - trees(&bridge),
            flight.vertices.len() - trees(&flight)
        );
        let mut paving = 0.;
        for quad in bridge.vertices.chunks_exact(4) {
            if quad[0].color == 0xdcd6c2 {
                paving += Vec3::from(quad[0].position).distance(Vec3::from(quad[3].position));
            }
            for v in quad {
                let p = Vec3::from(v.position);
                assert!(p.is_finite());
                if p.y > HAN_LEVEL {
                    assert!(!atlas.river.wet(p.x, p.z), "wet {p:?}");
                }
                if v.color & TREE != 0 {
                    assert!(!near(p.with_y(TURF), &[(-3571, 4800), (-3349, 4651)], 20.));
                }
                if v.color == ASPHALT | 0x68675e || v.color == 0xc9c2ab {
                    assert!(contains(p.x, p.z), "path off lawn {p:?}");
                }
            }
        }
        assert!(paving > 1320.);
    }
}
