//! 가로수의 잎과 잔가지. `props/trees_kr.rs`의 줄기와 가지는 그대로 쓰고, 그 수관의 자리에
//! 잎가지 그림을 단 작은 판을 흩어 단다. 덩어리로 된 잎은 가까이서 찰흙처럼 보인다.
//!
//! 그림은 코드로 그린다. 윗줄은 잎이 달린 가지, 아랫줄은 잎이 진 같은 가지다. 잎의 크기와
//! 성긴 정도는 역 사진의 가로수(#684, #709, 여름의 #19574, #36500)를 눈으로 보고 잡은 어림이다.
use super::geometry::{Random, random};
use super::props::trees_kr::{Head, Species};
use crate::geom::{Geometry, color};
use crate::js;
use crate::texture::{Filter, Format, Texture};
use std::f64::consts::{PI, TAU};
use std::sync::{Arc, OnceLock};

/// 그림 한 칸의 화소와 칸의 수.
const CELL: usize = 512;
const COLUMNS: usize = 4;
const ROWS: usize = 2;
const WIDE: usize = CELL * COLUMNS;
const HIGH: usize = CELL * ROWS;

type P2 = [f64; 2];

#[derive(Clone, Copy, PartialEq)]
enum Leaf {
    Fan,
    Lobed,
    Oval,
    Needles,
}
impl Leaf {
    const ALL: [Self; COLUMNS] = [Self::Fan, Self::Lobed, Self::Oval, Self::Needles];
    fn of(species: Species) -> Self {
        match species {
            Species::Ginkgo => Self::Fan,
            Species::Plane => Self::Lobed,
            Species::Cherry | Species::Zelkova => Self::Oval,
            Species::Pine => Self::Needles,
        }
    }
    /// 한 칸은 폭이 1 m쯤이다.
    fn long(self) -> f64 {
        match self {
            Self::Fan => 0.072,
            Self::Lobed => 0.125,
            Self::Oval => 0.072,
            Self::Needles => 0.095,
        }
    }
    /// 잔가지 한 토막에 잎이 달리는 몫.
    fn share(self) -> f64 {
        match self {
            Self::Fan => 0.31,
            Self::Lobed => 0.19,
            Self::Oval => 0.42,
            Self::Needles => 0.36,
        }
    }
    /// 밑동이 (0, 0), 끝이 (0, 1)인 잎 안인가.
    fn holds(self, x: f64, y: f64) -> bool {
        match self {
            Self::Fan => {
                let (r, a) = (x.hypot(y), x.atan2(y).abs());
                x.abs() < 0.035 && (0. ..0.4).contains(&y) || a < 1.05 && r > 0.3 && r < 1. - 0.10 * (a * 3.).cos().max(0.) - if a < 0.09 { 0.3 } else { 0. }
            }
            Self::Lobed => {
                let (u, v) = (x, y - 0.42);
                let a = u.atan2(v);
                x.abs() < 0.02 && (0. ..0.3).contains(&y) || u.hypot(v) < 0.33 + 0.25 * (a * 2.5).cos().abs().powf(1.6)
            }
            Self::Oval => (0. ..1.).contains(&y) && x.abs() < 0.29 * (PI * y.powf(0.85)).sin().max(0.).powf(0.8),
            Self::Needles => false,
        }
    }
}

