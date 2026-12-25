//! 승객과 독립적으로 공유하는 소지품. 길이는 m, 각도는 rad. 손 또는 옷에 닿는 월드 좌표와
//! +Z가 향할 yaw를 넘긴다. 반환값은 회전 전 배치에 필요한 폭·높이·깊이의 상한이다.
//! 사람의 자세·이동은 호출자가 소유한다. 같은 사람의 기존 가방과 겹쳐 두지 않는다.
use super::{Arc, Batch, Geometry, LazyLock, Lod, Mat, Matrix4, Vector3, js, v3};

mod fabric;
mod stroller;

type Point = [f64; 3];
type Palette = [u32; 3];
const X: Point = [1., 0., 0.];
const Y: Point = [0., 1., 0.];
const Z: Point = [0., 0., 1.];

fn cross([x, y, z]: Point, [a, b, c]: Point) -> Point {
    [y * c - z * b, z * a - x * c, x * b - y * a]
}

fn unit(v: Point) -> Point {
    let length = v.iter().map(|x| x * x).sum::<f64>().sqrt();
    debug_assert!(length > 1e-10);
    v.map(|x| x / length)
}

fn rounded(x: f64) -> f64 {
    x.signum() * x.abs().sqrt()
}

#[derive(Default)]
struct Mesh {
    xyz: Vec<f64>,
    indices: Vec<usize>,
}

impl Mesh {
    // 단면의 첫 점은 +Z이고 다음 점은 +X 쪽이다. 아래에서 위로 잇고
    // 끝면의 법선만 분리한다. 옆면의 이음선에서는 양쪽이 같은 정점을 쓴다.
    fn loft(&mut self, rows: usize, sides: usize, caps: [bool; 2], sample: impl Fn(usize, usize, f64) -> Point) {
        let start = self.xyz.len() / 3;
        for r in 0..rows {
            for i in 0..sides {
                let a = std::f64::consts::TAU * i as f64 / sides as f64;
                self.xyz.extend(sample(r, i, a));
                if r + 1 < rows {
                    let left = start + r * sides + i;
                    let right = start + r * sides + (i + 1) % sides;
                    self.indices.extend([left, right, right + sides, right + sides, left + sides, left]);
                }
            }
        }
        for (top, close) in caps.into_iter().enumerate() {
            if !close {
                continue;
            }
            let offset = 3 * (start + top * (rows - 1) * sides);
            let first = self.xyz.len() / 3;
            let middle = first + sides;
            let mut p = [0.; 3];
            for i in 0..sides {
                for (j, center) in p.iter_mut().enumerate() {
                    let v = self.xyz[offset + 3 * i + j];
                    *center += v / sides as f64;
                    self.xyz.push(v);
                }
                let (a, b) = (first + i, first + (i + 1) % sides);
                self.indices.extend(if top == 1 { [middle, a, b] } else { [middle, b, a] });
            }
            self.xyz.extend(p);
        }
    }

    // 끈의 폭과 두께를 따로 두며 굽은 길에서는 접선과 직교하는 타원 단면을 이어 간다.
    fn tube(&mut self, path: &[Point], pole: Point, a: f64, b: f64, n: usize, caps: bool) {
        let sections: Vec<_> = path
            .iter()
            .enumerate()
            .map(|(i, &center)| {
                let from = path[i.saturating_sub(1)];
                let to = path[(i + 1).min(path.len() - 1)];
                let dir = unit(std::array::from_fn(|j| to[j] - from[j]));
                let across = unit(cross(dir, pole));
                (center, cross(across, dir), across)
            })
            .collect();
        self.loft(path.len(), n, [caps; 2], |r, _, t| {
            let (p, u, v) = sections[r];
            std::array::from_fn(|j| p[j] + a * js::cos(t) * u[j] + b * js::sin(t) * v[j])
        });
    }
    fn rod(&mut self, path: &[Point], pole: Point, radius: f64, n: usize, caps: bool) {
        self.tube(path, pole, radius, radius, n, caps);
    }
    fn finish(self) -> Arc<Geometry> {
        Arc::new(
            Geometry::from_lists(&self.indices, &self.xyz, None, None, None)
                .compute_vertex_normals()
                .bound(),
        )
    }
}

type Layers = [Mesh; 3];
type Shared = [Arc<Geometry>; 3];

fn make(builder: fn(bool) -> Layers, near: bool) -> Shared {
    builder(near).map(Mesh::finish)
}

fn place(b: &Batch, p: Vector3, yaw: f64, shapes: &Shared, colors: Palette) {
    let pose = *Matrix4::new().make_rotation_y(yaw).set_position(p.x, p.y, p.z);
    for (shape, tone) in shapes.iter().zip(colors) {
        if !shape.indices.is_empty() {
            b.add(shape, Mat::BASE, &pose, tone);
        }
    }
}

fn color(seed: u32, palette: &[Palette]) -> Palette {
    palette[seed as usize % palette.len()]
}

