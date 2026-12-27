//! 대합실 화단의 식물. 잎을 한 장씩 휘어진 띠로 만들고 그림을 입힌다.
//!
//! 석촌고분역 사진 19275에서 하나씩 가려낸 것이다. 이름은 잎과 꽃의 모양으로 본 것이라 확인된 품종이
//! 아니고, 크기는 화단 턱과 난간에 견준 어림이다.
use crate::paint::{Dice, HEART_FOOT, Leaf, Outline, bleed, leaf};
use crate::raster::*;
use std::f32::consts::{PI, TAU};

/// 그림의 칸: 왼쪽 위의 자리와 크기를 256화소로 센 것.
#[derive(Clone, Copy, PartialEq)]
pub struct Cell(pub [usize; 4]);
pub const UNIT: usize = 256;
pub const SIDE: usize = 2048;
const HEART: [Cell; 2] = [Cell([0, 0, 1, 2]), Cell([1, 0, 1, 2])];
const SPATHE: Cell = Cell([2, 0, 1, 1]);
/// 색을 정점에 맡기는 흰 칸. 줄기와 껍질에 쓴다.
pub const BLANK: Cell = Cell([2, 1, 1, 1]);
const LIME: [Cell; 2] = [Cell([3, 0, 1, 1]), Cell([3, 1, 1, 1])];
const FINGER: Cell = Cell([4, 0, 1, 2]);
const LANCE: Cell = Cell([5, 0, 1, 2]);
const BRIGHT: Cell = Cell([6, 0, 1, 2]);
const STRAP: Cell = Cell([7, 0, 1, 2]);
const CROTON: [Cell; 2] = [Cell([0, 2, 1, 2]), Cell([1, 2, 1, 2])];
const FROND: [Cell; 2] = [Cell([2, 2, 1, 2]), Cell([3, 2, 1, 2])];
const FIG: [Cell; 2] = [Cell([4, 2, 2, 2]), Cell([6, 2, 2, 2])];
const WHORL: [Cell; 2] = [Cell([0, 4, 2, 2]), Cell([2, 4, 2, 2])];
const CREAM: [Cell; 2] = [Cell([4, 4, 2, 2]), Cell([6, 4, 2, 2])];
const SMALL: [Cell; 2] = [Cell([0, 6, 1, 1]), Cell([1, 6, 1, 1])];
const ROUND: Cell = Cell([2, 6, 1, 1]);

impl Cell {
    fn size(self) -> [usize; 2] {
        [self.0[2] * UNIT, self.0[3] * UNIT]
    }
    /// 칸 안의 가로와 위에서 내려온 세로를 그림 전체의 것으로.
    pub fn uv(self, u: f32, v: f32) -> [f32; 2] {
        let [x, y, w, h] = self.0.map(|n| n as f32 * UNIT as f32 / SIDE as f32);
        let inset = 1.5 / SIDE as f32;
        [x + inset + u * (w - 2. * inset), y + inset + v * (h - 2. * inset)]
    }
}

#[derive(Default, Clone)]
pub struct Builder {
    pub mesh: Mesh,
}
fn rotate(v: V3, axis: V3, angle: f32) -> V3 {
    let (s, c) = angle.sin_cos();
    add(add(mul(v, c), mul(cross(axis, v), s)), mul(axis, dot(axis, v) * (1. - c)))
}
pub fn around(turn: f32) -> V3 {
    [turn.cos(), 0., turn.sin()]
}
/// 휘어진 띠 한 장. `ahead`로 뻗어 나가며 끝까지 `droop`만큼 숙는다.
pub struct Strip {
    pub at: V3,
    pub ahead: V3,
    pub long: f32,
    pub wide: f32,
    pub droop: f32,
    /// 양옆이 가운데보다 올라온(+) 정도. 너비에 대한 몫.
    pub fold: f32,
    /// 축을 따라 도는 각.
    pub roll: f32,
    pub parts: usize,
    pub cell: Cell,
    pub tone: V3,
    /// 그림에서 띠의 밑동이 놓이는 높이.
    pub foot: f32,
    /// 법선이 위로 쏠리는 몫. 작은 잎이 모인 판은 한 장처럼 어두워지지 않게 크게 둔다.
    pub lift: f32,
    /// 잎의 앞면이 향하는 쪽.
    pub top: V3,
}
impl Default for Strip {
    fn default() -> Self {
        Self { at: [0.; 3], ahead: [0., 1., 0.], long: 0.2, wide: 0.1, droop: 0.6, fold: 0.15, roll: 0., parts: 3, cell: BLANK, tone: [1.; 3], foot: 0., lift: 0.3, top: [0., 1., 0.] }
    }
}
impl Builder {
    pub fn strip(&mut self, s: &Strip) {
        let mut ahead = unit(s.ahead);
        let flat = cross(ahead, s.top);
        let mut side = if len(flat) < 0.05 { [1., 0., 0.] } else { unit(flat) };
        side = rotate(side, ahead, s.roll);
        let step = s.long / s.parts as f32;
        // 잎자루 자리보다 아래로 내려온 귀는 거꾸로 이어 그린다.
        let mut at = sub(s.at, mul(ahead, s.long * s.foot));
        let bend = cross(ahead, [0., -1., 0.]);
        let bend = if len(bend) < 0.05 { side } else { unit(bend) };
        let start = self.mesh.corners.len() as u32;
        for i in 0..=s.parts {
            let t = i as f32 / s.parts as f32;
            let over = cross(side, ahead);
            let over = if dot(over, s.top) < 0. && s.roll.abs() < 1.6 { mul(over, -1.) } else { over };
            for (u, k) in [(0., -1.), (0.5, 0.), (1., 1.)] {
                let p = add(at, add(mul(side, k * s.wide / 2.), mul(over, s.fold * s.wide * f32::abs(k))));
                let tilt = sub(over, mul(side, k * s.fold * 1.6));
                let n = unit(add(unit(tilt), mul(s.top, s.lift)));
                self.mesh.corners.push(Corner { at: p, normal: n, uv: s.cell.uv(u, 1. - t), tone: s.tone });
            }
            if ahead[1] > -0.93 {
                ahead = unit(rotate(ahead, bend, s.droop / s.parts as f32));
            }
            at = add(at, mul(ahead, step));
            // 흙 속으로 들어가지 않고 그 위에 눕는다.
            at[1] = at[1].max(0.012);
        }
        for i in 0..s.parts as u32 {
            for k in 0..2 {
                let a = start + i * 3 + k;
                self.mesh.faces.extend([[a, a + 1, a + 4], [a, a + 4, a + 3]]);
            }
        }
    }
    /// 굽은 줄기. 점마다 굵기가 있다.
    pub fn stem(&mut self, points: &[(V3, f32)], sides: usize, tone: V3) {
        let start = self.mesh.corners.len() as u32;
        let uv = BLANK.uv(0.5, 0.5);
        for (i, (p, r)) in points.iter().enumerate() {
            let along = unit(sub(points[(i + 1).min(points.len() - 1)].0, points[i.saturating_sub(1)].0));
            let u = unit(cross(along, if along[1].abs() > 0.9 { [1., 0., 0.] } else { [0., 1., 0.] }));
            let v = cross(along, u);
            for k in 0..sides {
                let (s, c) = (k as f32 / sides as f32 * TAU).sin_cos();
                let n = add(mul(u, c), mul(v, s));
                self.mesh.corners.push(Corner { at: add(*p, mul(n, *r)), normal: n, uv, tone });
            }
        }
        let n = sides as u32;
        for i in 0..points.len() as u32 - 1 {
            for k in 0..n {
                let (a, b) = (start + i * n + k, start + i * n + (k + 1) % n);
                self.mesh.faces.extend([[a, b, b + n], [a, b + n, a + n]]);
            }
        }
    }
    /// 휜 줄기의 끝.
    pub fn arc(&mut self, from: V3, to: V3, sag: V3, r: [f32; 2], sides: usize, tone: V3) {
        let mid = add(mul(add(from, to), 0.5), sag);
        self.stem(&[(from, r[0]), (mid, (r[0] + r[1]) / 2.), (to, r[1])], sides, tone);
    }
}