struct Sheet(Vec<[f64; 4]>);
impl Sheet {
    /// `cell` 안의 (0..1, 0..1)을 칠한다. 이웃 칸으로 넘치지 않는다.
    fn paint(&mut self, cell: [usize; 2], low: P2, high: P2, cover: impl Fn(f64, f64) -> f64, tone: [f64; 3]) {
        let n = CELL as f64;
        // 밉맵이 이웃 칸과 섞이지 않게 가장자리를 비운다.
        let bound = |v: f64| js::max(6., js::min(n - 6., v * n)) as usize;
        for row in bound(low[1])..bound(high[1]) {
            for col in bound(low[0])..bound(high[0]) {
                let a = cover((col as f64 + 0.5) / n, (row as f64 + 0.5) / n);
                if a <= 0. {
                    continue;
                }
                let p = &mut self.0[(cell[1] * CELL + row) * WIDE + cell[0] * CELL + col];
                for (v, t) in p.iter_mut().zip(tone) {
                    *v += (t - *v) * a;
                }
                p[3] += (1. - p[3]) * a;
            }
        }
    }
    fn line(&mut self, cell: [usize; 2], a: P2, b: P2, [from, to]: P2, tone: [f64; 3]) {
        let w = js::max(from, to) + 0.004;
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let long = js::max(dx * dx + dy * dy, 1e-9);
        let cover = |x: f64, y: f64| {
            let t = (((x - a[0]) * dx + (y - a[1]) * dy) / long).clamp(0., 1.);
            let off = (x - a[0] - t * dx).hypot(y - a[1] - t * dy);
            ((from + (to - from) * t - off) * CELL as f64 + 0.5).clamp(0., 1.)
        };
        self.paint(cell, [a[0].min(b[0]) - w, a[1].min(b[1]) - w], [a[0].max(b[0]) + w, a[1].max(b[1]) + w], cover, tone);
    }
    fn leaf(&mut self, cell: [usize; 2], stamp: &Stamp, at: P2, angle: f64, long: f64, tone: [f64; 3]) {
        let (s, c) = angle.sin_cos();
        let cover = |x: f64, y: f64| {
            let (u, v) = ((x - at[0]) / long, (y - at[1]) / long);
            stamp.at(u * c - v * s, u * s + v * c)
        };
        let r = long * 1.05;
        self.paint(cell, [at[0] - r, at[1] - r], [at[0] + r, at[1] + r], cover, tone);
    }
}

/// 잎 한 장이 덮는 정도를 미리 재 둔 것. 폭 -0.8..0.8, 길이 -0.05..1.05.
struct Stamp(Vec<f64>);
impl Stamp {
    const SIDE: usize = 72;
    fn new(kind: Leaf) -> Self {
        let n = Self::SIDE as f64;
        let cover = |i: usize| {
            let hits = (0..9).filter(|k| {
                let at = |cell: usize, part: usize| (cell as f64 + (part as f64 + 0.5) / 3.) / n;
                kind.holds(at(i % Self::SIDE, k % 3) * 1.6 - 0.8, at(i / Self::SIDE, k / 3) * 1.1 - 0.05)
            });
            hits.count() as f64 / 9.
        };
        Self((0..Self::SIDE * Self::SIDE).map(cover).collect())
    }
    fn at(&self, x: f64, y: f64) -> f64 {
        let (u, v) = ((x + 0.8) / 1.6 * Self::SIDE as f64 - 0.5, (y + 0.05) / 1.1 * Self::SIDE as f64 - 0.5);
        let last = (Self::SIDE - 1) as f64;
        if u < 0. || v < 0. || u >= last || v >= last {
            return 0.;
        }
        let (i, j) = (u as usize, v as usize);
        let (f, g) = (u - i as f64, v - j as f64);
        let k = j * Self::SIDE + i;
        let row = |k: usize| self.0[k] * (1. - f) + self.0[k + 1] * f;
        row(k) * (1. - g) + row(k + Self::SIDE) * g
    }
}

