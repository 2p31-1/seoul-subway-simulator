//! Hair combed down over the forehead. The heads of the files show the whole
//! forehead of every man, while in photographs of the trains many of the
//! younger ones have a fringe. It is made of locks laid over the hair and the
//! brow of one head of `faces`, with that head's own picture on them.
//!
//! How many have one, how long and how thick it is are estimates.
use super::figure::{Grip, share_of};
use super::portrait::{Head, Layer, meet};
use super::rig::{self, V3, Zone, add, cross, dot, ease, scale, sub, unit};
use crate::geom::{ExtraData, Vertex, lerp as mix};
use seoul_math::{atan2, cos, pow, sin};
use std::f64::consts::PI;

/// One way of wearing it.
struct Fringe {
    head: usize,
    /// How far over the top of the brows it ends, in metres.
    over: f64,
    /// How far the locks turn to the side on their way down.
    sweep: f64,
    /// Where they part, in radians from the middle, if they do.
    parted: Option<f64>,
    /// How far it stands off the forehead.
    body: f64,
    /// Where the picture of that head has straight locks that end in loose
    /// hairs: from side to side, and from the roots to the tips.
    across: [f64; 2],
    down: [f64; 2],
}
const SLEEK: ([f64; 2], [f64; 2]) = ([0.37, 0.63], [0.70, 0.985]);
/// The curlier picture has no such ends; there the locks are only cut to a point.
const CURLY: ([f64; 2], [f64; 2]) = ([0.56, 0.74], [0.60, 0.82]);
const WORN: [Fringe; 5] = [
    Fringe { head: 5, over: 0.006, sweep: 0.26, parted: None, body: 0.006, across: CURLY.0, down: CURLY.1 },
    Fringe { head: 13, over: 0.002, sweep: -0.30, parted: None, body: 0.004, across: CURLY.0, down: CURLY.1 },
    Fringe { head: 19, over: 0.004, sweep: 0.34, parted: None, body: 0.004, across: SLEEK.0, down: SLEEK.1 },
    Fringe { head: 21, over: 0.007, sweep: 0.06, parted: Some(0.30), body: 0.007, across: SLEEK.0, down: SLEEK.1 },
    Fringe { head: 29, over: 0.000, sweep: -0.22, parted: None, body: 0.005, across: SLEEK.0, down: SLEEK.1 },
];

