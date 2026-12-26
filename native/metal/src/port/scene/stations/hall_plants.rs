//! 대합실 화단의 식물. 잎의 그림을 코드로 그려 휘어지는 판에 달고, 줄기는 따로 세운다.
//!
//! 종류와 모양은 9호선의 화단 사진을 눈으로 보고 잡았다: 석촌고분(19275)의 아라우카리아와
//! 고무나무와 안스리움, 중앙보훈병원(39116)과 삼전(39176)의 종려죽, 흑석(47165)과 석촌(44595)의
//! 관엽수, 종합운동장(43161)의 크로톤, 언주(25031)의 드라세나, 둔촌오륜(39126)의 덩굴.
//! 잎의 크기와 포기의 수는 잰 값이 아니라 어림이다.
use crate::canvas::{Cap, Pen, canvas_map, css};
use crate::js::{self, PI};
use crate::material::{Mat, Material, mat};
use crate::scene::geometry::{Batch, Random, random};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    /// 부채꼴 잎이 달린 종려죽.
    Palm,
    /// 넓은 잎이 줄기를 따라 나는 고무나무 무리.
    Tree,
    /// 가지가 층을 이루는 아라우카리아.
    Norfolk,
    /// 긴 잎이 밑동에서 솟는 드라세나.
    Strap,
    Heart,
    /// 붉은 꽃턱잎의 안스리움.
    Flower,
    Croton,
    /// 흙을 덮는 낮은 풀.
    Low,
}
use Kind::*;
impl Kind {
    fn tall(self) -> bool {
        matches!(self, Palm | Tree | Norfolk)
    }
    /// 그림에서의 칸.
    fn cell(self) -> [f64; 2] {
        let i = self as usize;
        [(i % 4) as f64, (i / 4) as f64]
    }
}

const CELL: f64 = 512.;
const PLANTS: &str = "Hall plants";

/// 잎 한 장. `at`은 밑동, `turn`은 위에서 오른쪽으로 기운 각, 길이와 너비는 칸에 대한 몫이다.
fn leaf(g: &Pen, at: [f64; 2], turn: f64, long: f64, wide: f64, heart: bool, [body, light]: [&str; 2]) {
    let (l, w) = (long * CELL, wide * CELL);
    g.save();
    g.translate(at[0], at[1]);
    g.rotate(turn);
    let half = |side: f64| {
        g.begin_path();
        if heart {
            g.move_to(0., -l * 0.12);
            g.bezier_curve_to(side * w * 0.35, l * 0.14, side * w * 0.95, -l * 0.08, side * w * 0.55, -l * 0.45);
            g.quadratic_curve_to(side * w * 0.3, -l * 0.78, 0., -l);
        } else {
            g.move_to(0., 0.);
            g.bezier_curve_to(side * w * 0.55, -l * 0.18, side * w * 0.62, -l * 0.62, 0., -l);
        }
        g.close_path();
        g.fill();
    };
    // 두 반쪽을 겹쳐 가운데에 틈이 나지 않게 한다.
    g.set_fill_style(css(body));
    half(-1.);
    half(1.);
    g.set_global_alpha(0.32);
    g.set_fill_style(css(light));
    half(1.);
    g.set_stroke_style(css(light));
    g.set_line_width(js::max(1., w * 0.035));
    g.begin_path();
    g.move_to(0., 0.);
    g.line_to(0., -l * 0.94);
    if heart {
        for (side, t) in [(-1., 0.22), (1., 0.22), (-1., 0.45), (1., 0.45)] {
            g.move_to(0., -l * t);
            g.line_to(side * w * 0.4 * (1.15 - t), -l * (t + 0.2));
        }
    }
    g.stroke();
    g.set_global_alpha(1.);
    g.restore();
}
fn stalk(g: &Pen, a: [f64; 2], b: [f64; 2], wide: f64, color: &str) {
    g.set_stroke_style(css(color));
    g.set_line_cap(Cap::Round);
    g.set_line_width(wide);
    g.begin_path();
    g.move_to(a[0], a[1]);
    g.quadratic_curve_to(a[0] + (b[0] - a[0]) * 0.25, a[1] + (b[1] - a[1]) * 0.6, b[0], b[1]);
    g.stroke();
}

