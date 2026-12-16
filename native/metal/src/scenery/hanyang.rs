use super::{CAST, Frame, GRAIN, Mesh, REFLECT, Route, STEEL, Stop, block, hash, tree};
use glam::Vec3;
use std::sync::OnceLock;

type BoxPart = ([f32; 3], [f32; 3], u32);
type Sweep = (f32, f32, Vec<[f32; 2]>, u32);

pub(super) fn station(m: &mut Mesh, route: &Route, stop: &Stop) {
    let data = if route.dir > 0 {
        include_str!(concat!(env!("OUT_DIR"), "/station-1.json"))
    } else {
        include_str!(concat!(env!("OUT_DIR"), "/station--1.json"))
    };
    let (boxes, sweeps): (Vec<BoxPart>, Vec<Sweep>) =
        serde_json::from_str(data).expect("exported station shell");
    let sample = |d| route.sample(stop.d + d);
    for ([d, x, y], size, colour) in boxes {
        block(m, sample(d), [x, y, 0.], size, colour);
    }
    for (start, end, profile, colour) in sweeps {
        let count = ((end - start) / 2.5).ceil() as usize;
        let mut a = sample(start);
        for i in 1..=count {
            let b = sample(start + (end - start) * i as f32 / count as f32);
            let at = |f: Frame, [x, y]: [f32; 2]| f.at(x, y, 0.);
            for pair in profile.windows(2) {
                m.quad(
                    at(a, pair[0]),
                    at(b, pair[0]),
                    at(b, pair[1]),
                    at(a, pair[1]),
                    colour,
                );
            }
            a = b;
        }
    }
}

pub(super) fn patch(x: f32, z: f32) -> bool {
    (5728.0..=5920.).contains(&x) && (896.0..=1280.).contains(&z)
}

pub(super) fn ground(x: f32, z: f32, base: f32) -> f32 {
    const MAP: &[u8; 97 * 193 * 8] = include_bytes!(concat!(env!("OUT_DIR"), "/hill.bin"));
    let cell = |i: usize, j: usize| {
        let k = (j * 97 + i) * 8;
        let rise = f32::from_le_bytes(MAP[k..k + 4].try_into().unwrap());
        let weight = f32::from_le_bytes(MAP[k + 4..k + 8].try_into().unwrap());
        base + (rise - weight * base).max(0.)
    };
    let (u, v) = ((x - 5728.) * 0.5, (z - 896.) * 0.5);
    let (i, j) = ((u as usize).min(95), (v as usize).min(191));
    let (u, v) = (u - i as f32, v - j as f32);
    if u + v <= 1. {
        (1. - u - v) * cell(i, j) + u * cell(i + 1, j) + v * cell(i, j + 1)
    } else {
        (u + v - 1.) * cell(i + 1, j + 1) + (1. - v) * cell(i + 1, j) + (1. - u) * cell(i, j + 1)
    }
}

type Lane = ([f32; 4], [f32; 8]);
fn lanes() -> &'static [Lane] {
    static LANES: OnceLock<Vec<Lane>> = OnceLock::new();
    LANES.get_or_init(|| {
        serde_json::from_str(include_str!(concat!(env!("OUT_DIR"), "/wangsimni.json"))).unwrap()
    })
}

pub(super) fn road(row: &mut [f32; 16]) {
    if let Some((_, adjusted)) = lanes().iter().find(|(p, _)| row[..4] == *p) {
        row[..8].copy_from_slice(adjusted);
    }
}

// The hillside DEM contains the tops of buildings. Set both one-way
// carriageways to one estimated grade west of the platform, blending
// back to the original elevation at the limits of the fine mesh.
fn street_cut(x: f32, z: f32, h: f32) -> f32 {
    let mut distance = f32::INFINITY;
    for (_, [a, b, u, v, width, ..]) in lanes() {
        let dx = u - a;
        let dz = v - b;
        let t = (((x - a) * dx + (z - b) * dz) / (dx * dx + dz * dz)).clamp(0., 1.);
        distance = distance.min((x - a - t * dx).hypot(z - b - t * dz) - width * 0.5);
    }
    // A sidewalk edge can sample a vertex one full grid diagonal away.
    let clear = 2.66 + 2.0 * std::f32::consts::SQRT_2;
    let strength = ((clear + 2.5 - distance) / 2.5).clamp(0., 1.)
        * ((x - 5728.) / 12.).clamp(0., 1.)
        * ((1280. - z) / 24.).clamp(0., 1.);
    let grade = 19.65 - (z - 1140.) * 0.012;
    h + (grade - h) * strength
}

// Use the same triangles for visible terrain, tree roots and the paving
// instead of consulting the nearest track separately at every vertex.
pub(super) struct Hill(Vec<f32>);
type Building = ([f32; 4], Vec<[f32; 2]>, Vec<[usize; 3]>);
type Campus = (Vec<Building>, Vec<[f32; 6]>, Vec<[f32; 2]>);