/// Even, for a ray along the middle slips through where both halves of a face meet.
const COLS: usize = 34;
const ROWS: usize = 19;
/// As far to the side as there are locks, and the span of heights looked at.
const SIDE: f64 = 1.5;
const LOW: f64 = -0.35;
/// The forehead and the front of the hair from the middle of the head: how
/// far out the skin is, and the hair where there is any.
struct Front {
    middle: V3,
    skin: [[f64; COLS]; ROWS],
    hair: [[f64; COLS]; ROWS],
}
fn way(a: f64, up: f64) -> V3 {
    [cos(up) * sin(a), sin(up), cos(up) * cos(a)]
}
fn turned(c: usize) -> f64 {
    mix(-SIDE, SIDE, c as f64 / (COLS - 1) as f64)
}
fn raised(r: usize) -> f64 {
    mix(LOW, PI / 2., r as f64 / (ROWS - 1) as f64)
}
/// 삼각형을 감싸는 공. `middle`에서 그 가운데로 가는 벡터와, 방향이 이 공을 지나려면 그 벡터와 이루어야 하는 가장 작은
/// 내적. 공이 `middle`에 가까우면 -∞라 늘 잰다. 반지름에는 `meet`의 반올림(1e-5 m보다 작다)을 크게 넘는 여유를 둔다.
fn ball(middle: V3, t: &[V3; 3]) -> (V3, f64) {
    let to: V3 = std::array::from_fn(|k| (t[0][k] + t[1][k] + t[2][k]) / 3. - middle[k]);
    let radius = t.iter().map(|p| rig::length(sub(sub(*p, middle), to))).fold(0., f64::max) * 1.01 + 1e-4;
    let far = rig::length(to);
    (to, if far > radius + 0.01 { (far * far - radius * radius).sqrt() } else { f64::NEG_INFINITY })
}
/// 방향마다 가장 먼 면까지의 거리. 공이 그 높이의 줄에 닿지 않는 삼각형과 방향이 비켜 가는 삼각형은 재지 않는다.
fn look(middle: V3, all: &[[V3; 3]]) -> [[f64; COLS]; ROWS] {
    let balls: Vec<(V3, f64)> = all.iter().map(|t| ball(middle, t)).collect();
    let mut row = vec![];
    std::array::from_fn(|r| {
        let (s, c) = (sin(raised(r)), cos(raised(r)));
        row.clear();
        // 이 높이에서 어느 쪽을 보든 내적은 이보다 크지 않다.
        let most = |to: &V3| c * (to[0] * to[0] + to[2] * to[2]).sqrt() + s * to[1];
        row.extend(balls.iter().zip(all).filter(|((to, least), _)| most(to) >= *least));
        std::array::from_fn(|c| {
            let ray = way(turned(c), raised(r));
            row.iter().filter(|((to, least), _)| dot(ray, *to) >= *least).filter_map(|(_, t)| meet(middle, ray, t)).fold(0., f64::max)
        })
    })
}
impl Front {
    fn new(head: &Head, eye: f64) -> Self {
        let middle = [0., eye + 0.036, -0.010];
        let triangles = |layer: Layer| -> Vec<[V3; 3]> {
            let g = head.sheets.iter().find(|s| s.layer == layer).map(|s| &s.mesh).expect("every head has skin and hair");
            let all = g.indices.chunks_exact(3).map(|t| [t[0], t[1], t[2]].map(|i| g.vertices[i as usize].position.map(f64::from)));
            all.filter(|t| t.iter().any(|p| p[1] > eye - 0.02 && p[2] > -0.05)).collect()
        };
        Self { middle, skin: look(middle, &triangles(Layer::Skin)), hair: look(middle, &triangles(Layer::Hair)) }
    }
    fn read(grid: &[[f64; COLS]; ROWS], a: f64, up: f64) -> f64 {
        let c = ((a + SIDE) / (2. * SIDE)).clamp(0., 1.) * (COLS - 1) as f64;
        let r = ((up - LOW) / (PI / 2. - LOW)).clamp(0., 1.) * (ROWS - 1) as f64;
        let (i, j) = ((c as usize).min(COLS - 2), (r as usize).min(ROWS - 2));
        let row = |j: usize| mix(grid[j][i], grid[j][i + 1], c - i as f64);
        mix(row(j), row(j + 1), r - j as f64)
    }
    /// How far out what is there already reaches.
    fn at(&self, a: f64, up: f64) -> f64 {
        Self::read(&self.skin, a, up).max(Self::read(&self.hair, a, up))
    }
}

/// Always the same numbers, from 0 to 1.
fn dice(lock: usize, k: usize) -> f64 {
    let v = sin(lock as f64 * 12.9898 + k as f64 * 78.233 + 1.7) * 43758.5453;
    v - v.floor()
}

/// Rows of locks one over the other, and locks in each.
const LAYERS: usize = 3;
const LOCKS: usize = 25;
/// Points along a lock and across it.
const ALONG: usize = 10;
const ACROSS: usize = 3;