const DEEP: [&str; 2] = ["#2f6630", "#5b984d"];
const FRESH: [&str; 2] = ["#43843a", "#7bb258"];
const PALE: [&str; 2] = ["#64993f", "#abcb68"];
const GREENS: [[&str; 2]; 3] = [DEEP, FRESH, PALE];

/// 칸의 아래 가운데가 밑동이다.
fn draw(kind: Kind, g: &Pen, rng: &Random) {
    let root = [CELL * 0.5, CELL * 0.985];
    let any = |low: f64, high: f64| low + (high - low) * rng.next();
    match kind {
        Palm => {
            let hub = [CELL * 0.5, CELL * 0.6];
            stalk(g, root, hub, 7., "#4b7a35");
            for i in 0..11 {
                let turn = (i as f64 - 5.) * 0.31 + any(-0.05, 0.05);
                let long = 0.53 - 0.022 * (i as f64 - 5.).abs() + any(-0.03, 0.02);
                leaf(g, hub, turn, long * if turn.abs() > 1. { 0.8 } else { 1. }, 0.062, false, GREENS[i % 2]);
            }
        }
        Tree => {
            let point = |t: f64| [root[0] + js::sin(t * 2.4) * 34., root[1] - t * CELL * 0.74];
            for i in 0..12 {
                stalk(g, point(i as f64 / 12.), point((i + 1) as f64 / 12.), 6. - i as f64 * 0.3, "#5a5336");
            }
            for i in 0..25 {
                let t = 0.12 + 0.88 * i as f64 / 24.;
                let side = if i % 2 == 0 { 1. } else { -1. };
                leaf(g, point(t), side * any(0.75, 1.55) * (1.15 - t * 0.75), any(0.2, 0.29), 0.115, false, GREENS[(i * 5 + i / 3) % 3]);
            }
            leaf(g, point(1.), 0.1, 0.19, 0.1, false, PALE);
        }
        Norfolk => {
            for i in 0..34 {
                let t = i as f64 / 33.;
                let at = [root[0], root[1] - t * CELL * 0.94];
                let reach = 0.23 * js::sin(PI * (0.14 + 0.82 * t)) + 0.02;
                for side in [-1., 1.] {
                    let turn = side * any(0.8, 1.0);
                    // 바늘잎이 붙은 잔가지 하나를 가는 잎으로 그린다.
                    leaf(g, at, turn, reach, 0.026, false, GREENS[i % 2]);
                }
            }
            stalk(g, root, [root[0], CELL * 0.05], 5., "#4f6a34");
        }
        Strap => {
            for i in 0..23 {
                let k = (i as f64 * 0.618 % 1.) * 2. - 1.;
                let long = any(0.66, 0.93) * (1. - 0.25 * k * k);
                let tip = [root[0] + k * CELL * 0.45, root[1] - long * CELL * (1. - 0.42 * k * k)];
                let mid = [root[0] + k * CELL * 0.17, root[1] - long * CELL * 0.72];
                let [body, light] = GREENS[i % 3];
                g.set_fill_style(css(body));
                g.begin_path();
                g.move_to(root[0] - 5., root[1]);
                g.quadratic_curve_to(mid[0] - 13., mid[1], tip[0], tip[1]);
                g.quadratic_curve_to(mid[0] + 13., mid[1] + 12., root[0] + 5., root[1]);
                g.close_path();
                g.fill();
                stalk(g, root, [(mid[0] + tip[0]) / 2., (mid[1] + tip[1]) / 2. + 4.], 2., light);
            }
        }
        Heart | Flower | Croton => {
            let count: usize = if kind == Croton { 64 } else { 46 };
            for i in 0..count {
                // 뒤와 위의 잎부터 그려 앞의 잎이 덮는다.
                let t = i as f64 / count as f64;
                let high = any(0.52, 0.76) * (1. - 0.78 * t);
                let k = any(-1., 1.) * (0.72 + 0.28 * t);
                let at = [root[0] + k * CELL * 0.32, root[1] - high * CELL];
                stalk(g, root, at, 3.5, "#48702f");
                let turn = k * 1.25 + any(-0.35, 0.35);
                if kind == Croton {
                    let tones = [["#7a2d22", "#c4572c"], ["#a8742a", "#dfb141"], DEEP, ["#53291f", "#97402c"], FRESH];
                    leaf(g, at, turn, any(0.16, 0.22), 0.085, false, tones[i % 5]);
                } else {
                    leaf(g, at, turn, any(0.12, 0.18), 0.115, true, GREENS[(i * 2 + i / 4) % 3]);
                }
            }
            if kind == Flower {
                for i in 0..5 {
                    let k = (i as f64 - 2.) / 2.3 + any(-0.08, 0.08);
                    let at = [root[0] + k * CELL * 0.36, root[1] - any(0.6, 0.78) * CELL];
                    stalk(g, root, at, 4., "#5d8438");
                    leaf(g, at, k * 0.9 + 0.3, 0.12, 0.11, true, ["#b3151f", "#e2403f"]);
                    stalk(g, at, [at[0] + 6., at[1] - 32.], 7., "#e8cf7a");
                }
            }
        }
        Low => {
            for i in 0..95 {
                let t = i as f64 / 95.;
                let k = any(-1., 1.);
                let at = [root[0] + k * CELL * 0.4, root[1] - any(0.3, 0.8) * (1. - 0.85 * t) * (1. - 0.3 * k * k) * CELL];
                if i % 3 == 0 {
                    stalk(g, root, at, 2.5, "#3c5c29");
                }
                leaf(g, at, k + any(-0.9, 0.9), any(0.08, 0.13), 0.062, false, GREENS[i % 3]);
            }
        }
    }
}
fn leaves(b: &Batch) -> Mat {
    let key = mat(PLANTS);
    if !b.kit.has(key) {
        let map = canvas_map(CELL * 4., CELL * 2., |g, _, _| sheet(g));
        b.kit.set(PLANTS, Material { map: Some(Arc::new(map)), vertex_colors: true, alpha_test: 0.4, roughness: 0.85, ..Material::standard() });
    }
    key
}
fn sheet(g: &Pen) {
    for (i, kind) in [Palm, Tree, Norfolk, Strap, Heart, Flower, Croton, Low].into_iter().enumerate() {
        let [col, row] = kind.cell();
        g.save();
        g.translate(col * CELL, row * CELL);
        g.begin_path();
        // 밉맵에서 이웃 칸의 잎이 번지지 않게 가장자리를 비운다.
        g.rect(5., 5., CELL - 10., CELL - 10.);
        g.clip();
        draw(kind, g, &random(2203. + 71. * i as f64));
        g.restore();
    }
}

