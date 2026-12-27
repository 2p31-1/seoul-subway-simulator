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
            m.faces.extend([[start, start + 1, start + 2], [start, start + 2, start + 3]]);
        }
    }
    m
}
/// 이름, 잎, 색.
pub const HEDGES: [(&str, Sort, u32); 2] = [("boxwood", Sort::Box, 0x4d6a35), ("privet", Sort::Zelkova, 0x5d7a38)];

/// 네 토막을 이어 본 모습.
pub fn look(sheet: &Picture) -> Picture {
    let mut page = Picture::new(1600, 800);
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
    page
}