/// 작은 잎이 달린 가지를 따로 그려 한 칸에 담는다. 밑동이 아래 가운데다.
fn spray(b: &Builder, sheet: &Picture, cell: Cell, wide: f32, tall: f32) -> Picture {
    let scene = Scene { meshes: vec![Mesh { picture: Some(0), thin: 0.6, ..b.mesh.clone() }], pictures: vec![sheet.clone()] };
    let [w, h] = cell.size();
    let cam = Camera::flat([0., tall / 2., 5.], [0., tall / 2., 0.], tall / 2.);
    // 앱에서 다시 빛을 받으므로 겹친 잎 사이의 그늘만 옅게 남긴다.
    let light = Light { toward: unit([-0.35, 0.65, 0.8]), sun: [0.62; 3], sky: [0.80; 3], ground: [0.52; 3] };
    let full = draw(&scene, &cam, (h as f32 * wide / tall) as usize, h, 4, Show::Lit, &light);
    let mut out = Picture::new(w, h);
    for y in 4..h - 4 {
        for x in 4..w - 4 {
            out.texels[y * w + x] = full.texels[y * full.width + x * full.width / w];
        }
    }
    out
}

pub fn atlas() -> Picture {
    let mut out = Picture::new(SIDE, SIDE);
    for t in &mut out.texels {
        *t = [0.05, 0.09, 0.03, 0.];
    }
    let place = |out: &mut Picture, cell: Cell, mut p: Picture| {
        bleed(&mut p);
        out.paste(&p, [cell.0[0] * UNIT, cell.0[1] * UNIT]);
    };
    let single = |cell: Cell, l: Leaf| leaf(&l, cell.size()[0], cell.size()[1]);
    let green = |c: u32| hex(c);
    // 홍학꽃의 잎: 짙은 초록에 옅은 맥이 또렷하다.
    let heart = |i: u32, body, vein| Leaf { outline: Outline::Heart, body, vein, veins: 6., sweep: 0.6, strength: 0.5, seed: 3 + i, ..Leaf::default() };
    place(&mut out, HEART[0], single(HEART[0], heart(0, green(0x3f6d3c), green(0x9fbf8e))));
    place(&mut out, HEART[1], single(HEART[1], heart(1, green(0x5b8a4e), green(0xc3d8a8))));
    place(&mut out, SPATHE, single(SPATHE, Leaf { outline: Outline::Heart, body: green(0xc4242e), vein: green(0xe25a58), veins: 5., sweep: 0.9, strength: 0.4, seed: 9, ..Leaf::default() }));
    let lime = |seed, body, blotch, mottle| Leaf { outline: Outline::Blade { widest: 0.45, tip: 0.85 }, body, vein: green(0xb9cf74), veins: 5., sweep: 0.8, strength: 0.45, edge: green(0xa9c65a), rim: 0.3, blotch, mottle, seed };
    place(&mut out, LIME[0], single(LIME[0], lime(21, green(0x6c9a3a), green(0xb4cc62), 0.5)));
    place(&mut out, LIME[1], single(LIME[1], lime(22, green(0x8ab049), green(0xd0dc84), 0.7)));
    let mut blank = Picture::new(UNIT, UNIT);
    blank.texels.fill([1.; 4]);
    out.paste(&blank, [BLANK.0[0] * UNIT, BLANK.0[1] * UNIT]);
    // 관음죽의 잎 갈래: 나란한 골과 뭉툭한 끝.
    place(&mut out, FINGER, single(FINGER, Leaf { outline: Outline::Strap, body: green(0x4d7f38), vein: green(0x86ab5c), veins: 0.01, sweep: 0., strength: 0.35, seed: 31, ..Leaf::default() }));
    place(&mut out, LANCE, single(LANCE, Leaf { outline: Outline::Blade { widest: 0.42, tip: 1.25 }, body: green(0x35603a), vein: green(0x6d9160), veins: 12., sweep: 0.7, strength: 0.18, seed: 41, ..Leaf::default() }));
    place(&mut out, BRIGHT, single(BRIGHT, Leaf { outline: Outline::Blade { widest: 0.4, tip: 1.2 }, body: green(0x68a03e), vein: green(0xa5c96e), veins: 9., sweep: 0.8, strength: 0.25, seed: 43, ..Leaf::default() }));
    place(&mut out, STRAP, single(STRAP, Leaf { outline: Outline::Blade { widest: 0.35, tip: 0.8 }, body: green(0x41703a), vein: green(0x7fa35c), veins: 0.01, sweep: 0., strength: 0.3, edge: green(0x89a562), rim: 0.12, seed: 47, ..Leaf::default() }));
    let croton = |seed, body, vein, blotch, mottle| Leaf { outline: Outline::Blade { widest: 0.5, tip: 0.9 }, body, vein, veins: 9., sweep: 0.7, strength: 0.9, blotch, mottle, seed, ..Leaf::default() };
    place(&mut out, CROTON[0], single(CROTON[0], croton(51, green(0x35592c), green(0xd9b23a), green(0xc99a2c), 0.6)));
    place(&mut out, CROTON[1], single(CROTON[1], croton(52, green(0x5a2a22), green(0xd2562e), green(0x9c3527), 0.8)));
    place(&mut out, SMALL[0], single(SMALL[0], Leaf { outline: Outline::Blade { widest: 0.4, tip: 1.3 }, body: green(0x477a37), vein: green(0x84a765), veins: 7., sweep: 0.4, strength: 0.4, seed: 61, ..Leaf::default() }));
    place(&mut out, SMALL[1], single(SMALL[1], Leaf { outline: Outline::Blade { widest: 0.5, tip: 0.9 }, body: green(0x5f7d4e), vein: green(0xaec092), veins: 4., sweep: 0.6, strength: 0.3, edge: green(0xe6e3c4), rim: 0.55, blotch: green(0xe3e0bf), mottle: 0.5, seed: 62 }));
    place(&mut out, ROUND, single(ROUND, Leaf { outline: Outline::Blade { widest: 0.55, tip: 0.6 }, body: green(0x3a6440), vein: green(0x6f9468), veins: 6., sweep: 0.5, strength: 0.3, seed: 63, ..Leaf::default() }));

    for (i, cell) in FROND.into_iter().enumerate() {
        let sheet = out.clone();
        place(&mut out, cell, spray(&frond(i as u64), &sheet, cell, 0.36, 0.72));
    }
    for (i, cell) in FIG.into_iter().enumerate() {
        let sheet = out.clone();
        place(&mut out, cell, spray(&fig_twig(i as u64), &sheet, cell, 0.42, 0.42));
    }
    for (i, cell) in WHORL.into_iter().enumerate() {
        let sheet = out.clone();
        place(&mut out, cell, spray(&whorl_twig(i as u64), &sheet, cell, 0.34, 0.34));
    }
    for (i, cell) in CREAM.into_iter().enumerate() {
        let sheet = out.clone();
        place(&mut out, cell, spray(&cream_twig(i as u64), &sheet, cell, 0.2, 0.2));
    }
    out
}