/// 휘어진 잎판 하나. `turn`은 뻗는 쪽, `lift`는 밑동에서 위로 선 각, `droop`은 끝까지 숙는 각이다.
struct Card {
    kind: Kind,
    at: [f64; 3],
    turn: f64,
    lift: f64,
    droop: f64,
    long: f64,
    wide: f64,
    light: f64,
}
fn grey(v: f64) -> u32 {
    let k = js::max(0., js::min(255., v * 255.)) as u32;
    k << 16 | k << 8 | k
}
impl Card {
    fn draw(&self, b: &Batch, key: Mat) {
        const PARTS: usize = 3;
        let (c, s) = (js::cos(self.turn), js::sin(self.turn));
        let [col, row] = self.kind.cell();
        let ([mut d, mut x, mut y], step) = (self.at, self.long / PARTS as f64);
        let edge = |d: f64, x: f64, y: f64, v: f64| {
            [-0.5, 0.5].map(|o| {
                let p = b.coord(d - s * o * self.wide, x + c * o * self.wide, y);
                (p, [(col + 0.5 + o) / 4., 1. - (row + 1. - v) / 2.])
            })
        };
        let mut from = edge(d, x, y, 0.);
        for i in 0..PARTS {
            let e = self.lift - self.droop * (i as f64 + 0.5) / PARTS as f64;
            d += c * js::cos(e) * step;
            x += s * js::cos(e) * step;
            y += js::sin(e) * step;
            let to = edge(d, x, y, (i + 1) as f64 / PARTS as f64);
            b.quad_uv(key, [from[0], from[1], to[1], to[0]], grey(self.light * (0.86 + 0.07 * i as f64)));
            from = to;
        }
    }
}