/// 가지 한 토막: 두 끝과 굵기, 잎이 달리는 차례.
struct Twig {
    from: P2,
    to: P2,
    wide: P2,
    order: usize,
}
fn grow(out: &mut Vec<Twig>, rng: &Random, from: P2, angle: f64, long: f64, wide: f64, order: usize) {
    const PARTS: usize = 6;
    let (mut p, mut a) = (from, angle);
    let mut side = if rng.next() < 0.5 { -1. } else { 1. };
    for i in 0..PARTS {
        let t = i as f64 / PARTS as f64;
        a += (rng.next() - 0.5) * 0.34;
        let q = [p[0] + a.sin() * long / PARTS as f64, p[1] + a.cos() * long / PARTS as f64];
        out.push(Twig { from: p, to: q, wide: [wide * (1. - 0.75 * t), wide * (1. - 0.75 * (t + 1. / PARTS as f64))], order });
        if order < 2 && (i > 0 || order == 0) {
            for _ in 0..if order == 0 { 2 } else { 1 } {
                let turn = side * (0.55 + 0.5 * rng.next());
                let reach = long * if order == 0 { 0.50 } else { 0.42 } * (1. - 0.45 * t) * (0.75 + 0.5 * rng.next());
                grow(out, rng, q, a + turn, reach, wide * 0.55, order + 1);
                side = -side;
            }
        }
        p = q;
    }
}

fn atlas() -> Arc<Texture> {
    static SHEET: OnceLock<Arc<Texture>> = OnceLock::new();
    SHEET.get_or_init(|| {
        let mut sheet = Sheet(vec![[0.62, 0.64, 0.55, 0.]; WIDE * HIGH]);
        // 아랫줄의 투명한 자리도 나뭇가지 색이어야 멀리서 가장자리가 밝아지지 않는다.
        for p in &mut sheet.0[WIDE * CELL..] {
            *p = [0.60, 0.56, 0.52, 0.];
        }
        for (column, kind) in Leaf::ALL.into_iter().enumerate() {
            let rng = random(4177. + 91. * column as f64);
            let mut twigs = vec![];
            let stamp = Stamp::new(kind);
            grow(&mut twigs, &rng, [0.5, 0.015], 0., 0.70, 0.0068, 0);
            for t in &twigs {
                let shade = 0.50 + 0.22 * rng.next();
                sheet.line([column, 1], t.from, t.to, t.wide.map(|w| js::max(w, 0.0016)), [shade, shade * 0.93, shade * 0.86]);
                sheet.line([column, 0], t.from, t.to, t.wide.map(|w| js::max(w, 0.0016) * 0.9), [0.52, 0.45, 0.36]);
            }
            // 뒤의 잎부터 어둡게, 앞의 잎은 밝게 겹친다.
            for layer in 0..3 {
                for t in twigs.iter().filter(|t| t.order > 0) {
                    if rng.next() > kind.share() {
                        continue;
                    }
                    let along = f64::atan2(t.to[0] - t.from[0], t.to[1] - t.from[1]);
                    let mix = rng.next();
                    let at = [t.from[0] + (t.to[0] - t.from[0]) * mix, t.from[1] + (t.to[1] - t.from[1]) * mix];
                    let shade = [0.50, 0.70, 0.90][layer] * (0.80 + 0.30 * rng.next());
                    let warm = 0.92 + 0.08 * rng.next();
                    let tone = [shade * warm, shade, shade * (0.82 + 0.08 * rng.next())];
                    let long = kind.long() * (0.72 + 0.5 * rng.next());
                    let turn = along + (rng.next() - 0.5) * 2.6;
                    if kind == Leaf::Needles {
                        for k in 0..7 {
                            let a = along + (k as f64 - 3.) * 0.30 + (rng.next() - 0.5) * 0.2;
                            sheet.line([column, 0], at, [at[0] + a.sin() * long, at[1] + a.cos() * long], [0.0022, 0.0012], tone);
                        }
                    } else {
                        sheet.leaf([column, 0], &stamp, at, turn, long, tone);
                    }
                }
            }
        }
        let byte = |v: f64| js::max(0., js::min(255., v * 255. + 0.5)) as u8;
        let data = sheet.0.iter().flat_map(|p| p.map(byte)).collect();
        let map = Texture::pixels(data, WIDE as u32, HIGH as u32, Format::Rgba8);
        Arc::new(Texture { srgb: true, mipmaps: true, min: Filter::LinearMipLinear, mag: Filter::Linear, anisotropy: 4., ..map })
    }).clone()
}
pub fn map() -> Arc<Texture> {
    atlas()
}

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
    cell: [usize; 2],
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
            self.uvs.extend([(c.cell[0] as f64 + u) / COLUMNS as f64, (c.cell[1] as f64 + v) / ROWS as f64]);
            self.colors.extend(c.tone);
        }
        self.faces.extend([start, start + 1, start + 2, start, start + 2, start + 3]);
    }
    fn finish(self) -> Arc<Geometry> {
        Arc::new(Geometry::from_lists(&self.faces, &self.positions, Some(&self.normals), Some(&self.uvs), Some(&self.colors)).bound())
    }
}

