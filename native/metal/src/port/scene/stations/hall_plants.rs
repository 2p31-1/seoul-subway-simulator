//! 대합실 화단의 식물. 모형은 `native/flora`가 구운 것이고(`scene/flora.rs`), 여기서는 심는 자리를 정한다.
//!
//! 종류는 9호선의 화단 사진을 눈으로 보고 가렸다: 석촌고분(19275)의 홍학꽃과 아라우카리아와
//! 벤자민고무나무, 중앙보훈병원(39116)과 삼전(39176)의 관음죽, 흑석(47165)과 석촌(44595)의
//! 관엽수, 종합운동장(43161)의 크로톤, 언주(25031)의 드라세나, 둔촌오륜(39126)의 덩굴.
//! 이름은 잎과 자란 꼴로 본 추정이고, 크기와 포기의 수는 잰 값이 아니라 어림이다.
use crate::js::{self, PI};
use crate::material::Mat;
use crate::scene::flora;
use crate::scene::geometry::{Batch, random};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    /// 부채꼴 잎의 관음죽.
    Palm,
    /// 벤자민고무나무. 여러 줄기가 곧게 서고 잔잎이 처진다.
    Tree,
    /// 가지가 층을 이루는 아라우카리아.
    Norfolk,
    /// 긴 잎이 밑동에서 솟는 드라세나.
    Strap,
    Heart,
    /// 붉은 꽃턱잎의 홍학꽃.
    Flower,
    Croton,
    /// 연두색 둥근 잎이 덮는 낮은 덤불.
    Low,
    /// 흰 무늬가 든 잔잎. 턱의 가장자리에 깔린다.
    Cream,
    /// 가는 잎이 돌려나는 검푸른 떨기.
    Whorl,
    /// 짙은 피침형 잎의 포기.
    Lance,
    /// 밝은 연두 피침형 잎의 포기.
    Bright,
    /// 둥근 잎이 가지 끝마다 공처럼 뭉친 작은 나무.
    Ball,
}
use Kind::*;
impl Kind {
    #[cfg(test)]
    const ALL: [Self; 13] = [Palm, Tree, Norfolk, Strap, Heart, Flower, Croton, Low, Cream, Whorl, Lance, Bright, Ball];
    fn tall(self) -> bool {
        matches!(self, Palm | Tree | Norfolk | Ball)
    }
    fn model(self) -> &'static str {
        match self {
            Palm => "rhapis",
            Tree => "fig",
            Norfolk => "norfolk",
            Strap => "strap",
            Heart => "heart",
            Flower => "anthurium",
            Croton => "croton",
            Low => "lime",
            Cream => "cream",
            Whorl => "whorl",
            Lance => "lance",
            Bright => "bright",
            Ball => "tiered",
        }
    }
    /// 떼로 심었을 때의 키(m).
    fn usual(self) -> f64 {
        match self {
            Palm | Tree | Norfolk | Ball => 1.6,
            Strap => 0.6,
            Heart | Flower => 0.48,
            Croton | Whorl => 0.45,
            Low => 0.32,
            Cream => 0.15,
            Lance => 0.4,
            Bright => 0.34,
        }
    }
}

/// 식물 한 포기. `y`는 흙의 높이, `h`는 키다.
pub fn plant(b: &Batch, kind: Kind, [d, x]: [f64; 2], y: f64, h: f64, seed: usize) {
    let rng = random(911. + 37. * seed as f64);
    let (turn, light) = (rng.next() * 2. * PI, 0.86 + 0.2 * rng.next());
    flora::herb(b, kind.model(), b.coord(d, x, y), h, turn, seed, light);
}

fn inside(line: &[[f64; 2]], [d, x]: [f64; 2]) -> bool {
    let mut held = false;
    for (i, p) in line.iter().enumerate() {
        let q = line[(i + 1) % line.len()];
        if (p[1] > x) != (q[1] > x) && d < p[0] + (q[0] - p[0]) * (x - p[1]) / (q[1] - p[1]) {
            held = !held;
        }
    }
    held
}
/// 화단의 테 안쪽을 덮는 낮은 풀의 자리.
fn cover(line: &[[f64; 2]], gap: f64) -> Vec<[f64; 2]> {
    let far = |k: usize, pick: fn(f64, f64) -> f64| line.iter().map(|p| p[k]).reduce(pick).unwrap_or(0.);
    let (low, high) = ([far(0, js::min), far(1, js::min)], [far(0, js::max), far(1, js::max)]);
    let rng = random(5081.);
    let mut out = vec![];
    for (i, d) in js::upto(low[0] + gap * 0.5, high[0], gap).enumerate() {
        for x in js::upto(low[1] + gap * if i % 2 == 0 { 0.5 } else { 0.95 }, high[1], gap) {
            let p = [d + (rng.next() - 0.5) * gap * 0.6, x + (rng.next() - 0.5) * gap * 0.6];
            if inside(line, p) {
                out.push(p);
            }
        }
    }
    out
}

