//! 서울 가로수. 밑동 (0,0,0), +Y 위. 목질부와 잎에 같은 (너비, 높이, 깊이) 배율을 준다.
//! 두 표면 모두 무늬 없는 정점색을 쓴다. 잎의 색은 생육기 기준이다.
//! 미아사거리·신길벚꽃거리 사진(서울연구원 05C01304Db6000, 06T02502Dd40000,
//! 06T02503Dd40000), 문성로와 송정제방길(서울시 893410, 2009485)의 윤곽을 참고한
//! 대표형이다. 개별 나무의 위치, 수종 판정이나 가지별 실측값을 뜻하지 않는다.
use crate::geom::{Geometry, color};
use std::f64::consts::TAU;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Species {
    Ginkgo,
    Plane,
    Cherry,
    Zelkova,
    Pine,
}

pub struct Tree {
    pub wood: Arc<Geometry>,
    pub leaves: Option<Arc<Geometry>>,
}

type Point = [f64; 3];

/// 가지 끝의 작은 수관 중심과 가로·세로 반경. 맨 뒤가 줄기 끝이다.
#[derive(Clone, Copy)]
pub struct Head(pub Point, pub f64, pub f64);

struct Habit {
    /// 지면 위 굵기와 첫 갈림, 그 위의 두 굽이. 반지름은 수관 너비에 대한 비율이다.
    radius: f64,
    forks: [Point; 3],
    heads: [Head; 6],
    bark: [u32; 3],
    green: u32,
}

impl Species {
    #[cfg(test)]
    const ALL: [Self; 5] = [Self::Ginkgo, Self::Plane, Self::Cherry, Self::Zelkova, Self::Pine];

    /// 잎을 다는 자리(`leafy.rs`).
    pub fn heads(self) -> [Head; 6] {
        self.habit().heads
    }

    fn habit(self) -> Habit {
        match self {
            // 같은 축을 따라 위로 들린 가지. 아랫단이 넓은 타원형.
            Self::Ginkgo => Habit {
                radius: 0.033,
                forks: [[0.008, 0.355, -0.010], [0.016, 0.502, 0.014], [-0.012, 0.684, 0.027]],
                heads: [
                    Head([-0.262, 0.557, 0.067], 0.190, 0.189),
                    Head([0.193, 0.563, -0.176], 0.195, 0.197),
                    Head([0.087, 0.658, 0.208], 0.223, 0.196),
                    Head([-0.126, 0.733, -0.154], 0.204, 0.173),
                    Head([0.186, 0.778, 0.061], 0.152, 0.130),
                    Head([-0.043, 0.871, 0.020], 0.207, 0.129),
                ],
                bark: [0x51483b, 0x867962, 0x655d4c],
                green: 0x829b37,
            },
            // 전정한 양버즘. 낮은 Y자 갈림 위에 굵은 마디를 남기고 수관 아랫면을 맞춘다.
            Self::Plane => Habit {
                radius: 0.039,
                forks: [[0.015, 0.278, 0.008], [0.092, 0.405, -0.013], [0.154, 0.570, 0.007]],
                heads: [
                    Head([-0.272, 0.576, -0.038], 0.187, 0.181),
                    Head([-0.124, 0.590, 0.184], 0.219, 0.190),
                    Head([0.084, 0.584, -0.195], 0.213, 0.191),
                    Head([0.235, 0.616, 0.139], 0.186, 0.211),
                    Head([-0.166, 0.816, -0.012], 0.266, 0.176),
                    Head([0.183, 0.827, 0.038], 0.252, 0.173),
                ],
                bark: [0x70604a, 0xd1c6a3, 0x999679],
                green: 0x658733,
            },
            // 왕벚. 기울어진 짧은 줄기와 길이가 다른 곁가지, 수평으로 뻗었다가 들리는 끝.
            Self::Cherry => Habit {
                radius: 0.029,
                forks: [[-0.053, 0.265, 0.015], [-0.112, 0.397, -0.032], [-0.095, 0.645, -0.027]],
                heads: [
                    Head([0.285, 0.567, -0.066], 0.170, 0.170),
                    Head([0.044, 0.552, 0.252], 0.188, 0.147),
                    Head([-0.306, 0.661, 0.073], 0.154, 0.163),
                    Head([-0.068, 0.681, -0.257], 0.180, 0.149),
                    Head([0.137, 0.760, 0.045], 0.202, 0.146),
                    Head([-0.107, 0.843, 0.061], 0.202, 0.157),
                ],
                bark: [0x3f302c, 0x91736a, 0x5f4940],
                green: 0x658745,
            },
            // 느티나무. 한 곳에서 갈라지는 긴 주지가 부채처럼 벌어지고 윗면은 둥글다.
            Self::Zelkova => Habit {
                radius: 0.027,
                forks: [[-0.009, 0.245, 0.015], [0.022, 0.317, 0.005], [0.058, 0.497, -0.027]],
                heads: [
                    Head([-0.303, 0.673, -0.061], 0.160, 0.154),
                    Head([0.192, 0.659, 0.237], 0.161, 0.160),
                    Head([-0.119, 0.774, 0.220], 0.196, 0.176),
                    Head([0.271, 0.764, -0.088], 0.179, 0.160),
                    Head([-0.084, 0.759, -0.225], 0.212, 0.156),
                    Head([-0.022, 0.866, 0.008], 0.201, 0.134),
                ],
                bark: [0x605744, 0xa39a80, 0x827966],
                green: 0x709448,
            },
            // 소나무. 높은 첫 가지, 붉은 굽이 위에 바깥쪽으로 치우친 편평한 층.
            Self::Pine => Habit {
                radius: 0.029,
                forks: [[0.085, 0.526, -0.013], [-0.014, 0.634, 0.033], [0.051, 0.742, 0.024]],
                heads: [
                    Head([0.313, 0.606, 0.024], 0.151, 0.068),
                    Head([-0.023, 0.668, -0.258], 0.191, 0.074),
                    Head([-0.281, 0.699, 0.051], 0.177, 0.072),
                    Head([0.056, 0.751, 0.201], 0.168, 0.066),
                    Head([0.205, 0.806, -0.101], 0.186, 0.080),
                    Head([-0.063, 0.893, 0.019], 0.242, 0.107),
                ],
                bark: [0x493933, 0xa55d39, 0x80472e],
                green: 0x365d3c,
            },
        }
    }
}