/// 한여름의 잎 색. 붉은빛보다 푸른빛이 세면 늘푸른나무이고, 푸른빛의 몫이 단풍의 색을 정한다(season.rs).
fn green(species: Species) -> u32 {
    match species {
        Species::Ginkgo => 0x6d7f30,
        Species::Plane => 0x627b42,
        Species::Cherry => 0x55733e,
        Species::Zelkova => 0x5c783b,
        Species::Pine => 0x4b6046,
    }
}

fn build(species: Species, distant: bool) -> Crown {
    // 모형의 높이와 너비의 비(`trees_kr.rs`). 판이 실제로 네모나고 빛이 둥글게 돌게 한다.
    let aspect = match species {
        Species::Ginkgo => 2.3,
        Species::Cherry | Species::Zelkova => 1.45,
        _ => 1.9,
    };
    let rng = random(977. + 31. * species as usize as f64 + f64::from(u8::from(distant)));
    let heads = species.heads();
    let middle: [f64; 3] = std::array::from_fn(|k| heads.iter().map(|h| h.0[k]).sum::<f64>() / heads.len() as f64);
    let (low, high) = heads.iter().fold((1., 0.), |(l, t): (f64, f64), h| (l.min(h.0[1] - h.2), t.max(h.0[1] + h.2)));
    let base = color(green(species));
    let column = Leaf::ALL.iter().position(|k| *k == Leaf::of(species)).unwrap();
    let mut sets = [Cards::default(), Cards::default()];
    // 소나무는 가지마다 납작한 층으로 갈라져 있고, 나머지는 가운데가 비지 않는다.
    let core = (species != Species::Pine).then_some(Head(middle, 0.23, 0.17));
    for Head(mid, r, h) in heads.into_iter().chain(core) {
        let count = if distant { 17 } else { 60 };
        for i in 0..count {
            // 황금각으로 고르게 흩고 조금씩 흔든다.
            let y = 1. - 2. * (i as f64 + 0.5) / count as f64;
            let turn = i as f64 * 2.39996 + rng.next() * 0.9;
            let ring = (1. - y * y).max(0.).sqrt();
            let out = [ring * turn.cos(), y, ring * turn.sin()];
            let deep = 0.36 + 0.54 * rng.next();
            let at = [mid[0] + out[0] * r * deep, mid[1] + out[1] * h * deep, mid[2] + out[2] * r * deep];
            // 잎가지는 바깥과 위로 뻗고, 판의 앞은 그 둘레로 아무 데나 향한다. 여기서부터는 실제 비율이다.
            let lift = if species == Species::Pine { 0.9 } else { 0.45 };
            let up = unit([out[0] + (rng.next() - 0.5) * 0.8, out[1] + lift, out[2] + (rng.next() - 0.5) * 0.8]);
            let any = unit(cross(up, if up[1].abs() < 0.9 { [0., 1., 0.] } else { [1., 0., 0.] }));
            let other = cross(up, any);
            let (s, c) = (rng.next() * TAU).sin_cos();
            let side: [f64; 3] = std::array::from_fn(|k| any[k] * c + other[k] * s);
            let size = if distant { 0.33 } else { 0.185 } * (0.70 + 0.6 * rng.next()) * (0.55 + 2.25 * r);
            // 빛은 판이 아니라 수관의 둥근 모양을 따라 받는다.
            let round = unit([at[0] - middle[0], (at[1] - middle[1]) * aspect + 0.30, at[2] - middle[2]]);
            let face = unit(std::array::from_fn(|k| round[k] * 0.75 + out[k] * 0.35));
            let normal = unit([face[0], face[1] * aspect, face[2]]);
            let height = (at[1] - low) / (high - low);
            // 잎은 빛을 통과시키므로 안쪽과 아래쪽도 검지 않다.
            let light = (0.58 + 0.34 * height + 0.34 * (deep - 0.36) / 0.54) * (0.80 + 0.40 * rng.next());
            let flip = rng.next() < 0.5;
            for (row, cards) in sets.iter_mut().enumerate() {
                // 잔가지는 잎보다 성기다.
                if row == 1 && i % 5 > 2 {
                    continue;
                }
                let tone = if row == 0 { [base.r, base.g, base.b].map(|c| c * light) } else { [0.62 + 0.3 * light; 3] };
                let [side, up] = [side, up].map(|v| v.map(|v| v * size));
                cards.push(&Card { at, side, up, foot: 0.42, normal, cell: [column, row], flip, tone }, aspect);
            }
        }
    }
    let [leaves, twigs] = sets.map(Cards::finish);
    Crown { leaves, twigs }
}