impl Head {
    /// Gives the head of this number its fringe, if it has one.
    pub(super) fn comb(&mut self, head: usize) {
        let Some(f) = WORN.iter().find(|f| f.head == head) else { return };
        let of = |layer: Layer| self.sheets.iter().find(|s| s.layer == layer).map(|s| &s.mesh.vertices).expect("every head has eyes and brows");
        let eyes = of(Layer::Eyes);
        let eye = eyes.iter().map(|v| f64::from(v.position[1])).sum::<f64>() / eyes.len() as f64;
        let brow = of(Layer::Brows).iter().map(|v| f64::from(v.position[1])).fold(0., f64::max);
        let front = Front::new(self, eye);
        let hair = &mut self.sheets.iter_mut().find(|s| s.layer == Layer::Hair).expect("every head has hair").mesh;
        let (mut bones, mut weights) = (vec![], vec![]);
        for n in 0..LAYERS * LOCKS {
            let (layer, k) = (n / LOCKS, n % LOCKS);
            // The upper rows start further back and end a little higher.
            let high = layer as f64 / (LAYERS - 1) as f64;
            let from = 1.24 * (2. * (k as f64 + 0.5 + 0.5 * (layer % 2) as f64 + 0.7 * (dice(n, 0) - 0.5)) / LOCKS as f64 - 1.);
            let aside = from.abs();
            let root = mix(0.80, 1.18, high) + 0.10 * (dice(n, 1) - 0.5) - 0.25 * ease((aside - 0.6) / 0.7);
            let turn = match f.parted {
                Some(at) => (from - at).signum() * mix(0.10, 0.26, dice(n, 2)) + f.sweep,
                None => f.sweep * mix(0.6, 1.3, dice(n, 2)) + 0.16 * (dice(n, 3) - 0.5),
            };
            // Shorter over the part, longer towards the temples.
            let open = f.parted.map_or(0., |at| 0.009 * (1. - ease((from - at).abs() / 0.22)));
            let end = brow + f.over + open + 0.006 * high + 0.009 * (dice(n, 4) - 0.35) - 0.018 * ease(((from + turn).abs() - 0.90) / 0.35);
            // At the temples it lies on the hair that is there.
            let loose = 1. - ease((aside - 0.70) / 0.40);
            let mut line = [[0.; 3]; ALONG];
            let mut far = 0f64;
            for (i, p) in line.iter_mut().enumerate() {
                let s = i as f64 / (ALONG - 1) as f64;
                let a = (from + turn * pow(s, 1.4)).clamp(-1.32, 1.32);
                // Down to where it is as high as its end.
                let reach = front.at(a, 0.2);
                let tip = atan2(end - front.middle[1], reach);
                let up = mix(root, tip, s);
                let under = front.at(a, up);
                // It rises out of the hair, and falls free of the brow.
                let off = mix(-0.0025, 0.0036 + 0.0014 * layer as f64, ease(s / 0.22)) + f.body * loose * sin(PI * s) * mix(0.7, 1.2, dice(n, 5));
                far = (under + off).max(far - mix(0.0050, 0.0022, loose));
                *p = add(front.middle, scale(way(a, up), far));
            }
            let wide = mix(0.0060, 0.0098, dice(n, 6));
            let u = mix(f.across[0], f.across[1], dice(n, 7));
            let half = 0.020 * if dice(n, 8) < 0.5 { 1. } else { -1. };
            let first = hair.vertices.len() as u32;
            for i in 0..ALONG {
                let s = i as f64 / (ALONG - 1) as f64;
                let (p, out) = (line[i], unit(sub(line[i], front.middle)));
                let along = unit(sub(line[(i + 1).min(ALONG - 1)], line[i.saturating_sub(1)]));
                let side = unit(cross(along, out));
                let face = unit(cross(side, along));
                let half_wide = wide * mix(0.75, 1., ease(s / 0.3)) * mix(1., 0.10, pow(s, 2.6));
                for c in 0..ACROSS {
                    let q = c as f64 - 1.;
                    // Its edges turn in to the head.
                    let at = add(add(p, scale(side, q * half_wide)), scale(face, -0.0010 * q * q));
                    let normal = unit(add(face, scale(side, 0.45 * q)));
                    let uv = [(u + half * q) as f32, mix(f.down[0], f.down[1], s) as f32];
                    let (b, w) = share_of(Grip::Bone(rig::HEAD), at);
                    bones.extend([b[0], b[1], b[2], Zone::Hair as u8].map(f32::from));
                    weights.extend(w);
                    hair.vertices.push(Vertex { position: at.map(|v| v as f32), normal: normal.map(|v| v as f32), uv, ..Vertex::default() });
                }
            }
            for i in 0..ALONG as u32 - 1 {
                for c in 0..ACROSS as u32 - 1 {
                    let v = first + i * ACROSS as u32 + c;
                    let below = v + ACROSS as u32;
                    hair.indices.extend([v, below, v + 1, v + 1, below, below + 1]);
                }
            }
        }
        for extra in &mut hair.extra {
            let ExtraData::F32(rows) = &mut extra.data else { continue };
            match extra.name {
                "riderBones" => rows.append(&mut bones),
                "riderWeights" => rows.append(&mut weights),
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::faces;
    use super::*;

    /// 비켜 가는 삼각형을 건너뛰어도 모두 잰 것과 비트까지 같다.
    #[test]
    fn passing_over_triangles_changes_nothing() {
        let plain = |middle: V3, all: &[[V3; 3]]| -> [[f64; COLS]; ROWS] {
            std::array::from_fn(|r| {
                std::array::from_fn(|c| {
                    let ray = way(turned(c), raised(r));
                    all.iter().filter_map(|t| meet(middle, ray, t)).fold(0., f64::max)
                })
            })
        };
        for f in &WORN {
            let head = faces::head(f.head);
            for layer in [Layer::Skin, Layer::Hair] {
                let g = &head.sheets.iter().find(|s| s.layer == layer).unwrap().mesh;
                let all: Vec<[V3; 3]> = g.indices.chunks_exact(3).map(|t| [t[0], t[1], t[2]].map(|i| g.vertices[i as usize].position.map(f64::from))).collect();
                // 머리의 가운데와, 면에 거의 닿는 자리에서.
                let places = [[0., 1.62, -0.010], add(all[all.len() / 2][0], [0., 0., -0.002])];
                for middle in places.into_iter().take(if f.head == WORN[0].head { 2 } else { 1 }) {
                    let bits = |grid: [[f64; COLS]; ROWS]| grid.map(|row| row.map(f64::to_bits));
                    assert!(bits(look(middle, &all)) == bits(plain(middle, &all)), "{} {layer:?}", f.head);
                }
            }
        }
    }

    /// The eyes stay free, and no lock goes into the head but at its root.
    #[test]
    fn fringes_lie_on_the_forehead() {
        for f in &WORN {
            let bare = faces::head(f.head);
            let mut head = faces::head(f.head);
            assert!(!bare.woman && !bare.senior);
            head.comb(f.head);
            let of = |h: &Head, layer: Layer| h.sheets.iter().find(|s| s.layer == layer).unwrap().mesh.vertices.clone();
            let eyes = of(&bare, Layer::Eyes);
            let eye = eyes.iter().map(|v| f64::from(v.position[1])).sum::<f64>() / eyes.len() as f64;
            let front = Front::new(&bare, eye);
            let own = of(&bare, Layer::Hair).len();
            let locks = &of(&head, Layer::Hair)[own..];
            assert_eq!(locks.len(), LAYERS * LOCKS * ALONG * ACROSS);
            let (mut low, mut deep) = (9f64, 9f64);
            for (i, v) in locks.iter().enumerate() {
                let p = v.position.map(f64::from);
                assert!(p.iter().all(|v| v.is_finite()));
                let d = sub(p, front.middle);
                let (a, up) = (atan2(d[0], d[2]), atan2(d[1], d[0].hypot(d[2])));
                if a.abs() < 0.9 {
                    low = low.min(p[1] - eye);
                }
                if i / ACROSS % ALONG > 2 {
                    deep = deep.min(rig::length(d) - Front::read(&front.skin, a, up));
                }
            }
            println!("{}: {:.1} mm over the eyes, {:.1} mm off the skin", f.head, low * 1e3, deep * 1e3);
            assert!(low > 0.008 && deep > 0., "{}: {low} {deep}", f.head);
        }
    }
}