impl Hill {
    pub(super) fn new(base: impl Fn(f32, f32) -> f32) -> Self {
        let coarse: Vec<_> = (0..7 * 13)
            .map(|i| base(5728. + (i % 7) as f32 * 32., 896. + (i / 7) as f32 * 32.))
            .collect();
        let mut points = Vec::with_capacity(97 * 193);
        for j in 0..193 {
            for i in 0..97 {
                let x = 5728. + i as f32 * 2.;
                let z = 896. + j as f32 * 2.;
                let k = (j / 16).min(11) * 7 + (i / 16).min(5);
                let u = (i - (k % 7) * 16) as f32 / 16.;
                let v = (j - (k / 7) * 16) as f32 / 16.;
                let h = (1. - v) * ((1. - u) * coarse[k] + u * coarse[k + 1])
                    + v * ((1. - u) * coarse[k + 7] + u * coarse[k + 8]);
                points.push(street_cut(x, z, ground(x, z, h)));
            }
        }
        Self(points)
    }
    pub(super) fn height(&self, x: f32, z: f32) -> f32 {
        let u = ((x - 5728.) * 0.5).clamp(0., 96.);
        let v = ((z - 896.) * 0.5).clamp(0., 192.);
        let (i, j) = ((u as usize).min(95), (v as usize).min(191));
        let (u, v) = (u - i as f32, v - j as f32);
        let k = j * 97 + i;
        let p = &self.0;
        if u >= v {
            (1. - u) * p[k] + (u - v) * p[k + 1] + v * p[k + 98]
        } else {
            (1. - v) * p[k] + (v - u) * p[k + 97] + u * p[k + 98]
        }
    }
    pub(super) fn landscape(&self, m: &mut Mesh) {
        static DATA: OnceLock<Campus> = OnceLock::new();
        let (sites, walks, trees) = DATA.get_or_init(|| {
            serde_json::from_str(include_str!(concat!(env!("OUT_DIR"), "/campus.json"))).unwrap()
        });
        for site in sites {
            self.building(m, site)
        }
        for row in walks {
            self.walk(m, *row)
        }
        for &[x, z] in trees {
            let y = self.height(x, z);
            let offset = x - 5791.3 - (z - 1036.) * 0.127;
            if offset.abs() < 14. && y < 31. {
                continue;
            }
            let seed = hash(x as i32, z as i32);
            let base = Vec3::new(x, y, z);
            let h = if seed % 4 == 0 {
                1.45
            } else {
                5.1 + (seed % 31) as f32 * 0.1
            };
            tree(m, base, h, seed, true);
            if h > 3. {
                m.beam(
                    base - Vec3::Y * 0.4,
                    base + Vec3::Y * h * 0.4,
                    0.15,
                    0.15,
                    0x554939,
                );
            }
        }
    }
    fn building(&self, m: &mut Mesh, ([x, z, height, floors], ring, faces): &Building) {
        let top = self.height(*x, *z) + height;
        let roof = |[x, z]: [f32; 2]| Vec3::new(x, top, z);
        for &[i, j, k] in faces {
            m.quad(
                roof(ring[i]),
                roof(ring[j]),
                roof(ring[k]),
                roof(ring[k]),
                0x738980,
            );
        }
        let seed = hash(*x as i32, *z as i32);
        let tone = [0xe3dbce, 0xc3aca0, 0xc6c6b9, 0xd6c4ad][seed as usize % 4];
        for (i, &a) in ring.iter().enumerate() {
            let b = ring[(i + 1) % ring.len()];
            let floor = self
                .height(a[0], a[1])
                .min(self.height(b[0], b[1]))
                .min(top - height)
                - 2.;
            let (a, b) = (roof(a), roof(b));
            let len = a.distance(b);
            if len < 0.02 {
                continue;
            }
            let dir = (b - a) / len;
            let normal = dir.cross(Vec3::Y);
            m.quad(a, b, b.with_y(floor), a.with_y(floor), CAST | tone);
            m.beam(a, b, 0.34, 0.42, 0xd3cec3);
            if len < 3. {
                continue;
            }
            let bays = (len / 3.5).round().max(1.) as usize;
            let story = height / floors;
            for j in 0..*floors as usize {
                let y = top - story * (j as f32 + 0.52);
                let h = story * 0.28;
                for k in 0..bays {
                    let p = a.lerp(b, (k as f32 + 0.5) / bays as f32).with_y(y) + normal * 0.04;
                    if self.height(p.x, p.z) > y - h {
                        continue;
                    }
                    let half = dir * (len / bays as f32 * 0.36);
                    let high = Vec3::Y * h;
                    let tint = match hash(seed as i32, j as i32 * 31 + k as i32) % 13 {
                        0 => 0x987e60,
                        1..=4 => 0x637379,
                        _ => 0x344c5b,
                    };
                    m.quad(
                        p - half - high,
                        p + half - high,
                        p + half + high,
                        p - half + high,
                        REFLECT | tint,
                    );
                    m.beam(p - half - high, p + half - high, 0.32, 0.11, 0xc9c6b9);
                    m.beam(p - high, p + high, 0.07, 0.07, STEEL);
                    m.beam(p - half + high, p + half + high, 0.22, 0.12, 0x7e8080);
                }
            }
        }
    }
    fn walk(&self, m: &mut Mesh, [x, z, u, v, width, kind]: [f32; 6]) {
        let origin = Vec3::new(x, 0., z);
        let delta = Vec3::new(u - x, 0., v - z);
        let count = (delta.length() / if kind < 0. { 0.38 } else { 0.85 }).ceil() as usize;
        let f = delta.normalize();
        let r = f.cross(Vec3::Y);
        let edge = |i: usize, s: f32| {
            let p = origin + delta * (i as f32 / count as f32) + r * (width * s);
            p.with_y(self.height(p.x, p.z) + 0.13)
        };
        for i in 0..count {
            let (a, b, c, d) = (
                edge(i, -0.5),
                edge(i + 1, -0.5),
                edge(i + 1, 0.5),
                edge(i, 0.5),
            );
            if kind < 0. {
                let top = a.y.max(b.y).max(c.y).max(d.y) + 0.05;
                let bottom = a.y.min(b.y).min(c.y).min(d.y) - 0.25;
                m.cuboid(
                    ((a + c) * 0.5).with_y((top + bottom) * 0.5),
                    r,
                    Vec3::Y,
                    f,
                    Vec3::new(width, top - bottom, delta.length() / count as f32 + 0.005),
                    CAST | 0xe0dfd9,
                );
                for s in [-0.44, 0.44] {
                    let p = edge(i, s);
                    if i % 4 == 0 {
                        m.beam(p, p + Vec3::Y, 0.06, 0.06, STEEL)
                    }
                    m.beam(p + Vec3::Y, edge(i + 1, s) + Vec3::Y, 0.065, 0.065, STEEL);
                }
            } else {
                m.quad(
                    a,
                    b,
                    c,
                    d,
                    if kind > 0. {
                        GRAIN | 0x626466
                    } else {
                        0xb4a696
                    },
                );
            }
        }
    }
}