/// 식물 한 포기. `y`는 흙의 높이, `h`는 키다.
pub fn plant(b: &Batch, kind: Kind, [d, x]: [f64; 2], y: f64, h: f64, seed: usize) {
    let rng = random(911. + 37. * seed as f64);
    let key = leaves(b);
    let any = |low: f64, high: f64| low + (high - low) * rng.next();
    let start = any(0., 2. * PI);
    let turn = |i: usize| start + i as f64 * 2.39996;
    match kind {
        Palm => {
            for s in 0..6 {
                let (t, reach) = (turn(s), 0.05 + 0.045 * s as f64);
                let (u, v) = (d + js::cos(t) * reach, x + js::sin(t) * reach);
                let high = h * [0.8, 0.62, 0.72, 0.45, 0.55, 0.34][s];
                b.rod(Mat::BASE, b.coord(u, v, y), b.coord(u + js::cos(t) * 0.05, v + js::sin(t) * 0.05, y + high), 0.012, 0x4f5a33, 0.);
                for i in 0..7 {
                    let k = i as f64 / 6.;
                    let at = [u + js::cos(t) * 0.05, v + js::sin(t) * 0.05, y + high * (0.72 + 0.28 * k)];
                    let long = (0.38 + 0.13 * h) * any(0.85, 1.1);
                    let light = 0.62 + 0.3 * k + any(-0.06, 0.06);
                    Card { kind, at, turn: turn(i * 3 + s), lift: 0.1 + 1.0 * k, droop: 0.75, long, wide: long * 0.95, light }.draw(b, key);
                }
            }
        }
        Tree => {
            let trunks = 1 + seed % 3;
            for s in 0..trunks {
                let (t, r) = (turn(s), if trunks == 1 { 0. } else { 0.09 });
                let (u, v) = (d + js::cos(t) * r, x + js::sin(t) * r);
                let high = h * (0.78 - 0.13 * s as f64);
                let (p, q) = (u + js::cos(t) * 0.07, v + js::sin(t) * 0.07);
                b.rod(Mat::BASE, b.coord(u, v, y), b.coord(p, q, y + high), 0.014 + 0.006 * h, 0x5e5242, 0.);
                let count = 30 / trunks + 4;
                for i in 0..count {
                    let k = (i as f64 + 0.5) / count as f64;
                    let at = [u + (p - u) * k, v + (q - v) * k, y + high * (0.25 + 0.75 * k)];
                    // 수관은 가운데가 가장 넓다.
                    let long = h * 0.36 * js::sin(PI * (0.2 + 0.62 * k)) * any(0.8, 1.2);
                    let light = 0.55 + 0.38 * k + any(-0.08, 0.08);
                    Card { kind, at, turn: turn(i + s), lift: 0.35 + 0.95 * k + any(-0.2, 0.2), droop: 0.5, long, wide: long * 0.8, light }.draw(b, key);
                }
            }
        }
        Norfolk => {
            b.rod(Mat::BASE, b.coord(d, x, y), b.coord(d, x, y + h * 0.95), 0.016, 0x55503a, 0.);
            let tiers = js::round(h / 0.17) as usize;
            for i in 0..tiers {
                let k = i as f64 / tiers as f64;
                for j in 0..6 {
                    let long = h * (0.36 - 0.27 * k) * any(0.9, 1.1);
                    let at = [d, x, y + h * (0.14 + 0.82 * k)];
                    let t = start + (j as f64 + 0.5 * (i % 2) as f64) * PI / 3.;
                    let light = 0.62 + 0.3 * k + any(-0.06, 0.06);
                    Card { kind, at, turn: t, lift: 0.35 + 0.3 * k, droop: 0.7, long, wide: long * 0.72, light }.draw(b, key);
                }
            }
        }
        _ => {
            // 밑동에서 벌어지는 판 다섯 장과, 위에서 볼 때 속이 비지 않게 눕힌 두 장.
            for i in 0..7 {
                let flat = i > 4;
                let r = h * if flat { 0.05 } else { 0.1 };
                let t = turn(i);
                let at = [d + js::cos(t) * r, x + js::sin(t) * r, y + if flat { h * 0.42 } else { 0. }];
                let long = h * if flat { 0.6 } else { any(0.95, 1.15) };
                let (lift, droop) = if flat { (0.45, 0.6) } else { (1.32, if kind == Strap { 0.75 } else { 0.45 }) };
                Card { kind, at, turn: t, lift, droop, long, wide: long * 1.05, light: any(0.72, 1.) }.draw(b, key);
            }
        }
    }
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

/// 화단의 식물을 심는다. 키가 1 m를 넘는 자리에는 `mix`의 나무, 낮은 자리에는 나머지가 온다.
pub fn planted(b: &Batch, line: &[[f64; 2]], y: f64, spots: &[[f64; 3]], mix: &[Kind]) {
    let (tall, low): (Vec<Kind>, Vec<Kind>) = mix.iter().partition(|k| k.tall());
    for (i, &[d, x, h]) in spots.iter().enumerate() {
        let from = if h > 1. && !tall.is_empty() || low.is_empty() { &tall } else { &low };
        if let Some(&kind) = from.get(i % from.len().max(1)) {
            plant(b, kind, [d, x], y, h, i);
        }
    }
    for (i, p) in cover(line, 0.34).into_iter().enumerate() {
        let kind = if i % 4 == 3 && !low.is_empty() { low[i / 4 % low.len()] } else { Low };
        plant(b, kind, p, y, if kind == Low { 0.2 } else { 0.38 } + 0.02 * (i % 4) as f64, i + 40);
    }
}

/// 대합실 끝 벽을 덮어 흘러내리는 덩굴. `x`는 왼쪽과 오른쪽, `high`는 아래와 위다.
pub fn creeper(b: &Batch, d: f64, x: [f64; 2], high: [f64; 2]) {
    let key = leaves(b);
    let rng = random(39126.);
    let count = js::floor((x[1] - x[0]) * (high[1] - high[0]) * 34.) as usize;
    for i in 0..count {
        let k = i as f64;
        let at = [d - 0.03 - 0.12 * rng.next(), x[0] + (k * 0.61803 % 1.) * (x[1] - x[0]), high[0] + (k * 0.75488 % 1.) * (high[1] - high[0])];
        let long = 0.34 + 0.24 * rng.next();
        let kind = [Tree, Heart, Low, Heart, Tree, Croton, Low][i % 7];
        let turn = PI + (rng.next() - 0.5) * 1.6;
        // 넷 가운데 셋은 벽을 따라 늘어져 잎의 앞면이 보이고, 하나는 솟았다가 숙는다.
        let (lift, droop) = if i % 4 == 0 { (0.8, 1.9) } else { (-0.35 - 0.7 * rng.next(), 0.4) };
        Card { kind, at, turn, lift, droop, long, wide: long, light: 0.72 + 0.28 * rng.next() }.draw(b, key);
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
    }

    #[test]
    fn every_kind_has_its_own_cell() {
        let cells = [Palm, Tree, Norfolk, Strap, Heart, Flower, Croton, Low].map(Kind::cell);
        for (i, c) in cells.iter().enumerate() {
            assert!(c[0] < 4. && c[1] < 2. && !cells[..i].contains(c));
        }
    }
}