/// 아라우카리아의 가지 하나. 곁가지가 깃처럼 두 줄로 나고 짧은 바늘잎이 빽빽하다.
fn frond(seed: u64) -> Builder {
    let mut b = Builder::default();
    let mut dice = Dice::new(700 + seed);
    let bark = hex(0x6d7a45);
    b.arc([0., 0.01, 0.], [0., 0.68, 0.], [0.006, 0., 0.], [0.0035, 0.0012], 4, bark);
    let needles = |b: &mut Builder, dice: &mut Dice, from: V3, to: V3, fresh: f32| {
        let along = sub(to, from);
        let count = (len(along) / 0.0017) as usize;
        for i in 0..count {
            let t = (i as f32 + 0.5) / count as f32;
            let turn = i as f32 * 2.4;
            let u = unit(cross(along, [0., 0., 1.]));
            let out = add(mul(u, turn.cos()), mul([0., 0., 1.], turn.sin()));
            let tone = mix(hex(0x376231), hex(0x8fb55a), (fresh * 0.5 + 0.55 * t * t + dice.any(-0.1, 0.15)).clamp(0., 1.));
            let at = add(from, mul(along, t));
            let ahead = add(mul(unit(along), 0.95), mul(out, 0.75));
            let long = dice.any(0.0105, 0.0145) * (1. - 0.35 * t);
            let tip = add(at, mul(unit(ahead), long));
            // 바늘 하나는 세모 하나면 된다.
            let wide = mul(unit(cross(ahead, [0., 0., 1.])), 0.0021);
            let start = b.mesh.corners.len() as u32;
            for p in [sub(at, wide), add(at, wide), tip] {
                b.mesh.corners.push(Corner { at: p, normal: unit(add(out, [0., 0., 0.8])), uv: BLANK.uv(0.5, 0.5), tone });
            }
            b.mesh.faces.push([start, start + 1, start + 2]);
        }
    };
    for i in 0..60 {
        let t = (i as f32 + 0.8) / 61.;
        let side = if i % 2 == 0 { 1. } else { -1. };
        let y = 0.03 + 0.62 * t;
        // 밑동 쪽은 짧고 가운데에서 가장 길다가 끝으로 줄어든다.
        let long = 0.168 * (PI * (0.12 + 0.83 * t)).sin().powf(0.7) * dice.any(0.88, 1.08);
        let lean = dice.any(0.85, 1.05) - 0.25 * t;
        let from = [0., y, dice.any(-0.004, 0.004)];
        let mid = add(from, [side * lean.sin() * long * 0.55, lean.cos() * long * 0.55, 0.01]);
        let to = add(mid, [side * (lean + 0.25).sin() * long * 0.45, (lean + 0.25).cos() * long * 0.45, 0.]);
        b.stem(&[(from, 0.0011), (mid, 0.0008), (to, 0.0005)], 3, bark);
        needles(&mut b, &mut dice, from, mid, 0.1);
        needles(&mut b, &mut dice, mid, to, 0.45);
    }
    needles(&mut b, &mut dice, [0., 0.02, 0.], [0., 0.70, 0.], 0.2);
    b
}
/// 벤자민고무나무의 처진 잔가지.
fn fig_twig(seed: u64) -> Builder {
    let mut b = Builder::default();
    let mut dice = Dice::new(800 + seed);
    let bark = hex(0x7d735a);
    let mut shoot = |b: &mut Builder, from: V3, turn: f32, long: f32, count: usize| {
        let mut points = vec![];
        let (mut at, mut a) = (from, turn);
        for i in 0..=8 {
            points.push((at, 0.0022 * (1. - i as f32 / 10.)));
            at = add(at, mul([a.sin(), a.cos(), 0.], long / 8.));
            a += dice.any(-0.05, 0.05) + turn * 0.03;
        }
        b.stem(&points, 3, bark);
        for i in 0..count {
            let t = (i as f32 + 0.6) / count as f32 * 7.99;
            let (p, q) = (points[t as usize].0, points[t as usize + 1].0);
            let at = mix(p, q, t.fract());
            let side = if i % 2 == 0 { 1. } else { -1. };
            let ahead = [a.sin() * 0.7 + side * dice.any(0.5, 1.), 0.7 * a.cos() + dice.any(-0.75, 0.25), dice.any(-0.2, 0.7)];
            let tone = mul([1.; 3], dice.any(0.78, 1.3));
            let long = dice.any(0.066, 0.094) * (1. - 0.03 * t);
            b.strip(&Strip { at, ahead, long, wide: long * 0.44, droop: dice.any(0.2, 0.8), fold: 0.12, roll: dice.any(-0.7, 0.7), parts: 3, cell: SMALL[0], tone, foot: 0., lift: 0.2, top: [0., 0.45, 1.], ..Strip::default() });
        }
    };
    shoot(&mut b, [0., 0., 0.], 0.06, 0.37, 19);
    shoot(&mut b, [0.004, 0.06, 0.], 0.75, 0.23, 14);
    shoot(&mut b, [0.006, 0.11, 0.], -0.72, 0.22, 14);
    shoot(&mut b, [0.01, 0.19, 0.], 0.55, 0.17, 10);
    shoot(&mut b, [0.01, 0.23, 0.], -0.5, 0.14, 9);
    b
}
/// 가는 잎이 돌려나는 검푸른 떨기나무.
fn whorl_twig(seed: u64) -> Builder {
    let mut b = Builder::default();
    let mut dice = Dice::new(900 + seed);
    let ends = [([0.0, 0.25], 0.0), ([-0.085, 0.19], -0.5), ([0.09, 0.17], 0.5), ([-0.05, 0.09], -0.7), ([0.055, 0.07], 0.8)];
    for (end, turn) in ends {
        let to = [end[0], end[1], dice.any(-0.02, 0.03)];
        b.arc([0., 0., 0.], to, [turn * 0.02, 0., 0.], [0.0026, 0.0018], 3, hex(0x6b6247));
        for i in 0..17 {
            let a = i as f32 * 2.4 + dice.any(0., 0.5);
            let up = dice.any(-0.25, 0.75);
            let ahead = [a.cos() + turn * 0.4, up, a.sin() * 0.9 + 0.2];
            let long = dice.any(0.075, 0.1);
            let tone = mul([0.92, 1., 0.98], dice.any(0.7, 1.35));
            b.strip(&Strip { at: add(to, [0., -0.02 * (i as f32 / 13.), 0.]), ahead, long, wide: long * 0.27, droop: dice.any(0.3, 0.8), fold: 0.1, roll: dice.any(-0.4, 0.4), parts: 3, cell: LANCE, tone, foot: 0., lift: 0.2, top: [0., 0.45, 1.], ..Strip::default() });
        }
    }
    b
}
/// 흰 무늬가 있는 잔잎.
fn cream_twig(seed: u64) -> Builder {
    let mut b = Builder::default();
    let mut dice = Dice::new(1000 + seed);
    for s in 0..7 {
        let turn = (s as f32 - 3.) * 0.27 + dice.any(-0.08, 0.08);
        let long = 0.175 * (1. - 0.12 * (s as f32 - 3.).abs()) * dice.any(0.85, 1.);
        let to = [turn.sin() * long, turn.cos() * long, dice.any(-0.01, 0.02)];
        b.arc([0., 0., 0.], to, [turn * 0.01, 0., 0.], [0.0011, 0.0006], 3, hex(0x74684a));
        for i in 0..22 {
            let t = (i as f32 + 1.) / 22.;
            let at = mul(to, t);
            let a = i as f32 * 2.6 + dice.any(0., 1.);
            let long = dice.any(0.015, 0.024);
            let cell = if dice.next() < 0.72 { SMALL[1] } else { SMALL[0] };
            b.strip(&Strip { at, ahead: [a.cos() + turn * 0.4, dice.any(0.1, 0.9), 0.6 * a.sin() + 0.3], long, wide: long * 0.62, droop: 0.3, fold: 0.1, roll: dice.any(-0.5, 0.5), parts: 2, cell, tone: mul([1.; 3], dice.any(0.75, 1.15)), foot: 0., lift: 0.2, top: [0., 0.45, 1.], ..Strip::default() });
        }
    }
    b
}