fn sub(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn offset(a: Point, b: Point, t: f64) -> Point {
    [a[0] + t * b[0], a[1] + t * b[1], a[2] + t * b[2]]
}
fn mix(a: Point, b: Point, t: f64) -> Point {
    offset(a, sub(b, a), t)
}
fn unit([x, y, z]: Point) -> Point {
    let l = (x * x + y * y + z * z).sqrt();
    [x / l, y / l, z / l]
}
fn cross([x, y, z]: Point, [a, b, c]: Point) -> Point {
    [y * c - z * b, z * a - x * c, x * b - y * a]
}
fn ray(angle: f64) -> Point {
    let (s, c) = angle.sin_cos();
    [c, 0., s]
}

#[derive(Default)]
struct Mesh {
    positions: Vec<f64>,
    colors: Vec<f64>,
    faces: Vec<usize>,
}
impl Mesh {
    fn finish(self) -> Arc<Geometry> {
        Arc::new(
            Geometry::from_lists(&self.faces, &self.positions, None, None, Some(&self.colors)).compute_vertex_normals().bound(),
        )
    }

    fn point(&mut self, p: Point, tone: u32, light: f64) -> usize {
        let id = self.positions.len() / 3;
        self.positions.extend(p);
        let c = color(tone);
        self.colors.extend([c.r * light, c.g * light, c.b * light]);
        id
    }

    fn belt(&mut self, a: usize, b: usize, count: usize) {
        for i in 0..count {
            let j = (i + 1) % count;
            self.faces.extend([a + i, a + j, b + j, a + i, b + j, b + i]);
        }
    }

    fn fan(&mut self, start: usize, count: usize, apex: usize, up: bool) {
        for i in 0..count {
            let (a, b) = (start + i, start + (i + 1) % count);
            self.faces.extend(if up { [a, b, apex] } else { [b, a, apex] });
        }
    }

    fn lid(&mut self, start: usize, count: usize, up: bool) {
        for i in 1..count - 1 {
            let j = start + i;
            self.faces.extend(if up { [start, j, j + 1] } else { [start, j + 1, j] });
        }
    }
}

/// Ring columns follow the grain up the trunk. On planes the pale and dark
/// regions also vary along the stem, like islands of flaking bark.
fn bark(species: Species, row: usize, col: usize, seed: usize) -> (usize, f64) {
    let ridge = (col * 7 + seed) % 13;
    let patch = (row * 5 + col * 7 + row * col * 3 + seed * 11) % 17;
    match species {
        Species::Ginkgo => (if ridge < 4 { 0 } else { 2 }, 0.72 + ridge as f64 * 0.047),
        Species::Plane => ([2, 1, 1, 0, 2, 2, 1, 2, 0, 0, 2, 1, 2, 1, 2, 2, 0][patch], 0.83 + 0.024 * ridge as f64),
        Species::Cherry => (if row == 2 && col % 4 < 2 || patch < 3 { 1 } else { 0 }, 0.78 + 0.035 * ridge as f64),
        Species::Zelkova => (if patch < 4 { 1 } else { 2 }, 0.78 + 0.025 * ridge as f64),
        Species::Pine => (
            if seed == 0 && row < 3 {
                0
            } else if patch < 9 {
                1
            } else {
                2
            },
            0.76 + 0.035 * ridge as f64,
        ),
    }
}

struct Builder {
    species: Species,
    habit: Habit,
    distant: bool,
    wood: Mesh,
    leaves: Mesh,
}

impl Builder {
    /// The trunk has horizontal sections so its foot sits on the paving.
    /// For branches, form the sections perpendicular to the chord in metres.
    fn branch(&mut self, seed: usize, rings: &[(Point, f64)], tip: Option<Point>, count: usize) {
        let (end, _) = rings[rings.len() - 1];
        let mut axis = sub(tip.unwrap_or(end), rings[0].0);
        let upright = seed == 0;
        // Typical height/width ratio, used only for the thickness of limbs.
        let aspect = match self.species {
            Species::Ginkgo => 2.3,
            Species::Cherry | Species::Zelkova => 1.45,
            _ => 1.9,
        };
        axis[1] *= aspect;
        let u = if upright || axis[0].hypot(axis[2]) < 1e-8 { [1., 0., 0.] } else { unit([-axis[2], 0., axis[0]]) };
        let mut v = if upright { [0., 0., -1.] } else { unit(cross(axis, u)) };
        v[1] /= aspect;
        let mesh = &mut self.wood;
        let start = mesh.positions.len() / 3;
        for (row, &(base, radius)) in rings.iter().enumerate() {
            for k in 0..count {
                let (tone, light) = bark(self.species, row, k, seed);
                let (s, c) = (TAU * k as f64 / count as f64 + 0.31 * seed as f64).sin_cos();
                let grain = if upright && !self.distant { [1.06, 0.96, 1.0, 0.93, 1.03][k % 5] } else { 1. };
                let p = offset(offset(base, u, radius * grain * c), v, radius * grain * s);
                mesh.point(p, self.habit.bark[tone], light);
            }
            if row > 0 {
                let r = start + row * count;
                mesh.belt(r - count, r, count);
            }
        }
        mesh.lid(start, count, false);
        let last = start + (rings.len() - 1) * count;
        if let Some(p) = tip {
            let apex = mesh.point(p, self.habit.bark[2], 0.93);
            mesh.fan(last, count, apex, true);
        } else {
            mesh.lid(last, count, true);
        }
    }

    /// The two belt heights control the flat cut on the plane and the thin
    /// shelves of pine needles. Each tuft is solid, including its shaded base.
    fn tuft(&mut self, Head(mid, r, h): Head, seed: usize, main: bool) {
        let mesh = &mut self.leaves;
        let count = if self.distant {
            4
        } else if main {
            8
        } else {
            6
        };
        let tint = self.habit.green;
        let tone = [1.03, 0.79, 0.98, 1.18, 0.88, 1.08, 0.95][seed % 7];
        let (low, high, spread) = match self.species {
            Species::Ginkgo => (-0.47, 0.30, 0.79),
            Species::Plane => (-0.69, 0.62, 0.95),
            Species::Cherry => (-0.37, 0.43, 0.92),
            Species::Zelkova => (-0.22, 0.50, 0.92),
            Species::Pine => (-0.45, 0.24, 0.73),
        };
        let base = mesh.point([mid[0], mid[1] - h, mid[2]], tint, 0.47 * tone);
        let rings = if self.distant { 1 } else { 2 };
        for row in 0..rings {
            for k in 0..count {
                let wobble = ((k * 7 + seed * 5 + row * 3) % 11) as f64 * 0.1;
                let angle = TAU * k as f64 / count as f64 + seed as f64 * 2.39996;
                let mut radius = if row == 0 { r } else { r * spread };
                let mut y = if row == 0 { low } else { high };
                if self.distant {
                    // Keep the upper shoulders of the pruned crown broad.
                    y = match self.species {
                        Species::Plane if seed >= 4 => 0.695,
                        Species::Plane => 0.26,
                        _ => (low + high) / 2.,
                    };
                } else {
                    radius *= 0.83 + 0.17 * wobble;
                    y += (wobble - 0.5) * 0.30;
                }
                let pos = offset(mid, ray(-angle), radius);
                let light = (0.88 + 0.36 * y + (wobble - 0.5) * 0.25) * tone;
                mesh.point([pos[0], mid[1] + y * h, pos[2]], tint, light);
            }
        }
        let top = mesh.point([mid[0], mid[1] + h, mid[2]], tint, 1.41 * tone);
        mesh.fan(base + 1, count, base, false);
        if rings == 2 {
            mesh.belt(base + 1, base + 1 + count, count);
        }
        mesh.fan(top - count, count, top, true);
    }

    fn trunk(&mut self) {
        let [a, b, c] = self.habit.forks;
        let head = self.habit.heads[5];
        let r = self.habit.radius;
        let foot = ([0.; 3], r * 1.28);
        if self.distant {
            self.branch(0, &[foot, (a, r * 1.09), (b, r * 0.84), (c, r * 0.60)], Some(head.tip()), 3);
        } else {
            let bend = match self.species {
                Species::Pine => [0.052, 0., -0.029],
                Species::Cherry => [0.010, 0., 0.020],
                _ => [-0.003, 0., 0.005],
            };
            let lower = |t: f64| offset(mix(foot.0, a, t), bend, (t * std::f64::consts::PI).sin());
            let sections = [
                foot,
                (lower(0.10), r * 1.06),
                (lower(0.30), r),
                (lower(0.75), r * 0.92),
                (a, r * 1.01),
                (b, r * 0.77),
                (c, r * 0.53),
                (head.0, r * 0.28),
            ];
            self.branch(0, &sections, None, 13);
        }
    }

    fn limb(&mut self, id: usize, head: Head) {
        let start = self.habit.forks[[0, 0, 1, 1, 2][id]];
        let mid = head.0;
        // Separate upward, outward and pollarded growth, not just scaled crowns.
        let (reach, rise, thickness) = match self.species {
            Species::Ginkgo => (0.49, 0.39, 0.42),
            Species::Plane => (0.84, 0.38, if id == 0 { 0.78 } else { 0.53 }),
            Species::Cherry => (0.76, 0.30, 0.60),
            Species::Zelkova => (0.45, 0.54, 0.56),
            Species::Pine => (0.64, 0.19, 0.44),
        };
        let mut elbow = mix(start, mid, reach);
        elbow[1] = start[1] + rise * (mid[1] - start[1]);
        let r = self.habit.radius * thickness * (1. - 0.055 * id as f64);
        if self.distant {
            // Simplify the upper limbs to leave room for lateral branches.
            // In winter these carry the silhouette past the main tips.
            let sections = [(start, r * 1.33), (elbow, r * 0.97)];
            let n = if id < 2 { 2 } else { 1 };
            self.branch(id + 1, &sections[..n], Some(head.tip()), 3);
            if id < 4 {
                let base = mix(sections[n - 1].0, head.tip(), if id < 2 { 0.50 } else { 0.68 });
                let outward = unit([mid[0], 0., mid[2]]);
                let spread = if self.species == Species::Plane { 0.76 } else { 0.82 };
                let mut tip = offset(mid, outward, head.1 * spread);
                tip[1] += head.2 * if self.species == Species::Pine { 0.26 } else { 0.42 };
                self.branch(120 + id, &[(base, r * 0.48)], Some(tip), 3);
            }
        } else {
            let corner = mix(elbow, mid, 0.79);
            let knob = if self.species == Species::Plane { 1.09 } else { 0.53 };
            self.branch(id + 1, &[(start, r), (elbow, r * 0.71), (corner, r * knob), (mid, r * 0.32)], None, 5);
        }
    }

    fn crown(&mut self, id: usize, Head(mid, r, h): Head) {
        if self.distant {
            self.tuft(Head(mid, r * 1.04, h), id, true);
            return;
        }
        self.tuft(Head(mid, r * 0.86, h), id, true);
        let phase = id as f64 * 2.39996;
        for side in 0..3 {
            let seed = 6 + id * 3 + side;
            let a = phase + side as f64 * TAU / 3.;
            let out = ray(a);
            let mut bud = offset(mid, out, r * 0.61);
            bud[1] += h * [0.34, -0.21, 0.11][side];
            self.tuft(Head(bud, r * 0.49, h * 0.58), seed, false);
            let mut end = offset(bud, out, 0.15 * r);
            end[1] += 0.41 * h;
            if side == 0 {
                end = Head(mid, r, h).tip();
            }
            let mut node = mix(mid, bud, if side == 0 { 0.25 } else { 0.81 });
            node[1] += h * if side == 0 { 0.34 } else { 0.12 };
            let t = self.habit.radius * if self.species == Species::Plane { 0.25 } else { 0.17 };
            self.branch(seed, &[(mid, t), (node, t * 0.60)], Some(end), 4);
            for j in 0..3 {
                let fork = mix(mid, node, [0.58, 0.82, 1.][j]);
                let spread = ray(a + [0.92, -0.97, 0.14][j]);
                let mut tip = offset(fork, spread, r * [0.38, 0.40, 0.48][j]);
                tip[1] += h * [0.45, 0.32, 0.25][j];
                self.branch(24 + seed * 3 + j, &[(fork, t * 0.42)], Some(tip), 3);
            }
        }
    }
}

impl Head {
    fn tip(self) -> Point {
        [self.0[0], self.0[1] + self.2 * 0.92, self.0[2]]
    }
}

fn pair(species: Species, distant: bool) -> [Tree; 2] {
    let mut build = Builder { species, habit: species.habit(), distant, wood: Mesh::default(), leaves: Mesh::default() };
    build.trunk();
    for (i, head) in build.habit.heads.into_iter().enumerate() {
        if i < 5 {
            build.limb(i, head);
        }
        build.crown(i, head);
    }
    let wood = build.wood.finish();
    [Tree { wood: wood.clone(), leaves: None }, Tree { wood, leaves: Some(build.leaves.finish()) }]
}

/// A placement supplies its own yaw and tint. No draws, LOD changes or random
/// numbers here. The two seasons share all woody geometry down to the tips.
pub fn model(species: Species, leafy: bool, distant: bool) -> &'static Tree {
    type Seasons = std::sync::OnceLock<[Tree; 2]>;
    static CACHE: [[Seasons; 2]; 5] = [const { [const { Seasons::new() }; 2] }; 5];
    let slot = &CACHE[species as usize][usize::from(distant)];
    let pair = slot.get_or_init(|| pair(species, distant));
    &pair[usize::from(leafy || species == Species::Pine)]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn check(g: &Geometry) -> usize {
        assert!(g.has.color && g.has.normal && g.sphere.is_some());
        assert_eq!(g.indices.len() % 3, 0);
        let mut edges = HashSet::new();
        for v in &g.vertices {
            let [x, y, z] = v.position;
            assert!(x.hypot(z) <= 0.5 && (0.0..=1.0).contains(&y), "{:?}", v.position);
            assert!(v.color.iter().all(|c| (0.0..=1.0).contains(c)));
            let n = v.normal;
            assert!((n[0].hypot(n[1]).hypot(n[2]) - 1.).abs() < 1e-4);
        }
        let at = |i: u32| g.vertices[i as usize].position.map(f64::from);
        let mut volume = 0.;
        for tri in g.indices.chunks_exact(3) {
            let [a, b, c] = [at(tri[0]), at(tri[1]), at(tri[2])];
            let normal = cross(sub(b, a), sub(c, a));
            assert!(normal[0].hypot(normal[1]).hypot(normal[2]) > 1e-11, "{a:?}, {b:?}, {c:?}");
            assert!(tri.iter().any(|&i| {
                let [x, y, z] = g.vertices[i as usize].normal.map(f64::from);
                x * normal[0] + y * normal[1] + z * normal[2] > 0.
            }));
            volume += a[0] * normal[0] + a[1] * normal[1] + a[2] * normal[2];
            for j in 0..3 {
                let edge = (tri[j], tri[(j + 1) % 3]);
                assert!(edges.insert(edge));
            }
        }
        assert!(volume > 0.);
        assert!(edges.iter().all(|&(a, b)| edges.contains(&(b, a))));
        g.indices.len() / 3
    }

    #[test]
    fn species_seasons_and_geometry() {
        let lookup: fn(Species, bool, bool) -> &'static Tree = model;
        let mut unique = HashSet::new();
        for species in Species::ALL {
            for distant in [false, true] {
                let full = lookup(species, true, distant);
                let winter = lookup(species, false, distant);
                assert!(Arc::ptr_eq(&full.wood, &winter.wood));
                assert_eq!(std::ptr::eq(full, winter), species == Species::Pine);
                assert_eq!(winter.leaves.is_some(), species == Species::Pine);
                let woody = check(&full.wood);
                let green = check(full.leaves.as_ref().unwrap());
                assert_eq!((woody, green), if distant { (70, 48) } else { (852, 624) });
                for (leafy, t) in [(true, full), (false, winter)] {
                    assert!(std::ptr::eq(t, model(species, leafy, distant)));
                    unique.insert(std::ptr::from_ref(t));
                    let total = woody + if t.leaves.is_some() { green } else { 0 };
                    println!("{species:?} leafy={leafy} distant={distant} triangles={total}");
                }
            }
        }
        assert_eq!(unique.len(), 18);
    }

    #[test]
    fn feet_and_branch_tips_stay_registered() {
        for species in Species::ALL {
            let habit = species.habit();
            for distant in [false, true] {
                let t = model(species, true, distant);
                let wood = &t.wood.vertices;
                let leaf = &t.leaves.as_ref().unwrap().vertices;
                assert!(wood.iter().filter(|v| v.position[1] == 0.).count() >= 3);
                assert!(leaf.iter().all(|v| v.position[1] > 0.3));
                assert!(leaf.iter().any(|v| v.position[1] == 1.));
                for Head([x, y, z], r, h) in habit.heads {
                    let tip = Head([x, y, z], r, h).tip().map(|v| v as f32);
                    assert!(wood.iter().any(|v| v.position == tip));
                    for height in [y - h, y + h] {
                        let p = [x as f32, height as f32, z as f32];
                        assert!(leaf.iter().any(|v| v.position == p));
                    }
                }
            }
        }
    }

    fn span(tree: &Tree, angle: f32) -> f32 {
        let (s, c) = angle.sin_cos();
        let mut lo: f32 = 0.;
        let mut hi: f32 = 0.;
        for g in std::iter::once(&tree.wood).chain(tree.leaves.iter()) {
            for v in &g.vertices {
                let [x, _, z] = v.position;
                let p = c * x + s * z;
                lo = lo.min(p);
                hi = hi.max(p);
            }
        }
        hi - lo
    }

    #[test]
    fn lateral_twigs_and_pruned_shoulders_survive_distance() {
        for species in Species::ALL {
            for leafy in [true, false] {
                let near = model(species, leafy, false);
                let far = model(species, leafy, true);
                for i in 0..72 {
                    let yaw = std::f32::consts::PI * i as f32 / 72.;
                    let ratio = span(far, yaw) / span(near, yaw);
                    let tolerance = if near.leaves.is_some() { 0.12 } else { 0.20 };
                    assert!((ratio - 1.).abs() <= tolerance, "{species:?} leafy={leafy} yaw={yaw} ratio={ratio}");
                }
            }
        }
        for distant in [false, true] {
            let g = model(Species::Plane, true, distant).leaves.as_ref().unwrap();
            let mut lo: f32 = 0.;
            let mut hi: f32 = 0.;
            for t in g.indices.chunks_exact(3) {
                for j in 0..3 {
                    let [ax, ay, _] = g.vertices[t[j] as usize].position;
                    let [bx, by, _] = g.vertices[t[(j + 1) % 3] as usize].position;
                    if ay <= 0.95 && by > 0.95 {
                        let x = ax + (bx - ax) * (0.95 - ay) / (by - ay);
                        lo = lo.min(x);
                        hi = hi.max(x);
                    }
                }
            }
            assert!(hi - lo > 0.75);
        }
    }
}
