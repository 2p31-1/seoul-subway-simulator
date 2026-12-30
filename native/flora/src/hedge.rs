//! 다듬은 산울타리 1 m 토막. 너비와 높이도 1이고, 심을 때 늘린다. 판의 크기는 너비 0.8 m, 높이 0.7 m로
//! 심을 때를 본으로 잡았다.
use crate::paint::Dice;
use crate::raster::*;
use crate::twigs::{Sort, uv};

const REAL: V3 = [1., 0.7, 0.8];

pub fn build(sort: Sort, green: u32, seed: u64, distant: bool) -> Mesh {
    let mut dice = Dice::new(700 + seed);
    let mut m = Mesh { picture: Some(0), thin: 0.4, ..Mesh::default() };
    let base = hex(green);
    // 앞뒤, 윗면, 양 끝의 넓이에 맞춰 나눈다.
    let faces: [(V3, f32); 5] = [([0., 0., 1.], 0.3), ([0., 0., -1.], 0.3), ([0., 1., 0.], 0.28), ([1., 0., 0.], 0.06), ([-1., 0., 0.], 0.06)];
    let (count, size) = if distant { (54, 0.60) } else { (230, 0.36) };
    for (out, share) in faces {
        for i in 0..(count as f32 * share).ceil() as usize {
            // 고르게 흩되 줄지어 보이지 않게 한다.
            let (a, b) = ((i as f32 * 0.754_878 + dice.any(-0.04, 0.04)).fract(), (i as f32 * 0.569_840 + dice.any(-0.04, 0.04)).fract());
            let half = [REAL[0] / 2., REAL[1], REAL[2] / 2.];
            let sink = dice.any(0.02, 0.10);
            let at = if out[1] > 0. {
                [(a - 0.5) * REAL[0], half[1] - sink, (b - 0.5) * REAL[2] * 0.94]
            } else if out[2] != 0. {
                [(a - 0.5) * REAL[0], 0.06 + b * (half[1] - 0.12), out[2] * (half[2] - sink)]
            } else {
                [out[0] * (half[0] - sink), 0.06 + b * (half[1] - 0.12), (a - 0.5) * REAL[2] * 0.9]
            };
            // 셋 가운데 둘은 겉면에 눕고 하나는 밖으로 솟는다.
            let poke = i % 3 == 0;
            let any = [dice.any(-1., 1.), dice.any(-1., 1.), dice.any(-1., 1.)];
            let grain = if out[1] > 0. { [any[0], 0., any[2]] } else { add(mul([0., 1., 0.], 1.), mul(any, 0.6)) };
            let up = unit(if poke { add(add(out, [0., 0.6, 0.]), mul(any, 0.5)) } else { add(sub(grain, mul(out, dot(grain, out))), mul(out, 0.25)) });
            let side = unit(cross(up, if poke { any } else { add(out, mul(any, 0.3)) }));
            let size = size * dice.any(0.8, 1.2) * if poke { 0.7 } else { 1. };
            let normal = unit(add(mul(out, 1.), add([0., 0.45, 0.], mul(any, 0.25))));
            let high = at[1] / half[1];
            let tone = mul(base, (0.55 + 0.45 * high) * dice.any(0.8, 1.18) * if poke { 1.08 } else { 0.95 });
            let cell = sort.leafed()[i % 2];
            let start = m.corners.len() as u32;
            for (u, v) in [(0.13, 0.), (0.87, 0.), (0.87, 1.), (0.13, 1.)] {
                let foot = if poke { 0.55 } else { 0.5 };
                let p = add(at, add(mul(side, (u - 0.5) * size), mul(up, (v - foot) * size)));
                m.corners.push(Corner { at: [p[0] / REAL[0], (p[1] / REAL[1]).max(0.), p[2] / REAL[2]], normal: unit([normal[0] * REAL[0], normal[1] * REAL[1], normal[2] * REAL[2]]), uv: uv(cell, u, 1. - v), tone });
            }
            keep_in(&mut m.corners[start as usize..]);
            m.faces.extend([[start, start + 1, start + 2], [start, start + 2, start + 3]]);
        }
    }
    m
}
/// 다듬은 울타리의 겉에서 판이 가장 멀리 나가는 곳: 가운데에서 옆으로, 그리고 위로. 토막의 너비와 높이가 1이다.
const REACH: [f32; 2] = [0.88, 1.32];
/// 솟은 큰 판이 다듬은 윗면 위로 절반이나 나오지 않게, 밑변의 가운데로 줄인다.
fn keep_in(card: &mut [Corner]) {
    let foot = mul(add(card[0].at, card[1].at), 0.5);
    let limit = [REACH[0], REACH[1], REACH[0]];
    let mut share: f32 = 1.;
    for c in card.iter() {
        for k in 0..3 {
            let (from, to) = (foot[k].abs(), c.at[k].abs());
            if to > limit[k] {
                share = share.min((limit[k] - from) / (to - from));
            }
        }
    }
    for c in card.iter_mut().filter(|_| share < 1.) {
        c.at = add(foot, mul(sub(c.at, foot), share));
    }
}
/// 하나씩 서는 떨기. 너비와 높이가 1이고, `real`은 판의 크기를 잡는 본의 크기(m)다.
pub struct Clump {
    pub name: &'static str,
    sort: Sort,
    green: u32,
    real: V3,
    /// 가까운 모형과 먼 모형의 판 수와 크기(m).
    cards: [(usize, f32); 2],
    /// 겉에서 솟는 판의 몫. 다듬지 않을수록 크다.
    poke: f32,
    /// 윤곽이 울퉁불퉁한 정도.
    lumps: f32,
    /// 높이(0..1)에서의 반지름(0..1).
    outline: &'static [[f32; 2]],
}
pub const CLUMPS: [Clump; 3] = [
    // 선로 사이의 둥근 회양목. 오이도(#26463, #28901)에서는 층이 지고 잎이 고르지 않다.
    Clump { name: "mound", sort: Sort::Box, green: 0x40603a, real: [1.6, 1.1, 1.6], cards: [(560, 0.34), (120, 0.62)], poke: 0.4, lumps: 0.09, outline: &[[0., 0.80], [0.18, 0.97], [0.42, 1.], [0.66, 0.90], [0.86, 0.66], [0.96, 0.36], [1., 0.]] },
    // 승강장 둘레의 측백. 잎가지가 위로 서고 밑동까지 덮는다. 너비와 높이의 비는 어림이다.
    Clump { name: "cypress", sort: Sort::Redwood, green: 0x3c5a37, real: [1.9, 4.6, 1.9], cards: [(1300, 0.62), (240, 1.15)], poke: 0.3, lumps: 0.08, outline: &[[0., 0.84], [0.08, 0.98], [0.22, 1.], [0.45, 0.82], [0.68, 0.55], [0.86, 0.28], [0.96, 0.1], [1., 0.]] },
    // 다듬지 않은 철쭉이나 사철. 낮고 넓다.
    Clump { name: "azalea", sort: Sort::Box, green: 0x4f6f48, real: [1.2, 0.7, 1.2], cards: [(340, 0.30), (80, 0.52)], poke: 0.62, lumps: 0.14, outline: &[[0., 0.70], [0.25, 0.96], [0.5, 1.], [0.74, 0.82], [0.92, 0.48], [1., 0.]] },
];
impl Clump {
    fn radius(&self, high: f32) -> f32 {
        let i = self.outline.windows(2).position(|w| high <= w[1][0]).unwrap_or(self.outline.len() - 2);
        let [a, b] = [self.outline[i], self.outline[i + 1]];
        a[1] + (b[1] - a[1]) * ((high - a[0]) / (b[0] - a[0])).clamp(0., 1.)
    }
    pub fn build(&self, seed: u64, distant: bool) -> Mesh {
        let mut dice = Dice::new(900 + seed * 7 + self.name.len() as u64);
        let mut m = Mesh { picture: Some(0), thin: 0.4, ..Mesh::default() };
        let (base, real) = (hex(self.green), self.real);
        let (count, size) = self.cards[usize::from(distant)];
        // 겉넓이에 맞춰 높이를 고르려고 윤곽을 잘게 나눠 쌓는다.
        const PARTS: usize = 64;
        let mut sums = vec![0f32];
        for i in 0..PARTS {
            let [a, b] = [i, i + 1].map(|k| k as f32 / PARTS as f32);
            let (r, q) = (self.radius(a) * real[0] / 2., self.radius(b) * real[0] / 2.);
            sums.push(sums[i] + (r + q) * (r - q).hypot((b - a) * real[1]) + 1e-5);
        }
        let turn = seed as f32 * 1.7;
        for i in 0..count {
            // 셋 가운데 하나는 안쪽에 어둡게 깔아 틈으로 건너편이 보이지 않게 한다.
            let inner = i % 3 == 0;
            let want = (i as f32 * 0.754_878 + dice.any(-0.02, 0.02)).rem_euclid(1.) * sums[PARTS];
            let k = sums.windows(2).position(|w| want <= w[1]).unwrap_or(PARTS - 1);
            let high = (k as f32 + (want - sums[k]) / (sums[k + 1] - sums[k])) / PARTS as f32;
            let (s, c) = ((i as f32 * 0.569_840 + dice.any(-0.02, 0.02)) * std::f32::consts::TAU).sin_cos();
            let bump = 1. + self.lumps * ((3. * s + 5. * high + turn).sin() + 0.8 * (4. * c - 9. * high - turn).sin());
            let slope = (self.radius((high - 0.03).max(0.)) - self.radius((high + 0.03).min(1.))) * real[0] / 2. / (0.06 * real[1]);
            // 밑에서는 아래를 보지 않게 한다.
            let out = unit([c, slope.max(0.), s]);
            let depth = if inner { dice.any(0.12, 0.22) } else { dice.any(0., 0.07) } * real[0];
            let r = self.radius(high) * bump * real[0] / 2.;
            let at = sub([c * r, high * real[1] * (0.94 + 0.06 * bump), s * r], mul(out, depth));
            let any = [dice.any(-1., 1.), dice.any(-1., 1.), dice.any(-1., 1.)];
            let poke = !inner && high > 0.14 && dice.any(0., 1.) < self.poke;
            // 측백의 잎가지는 겉면을 따라 위로 서고, 둥근 떨기의 것은 여러 쪽을 본다.
            let grain = if self.name == "cypress" { add([0., 1., 0.], mul(any, 0.28)) } else { add([0., 0.7, 0.], mul(any, 0.8)) };
            let up = unit(if poke { add(add(mul(out, 0.8), [0., 0.8, 0.]), mul(any, 0.45)) } else { add(sub(grain, mul(out, dot(grain, out))), mul(out, 0.28)) });
            let side = unit(cross(up, if poke { any } else { add(out, mul(any, 0.35)) }));
            let size = size * dice.any(0.75, 1.2) * if high < 0.14 && self.name != "cypress" { 0.7 } else if inner { 1.25 } else if poke { 0.75 } else { 1. } * if high > 0.85 && self.name == "cypress" { 0.62 } else { 1. };
            let normal = unit(add(out, add([0., 0.35, 0.], mul(any, 0.3))));
            let light = if inner { 0.42 } else { 0.62 + 0.38 * high };
            let tone = mul(base, light * dice.any(0.78, 1.2) * if poke { 1.1 } else { 0.96 });
            let cell = self.sort.leafed()[i % 2];
            let start = m.corners.len() as u32;
            for (u, v) in [(0.13, 0.), (0.87, 0.), (0.87, 1.), (0.13, 1.)] {
                let foot = if poke { 0.55 } else { 0.5 };
                let p = add(at, add(mul(side, (u - 0.5) * size), mul(up, (v - foot) * size)));
                m.corners.push(Corner { at: [p[0] / real[0], (p[1] / real[1]).max(-0.02), p[2] / real[2]], normal: unit([normal[0] * real[0], normal[1] * real[1], normal[2] * real[2]]), uv: uv(cell, u, 1. - v), tone });
            }
            m.faces.extend([[start, start + 1, start + 2], [start, start + 2, start + 3]]);
        }
        m
    }
}
/// 이름, 잎, 색. 앱의 셰이더는 푸른빛이 붉은빛의 0.74배(선형)보다 세면 늘푸른 잎으로 본다.
pub const HEDGES: [(&str, Sort, u32); 2] = [("boxwood", Sort::Box, 0x44663e), ("privet", Sort::Zelkova, 0x5d7a38)];