pub(super) fn sidewalk(m: &mut Mesh, a: Vec3, b: Vec3, right: Vec3, width: f32) {
    // Only the outside curb on the pair of one-way carriageways.
    let curb = right * (width * 0.5 + 0.1);
    let edge = curb + right * 2.56;
    let up = Vec3::Y * 0.17;
    m.quad(
        a + curb + up,
        b + curb + up,
        b + edge + up,
        a + edge + up,
        0xb9aca0,
    );
    m.beam(a + curb, b + curb, 0.21, 0.37, 0xc2c2bb);
    let guide = curb + right * 1.55 + up;
    m.beam(a + guide, b + guide, 0.29, 0.024, 0xd3a344);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn campus_covers_north_throat_without_raising_road_or_viaduct() {
        assert!(ground(5788., 995., 19.6) > 31.);
        assert!(ground(5820., 1140., 20.) > 30.);
        assert_eq!(ground(5791., 1140., 20.), 20.);
        assert_eq!(ground(5820., 1250., 20.), 20.);
        let mut row = [0.; 16];
        row[..4].copy_from_slice(&[5805.3, 1255.6, 5799.6, 1208.5]);
        road(&mut row);
        assert_eq!(row[6], 3.);
        assert!(row[0] + row[4] * 0.5 + 2.66 < 5808.);
    }

    #[test]
    fn opposite_carriageways_share_a_grade_and_clear_the_hill() {
        let hill = Hill::new(|_, _| 35.);
        for (_, [x, z, u, v, w, ..]) in lanes() {
            if !(*z > 1060. && *z < 1256. && *v > 1060. && *v < 1256.) {
                continue;
            }
            let length = (u - x).hypot(v - z);
            for k in 0..=10 {
                let t = k as f32 / 10.;
                let y = hill.height(*x, *z) * (1. - t) + hill.height(*u, *v) * t;
                for q in [-w * 0.5, 0., w * 0.5 + 2.66] {
                    let point = hill.height(
                        x + (u - x) * t - (v - z) * q / length,
                        z + (v - z) * t + (u - x) * q / length,
                    );
                    assert!(point < y + 0.19, "{x},{z} lane at {t}: {point} above {y}");
                }
            }
        }
    }
}