/// 등판 중심이 p. +Z는 등에서 멀어지는 쪽이다. 0.38 × 0.51 × 0.50 m에 어깨끈 포함.
/// +Z를 보는 승객의 경우 backpack(b, 등판, 승객각 + PI, seed, lod).
pub fn backpack(b: &Batch, p: Vector3, yaw: f64, seed: u32, lod: Lod) -> Vector3 {
    static NEAR: LazyLock<Shared> = LazyLock::new(|| make(fabric::pack, true));
    static MID: LazyLock<Shared> = LazyLock::new(|| make(fabric::pack, false));
    let colors = color(
        seed,
        &[
            [0x333943, 0x1f232a, 0x9d9d96],
            [0x394861, 0x1c2331, 0x9b9b97],
            [0x815647, 0x48312d, 0xc49e67],
            [0x575d4c, 0x2f352f, 0x939186],
            [0x23252b, 0x111316, 0x777e87],
            [0x853f4a, 0x48242f, 0xada19b],
        ],
    );
    place(b, p, yaw, if lod == Lod::Near { &NEAR } else { &MID }, colors);
    v3(0.38, 0.51, 0.50)
}

/// 모아 쥔 끈 두 개 사이가 p. +Z는 넓은 면, 0.42 × 0.61 × 0.21 m.
/// 옆으로 들 때 shopping_bag(b, 손안, 승객각 + PI/2, seed, lod).
pub fn shopping_bag(b: &Batch, p: Vector3, yaw: f64, seed: u32, lod: Lod) -> Vector3 {
    static NEAR: LazyLock<Shared> = LazyLock::new(|| make(fabric::tote, true));
    static MID: LazyLock<Shared> = LazyLock::new(|| make(fabric::tote, false));
    let colors = color(
        seed,
        &[
            [0xd8c9b0, 0x55683d, 0xcb9551],
            [0x718590, 0x476442, 0xdca251],
            [0xc3b282, 0x496a30, 0xe4a35e],
            [0xaa6b50, 0x497044, 0xd3a362],
            [0xdddacd, 0x577442, 0xc99563],
            [0x556266, 0x678345, 0xc88546],
        ],
    );
    place(b, p, yaw, if lod == Lod::Near { &NEAR } else { &MID }, colors);
    v3(0.42, 0.61, 0.21)
}

/// 접은 장우산의 직선 손잡이 중심이 p. 고리 끝은 -X, 묶음띠 단추는 +Z.
/// 0.15 × 0.88 × 0.075 m. umbrella(b, 지면 위 0.76 m 이상 손안, 승객각, seed, lod).
pub fn umbrella(b: &Batch, p: Vector3, yaw: f64, seed: u32, lod: Lod) -> Vector3 {
    static NEAR: LazyLock<Shared> = LazyLock::new(|| make(fabric::umbrella, true));
    static MID: LazyLock<Shared> = LazyLock::new(|| make(fabric::umbrella, false));
    let colors = color(
        seed,
        &[
            [0x222832, 0x191a1c, 0x94999f],
            [0x394769, 0x212026, 0xb0b4b9],
            [0x722d44, 0x422929, 0xd3b577],
            [0x6e746c, 0x322a24, 0xb8ada0],
            [0x3a5157, 0x242529, 0x9ba5ad],
            [0x302b43, 0x1a1a25, 0xab9ca7],
        ],
    );
    place(b, p, yaw, if lod == Lod::Near { &NEAR } else { &MID }, colors);
    v3(0.15, 0.88, 0.075)
}

/// 접힌 유모차의 큰 두 바퀴 사이 지면이 p. +Z는 접힌 천 쪽이다.
/// 0.48 × 0.67 × 0.38 m. folded_stroller(b, 바닥, 승객각, seed, lod).
pub fn folded_stroller(b: &Batch, p: Vector3, yaw: f64, seed: u32, lod: Lod) -> Vector3 {
    static NEAR: LazyLock<Shared> = LazyLock::new(|| make(stroller::folded, true));
    static MID: LazyLock<Shared> = LazyLock::new(|| make(stroller::folded, false));
    let colors = color(
        seed,
        &[
            [0xc2a38b, 0x292a2e, 0x8b9298],
            [0x414953, 0x1f2325, 0x909497],
            [0x767972, 0x393731, 0x95958e],
            [0x56637a, 0x1e232b, 0x8b949b],
            [0x865963, 0x27232b, 0x959296],
            [0x8e8b86, 0x28282c, 0x909090],
        ],
    );
    place(b, p, yaw, if lod == Lod::Near { &NEAR } else { &MID }, colors);
    v3(0.48, 0.67, 0.38)
}

#[cfg(test)]
pub(super) fn samples(test: &mut impl FnMut(&str, usize, &dyn Fn(&Batch, Vector3, f64, u32, Lod) -> Vector3)) {
    test("Bag-backpack", 600, &backpack);
    test("Bag-shopping", 600, &shopping_bag);
    test("Bag-umbrella", 600, &umbrella);
    test("Bag-stroller", 1200, &folded_stroller);
}

#[cfg(test)]
mod tests;