/// 네 토막을 이어 본 모습.
pub fn look(sheet: &Picture) -> Picture {
    let mut page = Picture::new(1600, 1200);
    for (row, (_, sort, green)) in HEDGES.into_iter().enumerate() {
        for (column, distant) in [false, true].into_iter().enumerate() {
            let meshes = (0..4).map(|k| {
                let mut m = build(sort, green, k % 3, distant);
                m.corners.iter_mut().for_each(|c| c.at = [c.at[0] + k as f32 - 1.5, c.at[1] * 0.7, c.at[2] * 0.8]);
                m
            });
            let scene = Scene { meshes: meshes.collect(), pictures: vec![sheet.clone()] };
            let light = Light { toward: unit([-0.5, 0.75, 0.45]), sun: [1.9, 1.8, 1.6], sky: [0.75, 0.85, 1.], ground: [0.45, 0.45, 0.4] };
            let shot = draw(&scene, &Camera::look([1.6, 1.6, 4.2], [0., 0.3, 0.], 42.), 800, 400, 2, Show::Lit, &light);
            page.paste(&over(&shot, hex(0xa9a8a2)), [column * 800, row * 400]);
        }
    }
    // 떨기 셋을 가까운 모형과 먼 모형으로.
    for (column, distant) in [false, true].into_iter().enumerate() {
        let mut meshes = vec![];
        for (i, clump) in CLUMPS.iter().enumerate() {
            for k in 0..2 {
                let mut m = clump.build(k, distant);
                let x = [-3.2, 0.2, 2.6][i] + k as f32 * [1.75, 1.6, 1.3][i];
                // 측백은 화면에 들어오게 반으로 줄여 놓는다.
                let half = if clump.name == "cypress" { 0.62 } else { 1. };
                m.corners.iter_mut().for_each(|c| c.at = [c.at[0] * clump.real[0] * half + x, c.at[1] * clump.real[1] * half, c.at[2] * clump.real[2] * half]);
                meshes.push(m);
            }
        }
        let scene = Scene { meshes, pictures: vec![sheet.clone()] };
        let light = Light { toward: unit([-0.5, 0.75, 0.45]), sun: [1.9, 1.8, 1.6], sky: [0.75, 0.85, 1.], ground: [0.45, 0.45, 0.4] };
        let shot = draw(&scene, &Camera::look([0.4, 1.9, 9.5], [0.4, 1.0, 0.], 24.), 800, 400, 2, Show::Lit, &light);
        page.paste(&over(&shot, hex(0xa9a8a2)), [column * 800, 800]);
    }
    page
}
