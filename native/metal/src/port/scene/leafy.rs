//! 줄기 없이 땅에서 갈라지는 덤불. 잎가지 그림(`flora.rs`)을 단 판을 둥글게 흩어 단다.
use super::flora::{BOX_TWIGS, FINE_TWIGS, twig_uv};
use super::geometry::random;
use crate::geom::{Geometry, color};
use std::f64::consts::TAU;
use std::sync::{Arc, OnceLock};

/// 잎과 잔가지.
pub struct Crown {
    pub leaves: Arc<Geometry>,
    pub twigs: Arc<Geometry>,
}

#[derive(Default)]
struct Cards {
    positions: Vec<f64>,
    normals: Vec<f64>,
    uvs: Vec<f64>,
    colors: Vec<f64>,
    faces: Vec<usize>,
}
/// 판 하나. `side`와 `up`은 판의 두 변이고 그림의 `foot` 높이가 `at`에 온다.
struct Card {
    at: [f64; 3],
    side: [f64; 3],
    up: [f64; 3],
    foot: f64,
    normal: [f64; 3],
    cell: usize,
    flip: bool,
    tone: [f64; 3],
}
impl Cards {
    /// `aspect`는 심을 때의 높이와 너비의 비다.
    fn push(&mut self, c: &Card, aspect: f64) {
        let start = self.positions.len() / 3;
        for (u, v) in [(0., 0.), (1., 0.), (1., 1.), (0., 1.)] {
            let p: [f64; 3] = std::array::from_fn(|k| c.side[k] * (u - 0.5) + c.up[k] * (v - c.foot));
            self.positions.extend([c.at[0] + p[0], c.at[1] + p[1] / aspect, c.at[2] + p[2]]);
            self.normals.extend(c.normal);
            let u = if c.flip { 1. - u } else { u };
            self.uvs.extend(twig_uv(c.cell, u, v));
            self.colors.extend(c.tone);
        }
        self.faces.extend([start, start + 1, start + 2, start, start + 2, start + 3]);
    }
    fn finish(self) -> Arc<Geometry> {
        Arc::new(Geometry::from_lists(&self.faces, &self.positions, Some(&self.normals), Some(&self.uvs), Some(&self.colors)).bound())
    }
}

/// 땅에서 여러 갈래로 뻗는 덤불. 너비와 높이가 1이고, 심을 때의 비는 0.5쯤으로 본다.
/// 모양은 사진으로 잰 것이 아니라 선로가의 흔한 떨기나무를 본뜬 어림이다.
fn build_bush(evergreen: bool, distant: bool) -> Crown {
    const ASPECT: f64 = 0.5;
    let rng = random(1307. + 2. * f64::from(u8::from(evergreen)) + f64::from(u8::from(distant)));
    let base = color(if evergreen { 0x506a49 } else { 0x66803f });
    let cells = if evergreen { BOX_TWIGS } else { FINE_TWIGS };
    let mut sets = [Cards::default(), Cards::default()];
    let (stems, tufts) = if distant { (9, 7) } else { (26, 34) };
    for i in 0..stems + tufts {
        let stem = i < stems;
        let (k, n) = if stem { (i, stems) } else { (i - stems, tufts) };
        let far = ((k as f64 + 0.5) / n as f64).sqrt();
        let (s, c) = (i as f64 * 2.39996 + rng.next() * 0.8).sin_cos();
        let dome = ASPECT * (1. - 0.75 * far * far).sqrt();
        // 줄기는 땅에서 바깥으로 기울어 뻗고, 나머지 잎가지는 둥근 겉을 메운다.
        let (at, up, size) = if stem {
            let foot = [c * far * 0.16, 0., s * far * 0.16];
            let reach = [c * far * 0.44 - foot[0], dome * (0.85 + 0.25 * rng.next()), s * far * 0.44 - foot[2]];
            (foot, unit(reach), reach.map(|v| v * v).iter().sum::<f64>().sqrt() * 1.12)
        } else {
            let lift = dome * (0.25 + 0.5 * rng.next()) / ASPECT;
            let up = unit([c * far + (rng.next() - 0.5) * 0.7, 0.55, s * far + (rng.next() - 0.5) * 0.7]);
            ([c * far * 0.34, lift, s * far * 0.34], up, if distant { 0.42 } else { 0.27 } * (0.75 + 0.5 * rng.next()))
        };
        let any = unit(cross(up, if up[1].abs() < 0.9 { [0., 1., 0.] } else { [1., 0., 0.] }));
        let other = cross(up, any);
        let (q, p) = (rng.next() * TAU).sin_cos();
        let side: [f64; 3] = std::array::from_fn(|k| (any[k] * p + other[k] * q) * size);
        let face = unit([c * far, 0.75, s * far]);
        let normal = unit([face[0], face[1] * ASPECT, face[2]]);
        let light = (if stem { 0.62 } else { 0.86 }) * (0.8 + 0.4 * rng.next());
        let flip = rng.next() < 0.5;
        for (row, cards) in sets.iter_mut().enumerate() {
            // 잎이 지면 땅에서 뻗은 줄기만 남는다.
            if row == 1 && !stem {
                continue;
            }
            let tone = if row == 0 { [base.r, base.g, base.b].map(|c| c * light) } else { [0.62 + 0.4 * light; 3] };
            let foot = if stem { 0.02 } else { 0.35 };
            cards.push(&Card { at, side, up: up.map(|v| v * size), foot, normal, cell: if row == 0 { cells[i % 2] } else { cells[2] }, flip, tone }, ASPECT);
        }
    }
    let [leaves, twigs] = sets.map(Cards::finish);
    Crown { leaves, twigs }
}
pub fn bush(evergreen: bool, distant: bool) -> &'static Crown {
    static CACHE: [[OnceLock<Crown>; 2]; 2] = [const { [const { OnceLock::new() }; 2] }; 2];
    CACHE[usize::from(evergreen)][usize::from(distant)].get_or_init(|| build_bush(evergreen, distant))
}

fn unit([x, y, z]: [f64; 3]) -> [f64; 3] {
    let l = (x * x + y * y + z * z).sqrt().max(1e-9);
    [x / l, y / l, z / l]
}
fn cross([x, y, z]: [f64; 3], [a, b, c]: [f64; 3]) -> [f64; 3] {
    [y * c - z * b, z * a - x * c, x * b - y * a]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bushes_grow_from_the_ground() {
        for (evergreen, distant) in [(false, false), (false, true), (true, false), (true, true)] {
            let Crown { leaves, twigs } = bush(evergreen, distant);
            assert!(leaves.indices.len() / 3 <= if distant { 32 } else { 120 });
            for v in leaves.vertices.iter().chain(&twigs.vertices) {
                let [x, y, z] = v.position;
                assert!(x.hypot(z) < 0.95 && (-0.6..1.6).contains(&y), "{evergreen} {distant} {:?}", v.position);
            }
        }
    }
}
