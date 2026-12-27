//! 잎 한 장의 그림. 칸의 아래 가운데가 잎자루, 위 가운데가 끝이다.
use crate::raster::{Picture, V3, hex, mix, mul};

/// 되풀이해도 같은 수가 나오는 난수.
#[derive(Clone)]
pub struct Dice(u64);
impl Dice {
    pub fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ 0x51_7c_c1_b7_27_22_0a_95)
    }
    pub fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ z >> 30).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ z >> 27).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ z >> 31) >> 40) as f32 / (1u64 << 24) as f32
    }
    pub fn any(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.next()
    }
}
fn speck(x: i32, y: i32, seed: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x9e37_79b9) ^ (y as u32).wrapping_mul(0x85eb_ca6b) ^ seed.wrapping_mul(0xc2b2_ae35);
    h = (h ^ h >> 15).wrapping_mul(0x2c1b_3c6d);
    h = (h ^ h >> 12).wrapping_mul(0x297a_2d39);
    ((h ^ h >> 15) >> 8) as f32 / (1 << 24) as f32
}
pub fn noise(x: f32, y: f32, seed: u32) -> f32 {
    let (i, j) = (x.floor(), y.floor());
    let ease = |t: f32| t * t * (3. - 2. * t);
    let (f, g) = (ease(x - i), ease(y - j));
    let at = |a: i32, b: i32| speck(i as i32 + a, j as i32 + b, seed);
    (at(0, 0) * (1. - f) + at(1, 0) * f) * (1. - g) + (at(0, 1) * (1. - f) + at(1, 1) * f) * g
}
pub fn step(low: f32, high: f32, v: f32) -> f32 {
    let t = ((v - low) / (high - low)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

#[derive(Clone, Copy)]
pub enum Outline {
    /// 가장 넓은 곳의 자리와 끝의 뾰족함.
    Blade { widest: f32, tip: f32 },
    /// 잎자루 양옆으로 귀가 내려오는 심장꼴. 잎자루는 칸의 0.24 높이에 붙는다.
    Heart,
    /// 끝이 뭉툭한 띠.
    Strap,
}
pub const HEART_FOOT: f32 = 0.24;
impl Outline {
    /// 밑동에서 t만큼 간 곳의 절반 너비. 1이 칸의 끝이다.
    fn half(self, t: f32) -> f32 {
        if !(0. ..=1.).contains(&t) {
            return 0.;
        }
        match self {
            Self::Blade { widest, tip } => {
                let k = if t < widest { t / widest } else { 1. - (t - widest) / (1. - widest) };
                if t < widest { (k * std::f32::consts::FRAC_PI_2).sin().powf(0.75) } else { (k * std::f32::consts::FRAC_PI_2).sin().powf(tip) }
            }
            Self::Heart => {
                let k = (1. - (t - 0.3).max(0.) / 0.7).clamp(0., 1.);
                if t < 0.3 { (1. - ((0.3 - t) / 0.3).powi(2)).max(0.).sqrt() } else { (k * std::f32::consts::FRAC_PI_2).sin().powf(1.25) }
            }
            Self::Strap => step(0., 0.25, t).powf(0.5) * (1. - step(0.86, 1., t)).sqrt(),
        }
    }
}
pub struct Leaf {
    pub outline: Outline,
    pub body: V3,
    pub vein: V3,
    /// 곁맥의 수와 휘는 정도, 세기.
    pub veins: f32,
    pub sweep: f32,
    pub strength: f32,
    /// 가장자리의 색과 너비.
    pub edge: V3,
    pub rim: f32,
    /// 얼룩의 색과 세기.
    pub blotch: V3,
    pub mottle: f32,
    pub seed: u32,
}
impl Default for Leaf {
    fn default() -> Self {
        Self { outline: Outline::Blade { widest: 0.42, tip: 1. }, body: hex(0x3c6b32), vein: hex(0x86a86a), veins: 9., sweep: 0.55, strength: 0.5, edge: hex(0x3c6b32), rim: 0., blotch: hex(0x3c6b32), mottle: 0., seed: 1 }
    }
}
/// 칸을 가득 채우는 잎 한 장. 가장자리 3%는 비워 이웃 칸이 번지지 않게 한다.
pub fn leaf(l: &Leaf, width: usize, height: usize) -> Picture {
    const FINE: usize = 4;
    let (w, h) = (width * FINE, height * FINE);
    let mut out = Picture::new(w, h);
    for row in 0..h {
        for col in 0..w {
            let x = ((col as f32 + 0.5) / w as f32 * 2. - 1.) / 0.95;
            let t = (1. - (row as f32 + 0.5) / h as f32 - 0.02) / 0.96;
            let wave = 0.02 * (noise(t * 9., 3., l.seed) - 0.5);
            let half = l.outline.half(t);
            let mut inside = x.abs() < half + if half > 0.1 { wave } else { 0. };
            if let Outline::Heart = l.outline {
                // 잎자루 위로 파인 틈.
                inside &= !(t < HEART_FOOT && x.abs() < 0.34 * (1. - t / HEART_FOOT).powf(0.7));
            }
            let foot = if let Outline::Heart = l.outline { HEART_FOOT } else { 0. };
            let along = (t - foot) / (1. - foot);
            let across = x.abs() / half.max(0.05);
            // 곁맥은 가운데맥에서 끝 쪽으로 비스듬히 나간다.
            let phase = along * l.veins - x.abs().powf(1.25) * l.veins * l.sweep + 0.25 * noise(x * 3. + 5., t * 5., l.seed + 2);
            let off = (phase - phase.round()).abs() / l.veins;
            let side = (1. - step(0.002, 0.010, off)) * (1. - step(0.7, 0.98, across)) * step(-0.25, 0., along + 0.3 * x.abs());
            let middle = 1. - step(0.008, 0.036 - 0.02 * t, x.abs());
            let vein = (side * 0.75).max(if along > -0.02 { middle } else { 0. }) * l.strength;
            // 맥 사이가 볼록해 빛이 갈린다.
            let puff = 0.88 + 0.22 * (phase * std::f32::consts::TAU).cos().abs() * l.strength.min(0.6) + 0.12 * noise(x * 7. + 9., t * 14., l.seed + 5);
            let spot = step(0.5, 0.62, 0.6 * noise(x * 4. + 20., t * 7. - x.abs() * 3., l.seed + 11) + 0.4 * noise(x * 11., t * 21., l.seed + 13));
            let mut c = mix(l.body, l.blotch, spot * l.mottle);
            c = mix(c, l.edge, if l.rim > 0. { step(1. - l.rim, 1. - 0.4 * l.rim, across) } else { 0. });
            c = mix(mul(c, puff), l.vein, vein);
            if x > 0. {
                c = mul(c, 0.93);
            }
            // 투명한 곳도 잎의 색이어야 멀리서 가장자리가 검어지지 않는다.
            out.texels[row * w + col] = [c[0], c[1], c[2], if inside { 1. } else { 0. }];
        }
    }
    out.half().half()
}
/// 그림의 빈 곳을 가까운 잎의 색으로 채운다.
pub fn bleed(p: &mut Picture) {
    let mut small = vec![p.clone()];
    while small.last().unwrap().width > 1 && small.last().unwrap().height > 1 {
        let next = small.last().unwrap().half();
        small.push(next);
    }
    for y in 0..p.height {
        for x in 0..p.width {
            if p.texels[y * p.width + x][3] >= 0.99 {
                continue;
            }
            if let Some(t) = small.iter().enumerate().skip(1).map(|(k, s)| s.texels[(y >> k).min(s.height - 1) * s.width + (x >> k).min(s.width - 1)]).find(|t| t[3] > 0.02) {
                let own = p.texels[y * p.width + x];
                p.texels[y * p.width + x] = [0, 1, 2, 3].map(|k| if k == 3 { own[3] } else { own[k] * own[3] + t[k] * (1. - own[3]) });
            }
        }
    }
}