const STALK: u32 = 0x5f7d3a;
/// 이름, 앱에서 쓰는 키(m), 만드는 함수.
pub struct Plant {
    pub name: &'static str,
    pub kinds: u64,
    pub build: fn(u64) -> Builder,
}
pub const PLANTS: [Plant; 14] = [
    Plant { name: "anthurium", kinds: 4, build: anthurium },
    Plant { name: "lime", kinds: 4, build: lime },
    Plant { name: "rhapis", kinds: 3, build: rhapis },
    Plant { name: "whorl", kinds: 3, build: whorl },
    Plant { name: "cream", kinds: 3, build: cream },
    Plant { name: "norfolk", kinds: 3, build: norfolk },
    Plant { name: "fig", kinds: 3, build: fig },
    Plant { name: "lance", kinds: 3, build: |s| clump(s, LANCE, 40, 0.34, 0.24, 0.55) },
    Plant { name: "bright", kinds: 3, build: |s| clump(s, BRIGHT, 34, 0.25, 0.36, 0.42) },
    Plant { name: "strap", kinds: 3, build: strap },
    Plant { name: "croton", kinds: 3, build: croton },
    Plant { name: "tiered", kinds: 3, build: tiered },
    Plant { name: "heart", kinds: 3, build: |s| hearts(s, false) },
    Plant { name: "vine", kinds: 3, build: vine },
];