/// 심는 한 떼. 가까운 떼의 종류를 따르므로 같은 식물이 한 무더기로 모인다.
fn drift(seeds: &[([f64; 2], Kind)], p: [f64; 2]) -> Option<Kind> {
    let far = |s: &([f64; 2], Kind)| js::hypot(&[s.0[0] - p[0], s.0[1] - p[1]]);
    seeds.iter().min_by(|a, b| far(a).total_cmp(&far(b))).map(|s| s.1)
}
/// 점에서 테까지의 거리.
fn edge(line: &[[f64; 2]], p: [f64; 2]) -> f64 {
    let gap = |(i, a): (usize, &[f64; 2])| {
        let b = line[(i + 1) % line.len()];
        let (u, v) = (b[0] - a[0], b[1] - a[1]);
        let t = (((p[0] - a[0]) * u + (p[1] - a[1]) * v) / (u * u + v * v).max(1e-9)).clamp(0., 1.);
        js::hypot(&[a[0] + u * t - p[0], a[1] + v * t - p[1]])
    };
    line.iter().enumerate().map(gap).fold(f64::MAX, f64::min)
}

/// 화단의 식물을 심는다. 키가 1 m를 넘는 자리에는 `mix`의 나무, 낮은 자리에는 나머지가 온다.
/// 바닥은 낮은 식물이 떼를 지어 덮고, 턱을 따라서는 가장 낮은 것이 깔린다.
pub fn planted(b: &Batch, line: &[[f64; 2]], y: f64, spots: &[[f64; 3]], mix: &[Kind]) {
    let (tall, low): (Vec<Kind>, Vec<Kind>) = mix.iter().partition(|k| k.tall());
    for (i, &[d, x, h]) in spots.iter().enumerate() {
        let from = if h > 1. && !tall.is_empty() || low.is_empty() { &tall } else { &low };
        if let Some(&kind) = from.get(i % from.len().max(1)) {
            plant(b, kind, [d, x], y, h, i);
        }
    }
    let carpet: Vec<Kind> = [Low, Lance, Bright].into_iter().chain(low).collect();
    let seeds: Vec<_> = cover(line, 1.1).into_iter().enumerate().map(|(i, p)| (p, carpet[i % carpet.len()])).collect();
    for (i, p) in cover(line, 0.36).into_iter().enumerate() {
        let rim = edge(line, p) < 0.2;
        let kind = if rim && i % 3 != 0 { Cream } else { drift(&seeds, p).unwrap_or(Low) };
        plant(b, kind, p, y, kind.usual() * (0.88 + 0.06 * (i % 5) as f64), i + 40);
    }
}