pub fn crown(species: Species, distant: bool) -> &'static Crown {
    static CACHE: [[OnceLock<Crown>; 2]; 5] = [const { [const { OnceLock::new() }; 2] }; 5];
    CACHE[species as usize][usize::from(distant)].get_or_init(|| build(species, distant))
}

/// 땅에서 여러 갈래로 뻗는 덤불. 너비와 높이가 1이고, 심을 때의 비는 0.5쯤으로 본다.
/// 모양은 사진으로 잰 것이 아니라 선로가의 흔한 떨기나무를 본뜬 어림이다.
fn build_bush(evergreen: bool, distant: bool) -> Crown {
    const ASPECT: f64 = 0.5;
    let rng = random(1307. + 2. * f64::from(u8::from(evergreen)) + f64::from(u8::from(distant)));
    let base = color(if evergreen { 0x506a49 } else { 0x66803f });
    let column = Leaf::ALL.iter().position(|k| *k == Leaf::Oval).unwrap();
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
            cards.push(&Card { at, side, up: up.map(|v| v * size), foot, normal, cell: [column, row], flip, tone }, ASPECT);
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
    fn crowns_stand_on_the_branches_and_stay_light() {
        for species in [Species::Ginkgo, Species::Plane, Species::Cherry, Species::Zelkova, Species::Pine] {
            for distant in [false, true] {
                let Crown { leaves, twigs } = crown(species, distant);
                assert!(leaves.indices.len() / 3 <= if distant { 250 } else { 850 });
                assert!(twigs.indices.len() < leaves.indices.len());
                for v in leaves.vertices.iter().chain(&twigs.vertices) {
                    let [x, y, z] = v.position;
                    // 그림이 비어 있는 판의 귀퉁이까지 잰 값이다. 보이는 잎은 0.5쯤에서 끝난다.
                    assert!(x.hypot(z) < 0.78 && (0.2..1.15).contains(&y), "{species:?} {:?}", v.position);
                }
            }
        }
    }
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
    #[test]
    fn every_cell_is_neither_empty_nor_solid() {
        let map = map();
        let crate::texture::Image::Pixels { data, .. } = &map.image else { panic!() };
        for row in 0..ROWS {
            for column in 0..COLUMNS {
                let solid = (0..CELL * CELL).filter(|i| data[((row * CELL + i / CELL) * WIDE + column * CELL + i % CELL) * 4 + 3] > 127).count();
                let share = solid as f64 / (CELL * CELL) as f64;
                let want = if row == 0 { 0.14..0.75 } else { 0.015..0.2 };
                assert!(want.contains(&share), "{column} {row}: {share}");
            }
        }
        if let Some(path) = std::env::var_os("LEAFY_SHEET") {
            std::fs::write(path, data.as_slice()).unwrap();
        }
    }
}