fn anthurium(seed: u64) -> Builder {
    hearts(seed, true)
}
/// 긴 잎자루 끝에 심장꼴 잎이 처져 달린다. 키 0.5 m.
fn hearts(seed: u64, flowers: bool) -> Builder {
    let mut b = Builder::default();
    let mut dice = Dice::new(100 + seed);
    let count = 21;
    for i in 0..count {
        let t = (i as f32 + 0.5) / count as f32;
        let turn = i as f32 * 2.399 + dice.any(-0.3, 0.3);
        // 바깥 잎은 낮고 안쪽 잎은 높다.
        let reach = 0.05 + 0.20 * t.sqrt() * dice.any(0.8, 1.15);
        let high = (0.43 - 0.29 * t) * dice.any(0.88, 1.12);
        let out = around(turn);
        let foot = mul(out, 0.03);
        let tip = add(mul(out, reach), [0., high, 0.]);
        b.arc(foot, tip, add(mul(out, -0.02), [0., 0.03, 0.]), [0.0035, 0.0025], 3, hex(STALK));
        let long = dice.any(0.17, 0.235);
        let ahead = add(out, [0., dice.any(-0.75, 0.1), 0.]);
        let cell = HEART[usize::from(dice.next() < 0.33)];
        b.strip(&Strip { at: tip, ahead, long, wide: long * dice.any(0.68, 0.8), droop: dice.any(0.5, 1.1), fold: 0.09, roll: dice.any(-0.45, 0.45), parts: 4, cell, tone: mul([1.; 3], dice.any(0.78, 1.15)), foot: HEART_FOOT, lift: 0.3, ..Strip::default() });
    }
    for i in 0..if flowers { 6 + seed % 3 } else { 0 } {
        let turn = i as f32 * 2.1 + dice.any(0., 1.);
        let out = around(turn);
        let high = dice.any(0.36, 0.52);
        let tip = add(mul(out, dice.any(0.08, 0.2)), [0., high, 0.]);
        b.arc(mul(out, 0.02), tip, [0., 0.02, 0.], [0.003, 0.0022], 3, hex(0x7a7a3c));
        let long = dice.any(0.075, 0.1);
        let ahead = add(mul(out, 0.45), [0., dice.any(0.6, 1.2), 0.]);
        let top = unit(add(out, [0., 0.5, 0.]));
        b.strip(&Strip { top, at: tip, ahead, long, wide: long * 0.92, droop: dice.any(0.1, 0.6), fold: 0.12, roll: dice.any(-0.4, 0.4), parts: 3, cell: SPATHE, tone: mul([1.; 3], dice.any(0.85, 1.2)), foot: HEART_FOOT, lift: 0.4, ..Strip::default() });
        let up = unit(add(mul(out, 0.9), [0., 1., 0.]));
        b.stem(&[(tip, 0.0036), (add(tip, mul(up, 0.03)), 0.0038), (add(tip, mul(up, 0.056)), 0.0018)], 5, hex(0xe3a27c));
    }
    b
}
/// 옅은 연두의 둥근 잎이 가지 끝마다 모여 덮는 낮은 덤불. 키 0.36 m.
fn lime(seed: u64) -> Builder {
    let mut b = Builder::default();
    let mut dice = Dice::new(200 + seed);
    let shoots = 50;
    for s in 0..shoots {
        let t = ((s as f32 + 0.5) / shoots as f32).sqrt();
        let turn = s as f32 * 2.399 + dice.any(-0.2, 0.2);
        let out = around(turn);
        let high = 0.33 * (1. - 0.93 * t * t).sqrt() * dice.any(0.82, 1.1);
        let tip = add(mul(out, 0.24 * t), [0., high, 0.]);
        if s % 2 == 0 {
            b.arc(mul(out, 0.05 * t), tip, mul(out, 0.02), [0.002, 0.0013], 3, hex(0x7b8a4a));
        }
        let top = unit(add(mul(out, 0.9 * t), [0., 1., 0.]));
        for i in 0..6 {
            let a = i as f32 * 2.4 + dice.any(0., 0.6);
            let around = add(mul(unit(cross(top, [0.3, 0.1, 1.])), a.cos()), mul(unit(cross(top, [1., 0.1, -0.3])), a.sin()));
            let inner = i as f32 / 6.;
            let long = dice.any(0.055, 0.08) * (1.1 - 0.45 * inner);
            let ahead = add(around, mul(top, dice.any(-0.1, 0.35) + 0.5 * inner));
            let cell = LIME[usize::from(dice.next() < 0.45)];
            let tone = mul([1.; 3], (0.62 + 0.5 * high / 0.33) * dice.any(0.85, 1.12));
            b.strip(&Strip { at: add(tip, mul(top, 0.02 * inner)), ahead, long, wide: long * 0.64, droop: dice.any(0.3, 0.8), fold: 0.1, roll: dice.any(-0.3, 0.3), parts: 2, cell, tone, foot: 0., lift: 0.5, ..Strip::default() });
        }
    }
    b
}
/// 관음죽. 마디 있는 가는 대 끝에 부채꼴로 갈라진 잎이 난다. 키 1.6 m.
fn rhapis(seed: u64) -> Builder {
    let mut b = Builder::default();
    let mut dice = Dice::new(300 + seed);
    for s in 0..8 {
        let out = around(s as f32 * 2.399 + dice.any(-0.3, 0.3));
        let foot = mul(out, 0.03 + 0.025 * s as f32);
        let high = [1.25, 1.02, 0.86, 1.1, 0.66, 0.78, 0.5, 0.4][s];
        let top = add(foot, add(mul(out, 0.10 * high), [0., high, 0.]));
        b.arc(foot, top, mul(out, -0.02), [0.011, 0.008], 5, hex(0x55603a));
        for i in 0..8 {
            let k = i as f32 / 7.;
            let away = around(i as f32 * 2.399 + s as f32);
            let from = mix(foot, top, 0.62 + 0.38 * k);
            let up = 0.25 + 1.1 * k;
            let hub = add(from, mul(unit(add(away, [0., up, 0.])), dice.any(0.17, 0.27)));
            b.arc(from, hub, [0., 0.015, 0.], [0.0035, 0.0025], 3, hex(STALK));
            let ahead = unit(add(away, [0., up - 0.35, 0.]));
            let side = unit(cross(ahead, [0., 1., 0.]));
            let fingers = 7;
            let young = k * dice.any(0.6, 1.);
            for f in 0..fingers {
                let spread = (f as f32 / (fingers - 1) as f32 - 0.5) * 2.9;
                let dir = add(mul(ahead, spread.cos()), mul(side, spread.sin()));
                let long = dice.any(0.23, 0.29) * (1. - 0.16 * spread.abs());
                let tone = mul(mix([0.72, 0.80, 0.80], [1.35, 1.32, 0.85], young), dice.any(0.86, 1.1));
                b.strip(&Strip { at: hub, ahead: dir, long, wide: 0.043, droop: dice.any(0.5, 1.1), fold: 0.12, roll: 0., parts: 3, cell: FINGER, tone, foot: 0., lift: 0.3, ..Strip::default() });
            }
        }
    }
    b
}
/// 가는 잎이 돌려나는 떨기나무. 키 0.6 m.
fn whorl(seed: u64) -> Builder {
    let mut b = Builder::default();
    let mut dice = Dice::new(400 + seed);
    for s in 0..38 {
        let t = ((s as f32 + 0.5) / 38.).sqrt();
        let out = around(s as f32 * 2.399 + dice.any(-0.2, 0.2));
        let high = 0.52 * (1. - 0.85 * t * t).sqrt() * dice.any(0.8, 1.05);
        let tip = add(mul(out, 0.24 * t), [0., high * 0.62, 0.]);
        b.arc(mul(out, 0.03), tip, [0., 0., 0.], [0.005, 0.003], 3, hex(0x5a5038));
        for i in 0..2 {
            let ahead = add(mul(around(s as f32 * 2.399 + i as f32 * 1.7), 0.3 + 0.8 * t), [0., 0.9 - 0.5 * t, 0.]);
            b.strip(&Strip { at: add(tip, [0., -0.03, 0.]), ahead, long: 0.27, wide: 0.27, droop: 0.4, fold: 0.16, roll: dice.any(-0.8, 0.8), parts: 2, cell: WHORL[(s + i) % 2], tone: mul([1.; 3], (0.6 + 0.45 * high / 0.52) * dice.any(0.85, 1.1)), foot: 0., lift: 0.7, ..Strip::default() });
        }
    }
    b
}
/// 땅을 덮는 흰 무늬 잔잎. 키 0.2 m.
fn cream(seed: u64) -> Builder {
    let mut b = Builder::default();
    let mut dice = Dice::new(500 + seed);
    for s in 0..40 {
        let t = ((s as f32 + 0.5) / 40.).sqrt();
        let a = s as f32 * 2.399;
        let out = around(a + dice.any(-0.3, 0.3));
        let ahead = add(mul(out, 0.35 + 0.9 * t), [0., 1.1 - 0.4 * t, 0.]);
        b.strip(&Strip { at: mul(out, 0.1 * t), ahead, long: dice.any(0.15, 0.2), wide: 0.18, droop: 0.6, fold: 0.12, roll: dice.any(-0.7, 0.7), parts: 2, cell: CREAM[s % 2], tone: mul([1.; 3], dice.any(0.8, 1.1)), foot: 0., lift: 0.8, ..Strip::default() });
    }
    b
}
/// 아라우카리아. 층층이 돌려난 가지가 둥글게 늘어진다. 키 2 m.
fn norfolk(seed: u64) -> Builder {
    let mut b = Builder::default();
    let mut dice = Dice::new(600 + seed);
    let high = 2.0;
    let lean = dice.any(-0.03, 0.03);
    let trunk = |k: f32| [lean * (k * 4.).sin(), high * 0.93 * k, lean * 0.7 * (k * 5.).cos()];
    let points: Vec<_> = (0..9).map(|i| (trunk(i as f32 / 8.), 0.019 * (1. - i as f32 / 8.) + 0.004)).collect();
    b.stem(&points, 6, hex(0x5d4c37));
    let tiers = 9;
    for i in 0..tiers {
        let k = (i as f32 / (tiers - 1) as f32).powf(0.92);
        let at = trunk(0.07 + 0.92 * k + if k > 0. && k < 1. { dice.any(-0.025, 0.025) } else { 0. });
        let start = dice.any(0., TAU);
        let count = if k > 0.9 { 6 } else { 11 };
        for j in 0..count {
            let out = around(start + (j as f32 + dice.any(-0.18, 0.18)) * TAU / count as f32);
            let long = (0.74 - 0.38 * k.powf(1.8)) * dice.any(0.74, 1.12) * if i < 1 { 0.85 } else { 1. };
            // 위쪽 가지는 들리고 아래쪽은 처진다. 끝은 모두 숙는다.
            let ahead = add(out, [0., 0.12 + 0.6 * k + dice.any(-0.22, 0.22), 0.]);
            let tone = mul(mix([0.74, 0.80, 0.78], [1.12, 1.12, 0.95], k), dice.any(0.86, 1.1));
            b.strip(&Strip { at, ahead, long, wide: long * 0.6, droop: 1.2 + 0.3 * (1. - k) + dice.any(-0.15, 0.2), fold: -0.24, roll: dice.any(-0.14, 0.14), parts: 6, cell: FROND[(i + j) % 2], tone, foot: 0.02, lift: 0.5, ..Strip::default() });
        }
    }
    // 꼭대기의 새순.
    for j in 0..4 {
        let ahead = add(mul(around(j as f32 * 1.7), 0.45), [0., 1., 0.]);
        b.strip(&Strip { at: trunk(0.98), ahead, long: 0.17, wide: 0.08, droop: 0.4, fold: -0.1, parts: 3, cell: FROND[j % 2], tone: [1.15, 1.15, 0.9], lift: 0.5, ..Strip::default() });
    }
    b
}
/// 벤자민고무나무. 여러 줄기가 곧게 서고 잔가지가 처진다. 키 2.3 m.
fn fig(seed: u64) -> Builder {
    let mut b = Builder::default();
    let mut dice = Dice::new(1100 + seed);
    let bark = hex(0x857a66);
    let mut n = 0;
    for s in 0..5 {
        let out = around(s as f32 * TAU / 5. + dice.any(-0.4, 0.4));
        let high = [2.0, 1.75, 1.85, 1.5, 1.6][s];
        let foot = mul(out, 0.05);
        let mut points = vec![];
        for i in 0..=7 {
            let t = i as f32 / 7.;
            let sway = [dice.any(-0.02, 0.02), 0., dice.any(-0.02, 0.02)];
            points.push((add(foot, add(mul(out, 0.17 * t * t + 0.05 * t), add([0., high * t, 0.], sway))), 0.013 * (1. - 0.75 * t)));
        }
        b.stem(&points, 5, bark);
        for i in 0..20 {
            let t = 0.12 + 0.88 * (i as f32 + 0.5) / 20.;
            let f = t * 6.999;
            let from = mix(points[f as usize].0, points[f as usize + 1].0, f.fract());
            let away = unit(add(around(i as f32 * 2.399 + s as f32), mul(out, 0.8)));
            let reach = 0.40 * (PI * (0.22 + 0.62 * t)).sin() * dice.any(0.6, 1.1);
            let tip = add(from, add(mul(away, reach), [0., reach * dice.any(0.2, 0.75), 0.]));
            b.arc(from, tip, [0., 0.03, 0.], [0.0045, 0.002], 3, bark);
            for j in 0..3 {
                let start = mix(from, tip, [0.45, 0.8, 1.][j]);
                let ahead = add(mul(around(dice.any(0., TAU)), 0.55), add(mul(away, 0.8), [0., dice.any(-0.25, 0.75), 0.]));
                let long = dice.any(0.3, 0.4);
                let tone = mul([1., 1., 0.96], (0.68 + 0.42 * t) * dice.any(0.82, 1.15));
                b.strip(&Strip { at: start, ahead, long, wide: long, droop: dice.any(0.7, 1.4), fold: 0.1, roll: dice.any(-1.2, 1.2), parts: 3, cell: FIG[n % 2], tone, foot: 0., lift: 0.6, ..Strip::default() });
                n += 1;
            }
        }
    }
    b
}
/// 밑동에서 넓은 잎이 비스듬히 솟는 포기.
fn clump(seed: u64, cell: Cell, count: usize, long: f32, wide: f32, spread: f32) -> Builder {
    let mut b = Builder::default();
    let mut dice = Dice::new(1200 + seed + cell.0[0] as u64 * 10);
    for i in 0..count {
        let t = (i as f32 + 0.5) / count as f32;
        let out = around(i as f32 * 2.399 + dice.any(-0.25, 0.25));
        let up = 2.6 - 2.2 * t;
        let stalk = long * dice.any(0.3, 0.55);
        let dir = unit(add(out, [0., up + 0.4, 0.]));
        let foot = mul(out, 0.05 * spread + 0.04);
        let tip = add(foot, mul(dir, stalk));
        b.arc(foot, tip, [0.; 3], [0.004, 0.003], 3, hex(STALK));
        let size = long * dice.any(0.78, 1.1);
        b.strip(&Strip { at: tip, ahead: add(out, [0., up, 0.]), long: size, wide: size * wide, droop: dice.any(0.6, 1.2), fold: 0.14, roll: dice.any(-0.35, 0.35), parts: 4, cell, tone: mul([1.; 3], (1.08 - 0.35 * t) * dice.any(0.85, 1.12)), foot: 0., lift: 0.3, ..Strip::default() });
    }
    b
}
/// 드라세나. 긴 띠 잎이 줄기 끝에서 사방으로 휘어 내린다. 키 0.9 m.
fn strap(seed: u64) -> Builder {
    let mut b = Builder::default();
    let mut dice = Dice::new(1300 + seed);
    for (s, high) in [0.34, 0.18, 0.08].into_iter().enumerate() {
        let foot = mul(around(s as f32 * 2.2 + dice.any(0., 1.)), 0.05);
        let top = add(foot, [0., high, 0.]);
        b.stem(&[(foot, 0.013), (top, 0.011)], 5, hex(0x7c7258));
        for i in 0..22 {
            let t = i as f32 / 22.;
            let out = around(i as f32 * 2.399 + dice.any(-0.2, 0.2));
            let long = dice.any(0.4, 0.56);
            b.strip(&Strip { at: add(top, [0., 0.05 * (1. - t), 0.]), ahead: add(out, [0., 3. * (1. - t) + 0.15, 0.]), long, wide: 0.034, droop: dice.any(0.7, 1.) + 0.7 * (1. - t), fold: 0.18, roll: dice.any(-0.15, 0.15), parts: 5, cell: STRAP, tone: mul([1.; 3], dice.any(0.8, 1.2)), foot: 0., lift: 0.3, ..Strip::default() });
        }
    }
    b
}
/// 크로톤. 노랗고 붉은 두꺼운 잎이 줄기를 따라 난다. 키 0.6 m.
fn croton(seed: u64) -> Builder {
    let mut b = Builder::default();
    let mut dice = Dice::new(1400 + seed);
    for s in 0..3 {
        let foot = mul(around(s as f32 * 2.1), 0.05);
        let high = [0.42, 0.3, 0.24][s];
        let top = add(mul(foot, 2.), [0., high, 0.]);
        b.arc(foot, top, [0.; 3], [0.008, 0.005], 4, hex(0x6a5a44));
        for i in 0..22 {
            let t = i as f32 / 22.;
            let out = around(i as f32 * 2.399 + dice.any(-0.2, 0.2));
            let long = dice.any(0.17, 0.23);
            let cell = CROTON[usize::from(t < 0.55)];
            b.strip(&Strip { at: mix(foot, top, 0.25 + 0.75 * t), ahead: add(out, [0., 0.1 + 1.5 * t, 0.]), long, wide: long * 0.33, droop: dice.any(0.5, 1.), fold: 0.12, roll: dice.any(-0.4, 0.4), parts: 3, cell, tone: mul([1.; 3], dice.any(0.8, 1.15)), foot: 0., lift: 0.3, ..Strip::default() });
        }
    }
    b
}
/// 둥근 잎이 가지 끝마다 공처럼 뭉친 작은 나무. 키 1.8 m.
fn tiered(seed: u64) -> Builder {
    let mut b = Builder::default();
    let mut dice = Dice::new(1500 + seed);
    let bark = hex(0x6b6252);
    let top = [dice.any(-0.08, 0.08), 1.5, dice.any(-0.08, 0.08)];
    b.stem(&[([0., 0., 0.], 0.02), ([0.03, 0.75, 0.02], 0.015), (top, 0.009)], 6, bark);
    for i in 0..15 {
        let t = i as f32 / 14.;
        let from = mix([0.02, 0.45, 0.01], top, t);
        let out = around(i as f32 * 2.399 + seed as f32);
        let end = add(from, add(mul(out, 0.27 * (1. - 0.65 * t)), [0., 0.12, 0.]));
        b.arc(from, end, [0., 0.03, 0.], [0.006, 0.0035], 4, bark);
        for j in 0..40 {
            let y = 1. - 1.7 * (j as f32 + 0.5) / 40.;
            let ring = (1. - y * y).max(0.).sqrt();
            let a = j as f32 * 2.399;
            let dir = [ring * a.cos(), y, ring * a.sin()];
            let long = dice.any(0.07, 0.095);
            b.strip(&Strip { at: add(end, mul(dir, 0.055)), ahead: add(dir, [0., 0.15, 0.]), long, wide: long * 0.46, droop: 0.4, fold: 0.1, roll: dice.any(-0.5, 0.5), parts: 2, cell: ROUND, tone: mul([1.; 3], (0.75 + 0.3 * y) * dice.any(0.8, 1.15)), foot: 0., lift: 0.4, ..Strip::default() });
        }
    }
    b
}
/// 벽을 타고 늘어지는 덩굴 한 폭. 벽은 z = 0, 앞은 +z다. 너비 1 m, 높이 1.3 m.
fn vine(seed: u64) -> Builder {
    let mut b = Builder::default();
    let mut dice = Dice::new(1600 + seed);
    for s in 0..20 {
        let mut at = [(s as f32 + 0.5) / 20. - 0.5 + dice.any(-0.03, 0.03), dice.any(0.75, 1.3), dice.any(0.02, 0.05)];
        let mut points = vec![(at, 0.0025)];
        let long = dice.any(0.45, 0.95);
        for i in 0..(long / 0.05) as usize {
            at = [at[0] + dice.any(-0.018, 0.018), (at[1] - 0.05).max(0.02), (at[2] + dice.any(-0.012, 0.014)).clamp(0.015, 0.11)];
            points.push((at, 0.0018));
            let side = if i % 2 == 0 { 1. } else { -1. };
            let size = dice.any(0.075, 0.125);
            let ahead = [side * dice.any(0.2, 1.), dice.any(-1., -0.2), dice.any(0.2, 0.7)];
            let tone = mul(mix([0.72, 0.78, 0.75], [1.2, 1.2, 0.95], dice.next()), dice.any(0.85, 1.1));
            b.strip(&Strip { at: add(at, [side * 0.02, 0., 0.02]), ahead, long: size, wide: size * 0.72, droop: 0.4, fold: 0.1, roll: dice.any(-0.3, 0.3), parts: 2, cell: HEART[usize::from(dice.next() < 0.3)], tone, foot: HEART_FOOT, lift: 0.4, top: unit([0., 0.45, 1.]) });
        }
        b.stem(&points.into_iter().step_by(3).collect::<Vec<_>>(), 3, hex(STALK));
    }
    b
}