/// 석촌고분역의 둥근 화단(19275). 사진에 보이는 순서를 양쪽 긴 변에 한 번씩 되풀이한다.
/// `line`은 턱의 안쪽, `y`는 흙의 높이다.
pub fn gobun(b: &Batch, line: &[[f64; 2]], y: f64) {
    let n = line.len();
    let center = [0, 1].map(|k| line.iter().map(|p| p[k]).sum::<f64>() / n as f64);
    let step = |i: usize| js::hypot(&[0, 1].map(|k| line[(i + 1) % n][k] - line[i % n][k]));
    let round: f64 = (0..n).map(step).sum();
    // 테를 따라 `t`만큼 간 곳에서 안으로 `deep`만큼 들어간 자리.
    let at = |t: f64, deep: f64| {
        let mut left = t.rem_euclid(1.) * round;
        let mut i = 0;
        while i + 1 < n && left > step(i) {
            left -= step(i);
            i += 1;
        }
        let k = left / step(i);
        let p = [0, 1].map(|c| line[i][c] + (line[(i + 1) % n][c] - line[i][c]) * k);
        let r = js::hypot(&[p[0] - center[0], p[1] - center[1]]);
        let k = js::max(0., 1. - deep / r);
        [0, 1].map(|c| center[c] + (p[c] - center[c]) * k)
    };
    let rng = random(19275.);
    let any = |low: f64, high: f64| low + (high - low) * rng.next();
    // 앞줄, 가운뎃줄, 뒷줄의 식물. 한 변을 1로 본다.
    let rows = |t: f64| match t {
        t if t < 0.17 => [Flower, Flower, Heart],
        t if t < 0.35 => [Low, Low, Whorl],
        t if t < 0.42 => [Cream, Low, Whorl],
        t if t < 0.52 => [Flower, Flower, Lance],
        t if t < 0.62 => [Cream, Flower, Lance],
        t if t < 0.72 => [Flower, Flower, Whorl],
        t if t < 0.86 => [Bright, Bright, Whorl],
        _ => [Cream, Bright, Lance],
    };
    let mut seed = 0;
    let narrow = line.iter().map(|p| js::hypot(&[p[0] - center[0], p[1] - center[1]])).fold(f64::MAX, f64::min);
    for row in 0..js::floor(narrow / 0.36) as usize {
        let deep = 0.16 + 0.36 * row as f64;
        // 안으로 갈수록 둘레가 짧다.
        let count = js::ceil(round * js::max(0.2, 1. - deep / narrow * 0.6) / 0.38) as usize;
        for i in 0..count {
            let t = (i as f64 + 0.5 * (row % 2) as f64 + any(-0.2, 0.2)) / count as f64;
            let kind = rows((t * 2.).rem_euclid(1.))[row.min(2)];
            plant(b, kind, at(t, deep + any(-0.06, 0.06)), y, kind.usual() * any(0.85, 1.18), seed);
            seed += 1;
        }
    }
    for side in [0., 0.5] {
        let near = js::min(0.95, narrow * 0.6);
        for (t, deep, kind, h) in [(0.24, 0.62, Palm, 0.95), (0.5, 1., Norfolk, 2.), (0.7, 1.05, Tree, 2.35), (0.84, 0.95, Ball, 1.6), (0.95, 1.1, Norfolk, 1.7)] {
            plant(b, kind, at(side + t / 2., deep * near), y, h, seed);
            seed += 1;
        }
        // 회색의 둥근 정원등. 갓 밑의 살 사이로 빛이 난다.
        let [d, x] = at(side + 0.205, 0.2);
        b.pole(Mat::BASE, d, x, y + 0.09, 0.05, 0.18, 0x6f7375);
        b.pole(Mat::BASE, d, x, y + 0.2, 0.085, 0.02, 0x83878a);
        b.pole(Mat::BASE, d, x, y + 0.25, 0.062, 0.1, 0xf4efe0);
        for h in [0.225, 0.25, 0.275] {
            b.pole(Mat::BASE, d, x, y + h, 0.08, 0.007, 0x83878a);
        }
        b.pole(Mat::BASE, d, x, y + 0.31, 0.12, 0.025, 0x777b7e);
    }
    // 흙을 덮은 나무껍질과, 한쪽 끝의 회백색 자갈.
    for i in 0..420 {
        let t = i as f64 / 420.;
        let stone = (t * 2.).rem_euclid(1.) > 0.78;
        let [d, x] = at(t, any(0.03, if stone { 0.2 } else { 0.5 }));
        let (size, color) = if stone { ([0.035, 0.025, 0.045], [0xa3a7a8, 0x8a9296, 0xc0c1bd][i % 3]) } else { ([0.02, 0.012, 0.06], [0x6b4630, 0x52331f, 0x7d5236][i % 3]) };
        let k = any(0.7, 1.3);
        b.box_r(Mat::BASE, d, x, y + 0.008, size[0] * k, size[1], size[2] * k, color, any(0., PI), any(-0.2, 0.2), any(-0.2, 0.2));
    }
}

/// 대합실 끝 벽을 덮어 흘러내리는 덩굴. `x`는 왼쪽과 오른쪽, `high`는 아래와 위다.
pub fn creeper(b: &Batch, d: f64, x: [f64; 2], high: [f64; 2]) {
    let key = flora::herb_material(b);
    let kinds = flora::herbs("vine");
    let rng = random(39126.);
    let columns = js::max(1., js::round((x[1] - x[0]) / 0.7)) as usize;
    let rows = js::max(1., js::round((high[1] - high[0]) / 0.75)) as usize;
    let (w, h) = ((x[1] - x[0]) / columns as f64, (high[1] - high[0]) / rows as f64);
    for i in 0..columns * rows {
        let (column, row) = (i % columns, i / columns);
        let one = &kinds[(column * 2 + row) % kinds.len()];
        // 폭마다 위아래와 옆으로 겹쳐 이음이 드러나지 않는다.
        let k = [w * 1.35, h * 1.5 / one.tall];
        let light = 0.8 + 0.28 * rng.next();
        let (u, v) = (x[0] + w * (column as f64 + 0.5 + 0.2 * (rng.next() - 0.5)), high[0] + h * (row as f64 - 0.35 * rng.next()));
        let bottom = js::max(v, high[0]);
        b.place_r(&one.shape, key, d - 0.01, u, bottom, k[0], js::min(k[1], (high[1] - bottom) / one.tall), 1., flora::grey(light), PI, 0., 0.);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cover_stays_inside_the_kerb() {
        let line = [[0., 0.], [6., 0.], [6., 1.5], [3., 0.8], [0., 1.5]];
        let spots = cover(&line, 0.34);
        assert!(spots.len() > 40, "{}", spots.len());
        assert!(spots.iter().all(|&p| inside(&line, p)));
        assert!(!inside(&line, [3., 1.2]) && inside(&line, [3., 0.5]));
        assert!((edge(&line, [3., 0.2]) - 0.2).abs() < 1e-9);
    }

    #[test]
    fn every_kind_has_its_own_model() {
        for (i, kind) in Kind::ALL.into_iter().enumerate() {
            assert!(!flora::herbs(kind.model()).is_empty(), "{kind:?}");
            assert!(Kind::ALL[..i].iter().all(|k| k.model() != kind.model()));
        }
    }
}
