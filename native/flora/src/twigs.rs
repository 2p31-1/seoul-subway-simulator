//! 가로수의 잎가지 그림. 수종마다 잎 한 장을 그리고, 잔가지에 달아 비스듬히 본 모습을 한 칸에 담는다.
//!
//! 그림은 밝기만 담는다. 수종의 색은 모형의 정점에 있고, 앱의 셰이더가 철마다 그 색을 바꾼다.
//! 잎의 크기와 달리는 꼴은 도감에 흔히 적힌 값으로 잡은 어림이다.
use crate::herbs::{Builder, Cell, Strip};
use crate::paint::{Dice, bleed, noise, step};
use crate::raster::*;
use std::f32::consts::PI;

/// 한 칸의 화소, 칸의 열과 줄.
pub const SIZE: usize = 512;
pub const COLUMNS: usize = 8;
pub const ROWS: usize = 3;
/// 그림 한 칸이 담는 가지의 길이(m).
pub const REACH: f32 = 0.8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sort {
    Ginkgo,
    Plane,
    Cherry,
    Zelkova,
    Fringe,
    Maple,
    Willow,
    Redwood,
    Pine,
    /// 회양목, 사철, 쥐똥나무처럼 잔잎이 빽빽한 떨기.
    Box,
}
use Sort::*;
impl Sort {
    pub const ALL: [Self; 10] = [Ginkgo, Plane, Cherry, Zelkova, Fringe, Maple, Willow, Redwood, Pine, Box];
    pub fn named(name: &str) -> Self {
        Self::ALL.into_iter().find(|s| format!("{s:?}").eq_ignore_ascii_case(name)).unwrap_or_else(|| panic!("모르는 잎 {name}"))
    }
    /// 잎이 달린 그림의 칸 둘. 0..20번을 쓴다.
    pub fn leafed(self) -> [usize; 2] {
        [self as usize * 2, self as usize * 2 + 1]
    }
    /// 잎이 진 잔가지의 칸. 20번부터 넷이다.
    pub fn bare(self) -> usize {
        20 + match self {
            Ginkgo | Plane => 0,
            Willow => 2,
            Redwood | Pine => 3,
            _ => 1,
        }
    }
}
/// 칸의 (0..1, 0..1)을 그림 전체의 좌표로. v는 위가 0이다.
pub fn uv(cell: usize, u: f32, v: f32) -> [f32; 2] {
    [((cell % COLUMNS) as f32 + u) / COLUMNS as f32, ((cell / COLUMNS) as f32 + v) / ROWS as f32]
}

fn inside(line: &[[f32; 2]], x: f32, y: f32) -> bool {
    let mut held = false;
    for (i, a) in line.iter().enumerate() {
        let b = line[(i + 1) % line.len()];
        if (a[1] > y) != (b[1] > y) && x < a[0] + (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]) {
            held = !held;
        }
    }
    held
}
/// 손바닥꼴 잎. 가운데 `hub`에서 갈래마다 (각, 길이, 너비)로 뻗는다. 갈래에 톱니가 있다.
fn palm(hub: f32, lobes: &[[f32; 3]], valley: f32, teeth: usize) -> Vec<[f32; 2]> {
    let mut half = vec![[0., hub - 0.02]];
    let mut last: Option<[f32; 3]> = None;
    let put = |out: &mut Vec<[f32; 2]>, a: f32, r: f32| out.push([a.sin() * r, hub + a.cos() * r]);
    for &[a, long, wide] in lobes.iter().rev() {
        if let Some(l) = last {
            put(&mut half, (l[0] + a) / 2., valley * long.min(l[1]));
        }
        let point = |t: f32, side: f32| {
            // 갈래는 밑에서 좁고 가운데가 넓으며 끝이 뾰족하다.
            let w = wide * (PI * (0.2 + 0.8 * t)).sin() * side;
            [a.sin() * long * t + a.cos() * w, hub + a.cos() * long * t - a.sin() * w]
        };
        for side in [1., -1.] {
            for k in 0..=teeth {
                let k = if side > 0. { k } else { teeth - k };
                let t = 0.42 + 0.58 * k as f32 / teeth as f32;
                half.push(point(t, side));
                if k < teeth && side > 0. {
                    half.push(point(t + 0.5 * 0.58 / teeth as f32, side * 1.28));
                } else if k > 0 && side < 0. {
                    half.push(point(t - 0.5 * 0.58 / teeth as f32, side * 1.28));
                }
            }
        }
        last = Some([a, long, wide]);
    }
    half
}
/// 잎 한 장. 밝기만 있다. 밑동은 아래 가운데다.
fn blade(sort: Sort) -> Picture {
    const N: usize = 256;
    const FINE: usize = 3;
    let n = N * FINE;
    let line = match sort {
        Plane => palm(0.30, &[[0., 0.68, 0.17], [0.95, 0.60, 0.15], [1.95, 0.40, 0.11]], 0.55, 3),
        Maple => palm(0.30, &[[0., 0.68, 0.085], [0.62, 0.64, 0.08], [1.25, 0.52, 0.07], [1.95, 0.32, 0.05]], 0.34, 4),
        _ => vec![],
    };
    let (widest, wide, tip) = match sort {
        Cherry => (0.52, 0.30, 0.75),
        Zelkova => (0.40, 0.24, 1.0),
        Fringe => (0.48, 0.32, 0.85),
        Willow => (0.35, 0.075, 1.0),
        Box => (0.52, 0.29, 0.6),
        _ => (0.4, 0.04, 0.8),
    };
    let mut out = Picture::new(n, n);
    for row in 0..n {
        for col in 0..n {
            let (x, y) = ((col as f32 + 0.5) / n as f32 - 0.5, (1. - (row as f32 + 0.5) / n as f32 - 0.02) / 0.96);
            let (mut hit, mut vein) = (false, 0f32);
            let stalk = |to: f32, wide: f32| (0. ..to).contains(&y) && x.abs() < wide;
            match sort {
                Ginkgo => {
                    let (r, a) = (x.hypot(y - 0.32), x.atan2(y - 0.32));
                    let rim = 0.62 + 0.03 * (a * 9.).sin() + 0.02 * (a * 23.).sin() - 0.34 * (1. - a.abs() / 0.07).max(0.);
                    hit = stalk(0.36, 0.014) || a.abs() < 1.12 && r < rim * (1. - 0.12 * a * a);
                    vein = 0.35 * (0.5 + 0.5 * (a * 46.).cos()) * step(0.1, 0.3, r);
                }
                Plane | Maple => {
                    hit = stalk(0.33, 0.012) || inside(&line, x.abs(), y);
                    let (a, r) = (x.abs().atan2(y - 0.30), x.hypot(y - 0.30));
                    for main in if sort == Plane { [0., 0.95, 1.95, 9.] } else { [0., 0.62, 1.25, 1.95] } {
                        vein = vein.max(1. - step(0.004, 0.014, ((a - main) * r).abs()));
                    }
                }
                _ => {
                    let t = y;
                    let k = if t < widest { t / widest } else { 1. - (t - widest) / (1. - widest) };
                    let mut half = wide * (k.max(0.) * PI / 2.).sin().powf(if t < widest { 0.8 } else { tip });
                    if matches!(sort, Cherry | Zelkova) {
                        half *= 0.94 + 0.10 * (t * if sort == Cherry { 26. } else { 13. }).fract();
                    }
                    hit |= (0. ..1.).contains(&t) && x.abs() < half;
                    let count = if sort == Zelkova { 10. } else { 7. };
                    let phase = t * count - x.abs() / wide * 1.4;
                    vein = (0.7 * (1. - step(0.02, 0.09, (phase - phase.round()).abs()))).max(1. - step(0.004, 0.014, x.abs()));
                }
            }
            let tone = 0.78 + 0.16 * vein + 0.10 * (noise(x * 14. + 3., y * 14., 5) - 0.5) - if x > 0. { 0.05 } else { 0. };
            out.texels[row * n + col] = [tone, tone, tone * 0.97, if hit { 1. } else { 0. }];
        }
    }
    // 배수가 셋이므로 직접 줄인다.
    let mut small = Picture::new(N, N);
    for row in 0..N {
        for col in 0..N {
            let mut s = [0.; 4];
            for k in 0..FINE * FINE {
                let t = out.texels[(row * FINE + k / FINE) * n + col * FINE + k % FINE];
                (0..3).for_each(|c| s[c] += t[c] / 9.);
                s[3] += t[3] / 9.;
            }
            small.texels[row * N + col] = s;
        }
    }
    small
}
const WHOLE: Cell = Cell([0, 0, 1, 1]);

struct Habit {
    /// 곁가지의 수, 벌어지는 각, 원줄기에 대한 길이.
    laterals: usize,
    spread: f32,
    reach: f32,
    /// 잎의 길이, 잎 사이의 간격, 가지에서 벌어지는 각, 아래로 처지는 몫.
    leaf: f32,
    gap: f32,
    open: f32,
    hang: f32,
    /// 한 자리에 나는 잎의 수.
    tuft: usize,
}
fn habit(sort: Sort) -> Habit {
    let h = |laterals, spread, reach, leaf, gap, open, hang, tuft| Habit { laterals, spread, reach, leaf, gap, open, hang, tuft };
    match sort {
        Ginkgo => h(5, 0.75, 0.42, 0.085, 0.032, 1.0, 0.25, 4),
        Plane => h(5, 0.85, 0.45, 0.165, 0.058, 1.0, 0.45, 1),
        Cherry => h(6, 0.8, 0.46, 0.088, 0.036, 0.95, 0.5, 1),
        Zelkova => h(9, 0.85, 0.42, 0.050, 0.021, 1.05, 0.12, 1),
        Fringe => h(6, 0.8, 0.46, 0.066, 0.042, 0.9, 0.2, 2),
        Maple => h(10, 0.85, 0.42, 0.082, 0.040, 1.0, 0.45, 2),
        Willow => h(7, 0.32, 0.72, 0.105, 0.017, 0.55, 0.1, 1),
        Redwood => h(17, 1.05, 0.34, 0.021, 0.0030, 1.15, 0., 1),
        Pine => h(9, 0.75, 0.38, 0.095, 0.0030, 0.5, 0., 1),
        Box => h(16, 0.6, 0.50, 0.038, 0.011, 0.85, 0., 2),
    }
}

/// 가지 하나. 밑동은 (0, 0, 0)이고 위(+y)로 뻗는다. 보는 쪽은 +z다.
fn shoot(sort: Sort, seed: u64, leafed: bool) -> Builder {
    let h = habit(sort);
    let mut b = Builder::default();
    let mut dice = Dice::new(3000 + seed + 17 * sort as u64);
    let long = 0.64;
    let bend = dice.any(-0.05, 0.05);
    let main = |t: f32| [bend * (t * PI).sin(), long * t + 0.004, 0.];
    let bark = [0.62; 3];
    let thick = if sort == Plane || sort == Ginkgo { 0.0052 } else { 0.0042 };
    // 잎 없는 가지는 멀리서 점선으로 끊기지 않게 굵게 그린다.
    let thick = if leafed { thick } else { thick * 1.7 };
    let mut runs: Vec<(Vec<V3>, f32, usize)> = vec![((0..9).map(|i| main(i as f32 / 8.)).collect(), thick, 0)];
    for i in 0..h.laterals {
        let t = 0.10 + 0.82 * (i as f32 + dice.any(0.2, 0.8)) / h.laterals as f32;
        let side = if i % 2 == 0 { 1. } else { -1. };
        let mut a = side * h.spread * dice.any(0.75, 1.2);
        let reach = long * h.reach * if sort == Redwood { (PI * (0.2 + 0.7 * t)).sin() * 1.15 } else { 1.12 - 0.62 * t } * dice.any(0.75, 1.15);
        let deep = dice.any(-0.4, 0.4);
        let (mut at, mut line) = (main(t), vec![main(t)]);
        for _ in 0..5 {
            at = add(at, mul([a.sin(), a.cos(), deep], reach / 5.));
            a *= 0.93;
            line.push(at);
        }
        // 곁가지에서 한 번 더 갈라진다.
        if !matches!(sort, Redwood | Willow) {
            for (k, s) in [(2, 1.), (3, -1.)] {
                let b = a + s * dice.any(0.5, 0.9);
                let step = reach * dice.any(0.28, 0.48) / 3.;
                let line: Vec<V3> = (0..4).map(|j| add(line[k], mul([b.sin(), b.cos(), -deep], step * j as f32))).collect();
                runs.push((line, thick * 0.32, 2));
            }
        }
        runs.push((line, thick * 0.5, 1));
    }
    for (line, r, _) in &runs {
        let n = line.len() as f32 - 1.;
        let points: Vec<_> = line.iter().enumerate().map(|(i, p)| (*p, (r * (1. - 0.75 * i as f32 / n)).max(0.0008))).collect();
        b.stem(&points, 4, if leafed { mul(bark, 0.75) } else { mul(bark, dice.any(0.85, 1.2)) });
    }
    if !leafed {
        return b;
    }
    let count_of = |line: &[V3]| line.windows(2).map(|w| len(sub(w[1], w[0]))).sum::<f32>();
    for (line, _, order) in &runs {
        let whole = count_of(line);
        let count = (whole / h.gap) as usize;
        for i in 0..count {
            let t = (i as f32 + 0.5) / count as f32;
            // 원줄기의 밑동에는 잎이 없다.
            if *order == 0 && t < 0.3 || sort == Pine && t < if *order == 0 { 0.72 } else { 0.45 } {
                continue;
            }
            let f = t * (line.len() - 1) as f32 * 0.9999;
            let (p, q) = (line[f as usize], line[f as usize + 1]);
            let (at, along) = (mix(p, q, f.fract()), unit(sub(q, p)));
            let across = unit(cross(along, [0., 0., 1.]));
            for k in 0..h.tuft {
                let side = if (i + k) % 2 == 0 { 1. } else { -1. };
                let mut out = mul(across, side);
                let round = matches!(sort, Pine | Ginkgo | Box);
                if round {
                    let a = (i * h.tuft + k) as f32 * 2.4 + dice.any(-0.3, 0.3);
                    out = add(mul(across, a.cos()), mul([0., 0., 1.], a.sin()));
                }
                let open = h.open * dice.any(0.75, 1.25);
                let mut ahead = add(mul(along, open.cos()), mul(out, open.sin()));
                ahead = add(ahead, [dice.any(-0.15, 0.15), -h.hang * dice.any(0.4, 1.4), dice.any(0., 0.4)]);
                let size = h.leaf * dice.any(0.72, 1.12) * if sort == Redwood { (PI * (0.12 + 0.80 * t)).sin().max(0.3) } else { 1. };
                // 뒤에 있는 잎은 어둡다.
                let shade = dice.any(0.74, 1.12) * (0.9 + 1.6 * at[2]).clamp(0.62, 1.15);
                if matches!(sort, Pine | Redwood) {
                    let (wide, tone) = (if sort == Pine { 0.0011 } else { 0.0014 }, [0.86 * shade; 3]);
                    let tip = add(at, mul(unit(ahead), size));
                    let w = mul(unit(cross(ahead, [0., 0., 1.])), wide);
                    let start = b.mesh.corners.len() as u32;
                    let mid = mix(at, tip, 0.6);
                    for p in [sub(at, mul(w, 0.6)), add(at, mul(w, 0.6)), add(mid, w), sub(mid, w), tip] {
                        b.mesh.corners.push(Corner { at: p, normal: unit(add(mul(out, 0.5), [0., 0.2, 1.])), uv: [0.; 2], tone });
                    }
                    b.mesh.faces.extend([[start, start + 1, start + 2], [start, start + 2, start + 3], [start + 3, start + 2, start + 4]]);
                    continue;
                }
                let top = unit([dice.any(-0.5, 0.5), 0.35 + dice.any(-0.3, 0.3), 1.]);
                b.strip(&Strip { at, ahead, long: size, wide: size, droop: dice.any(0., 0.7), fold: dice.any(0., 0.14), roll: dice.any(-0.5, 0.5), parts: 3, cell: WHOLE, tone: [shade; 3], foot: 0., lift: 0.6, top });
            }
        }
    }
    b
}

/// 잎이 없는 자리와 가지가 함께 쓰는 그림에서, 잎이면 0..1 좌표를 그대로 쓴다.
fn picture(sort: Sort, seed: u64, leafed: bool) -> Picture {
    let b = shoot(sort, seed, leafed);
    // 가지는 그림 없이, 잎은 그림을 달고 그린다. 띠만 uv를 갖는다.
    let (mut wood, mut leaves) = (Mesh { thin: 0., ..Mesh::default() }, Mesh { picture: Some(0), thin: 0.6, ..Mesh::default() });
    let blank = |c: &Corner| c.uv == crate::herbs::BLANK.uv(0.5, 0.5) || c.uv == [0.; 2] && matches!(sort, Pine | Redwood);
    for f in &b.mesh.faces {
        let into = if f.iter().all(|i| blank(&b.mesh.corners[*i as usize])) { &mut wood } else { &mut leaves };
        let start = into.corners.len() as u32;
        into.corners.extend(f.iter().map(|i| {
            let mut c = b.mesh.corners[*i as usize];
            c.uv = c.uv.map(|v| v * (crate::herbs::SIDE / crate::herbs::UNIT) as f32);
            c
        }));
        into.faces.push([start, start + 1, start + 2]);
    }
    let scene = Scene { meshes: vec![wood, leaves], pictures: vec![blade(sort)] };
    let cam = Camera::flat([0., REACH / 2., 3.], [0., REACH / 2., 0.], REACH / 2.);
    let light = Light { toward: unit([-0.3, 0.7, 0.75]), sun: [0.55; 3], sky: [0.72; 3], ground: [0.42; 3] };
    let mut p = draw(&scene, &cam, SIZE, SIZE, 4, Show::Lit, &light);
    for (i, t) in p.texels.iter_mut().enumerate() {
        let (x, y) = (i % SIZE, i / SIZE);
        if x < 5 || y < 5 || x >= SIZE - 5 || y >= SIZE - 5 {
            t[3] = 0.;
        }
    }
    bleed(&mut p);
    p
}

pub fn atlas() -> Picture {
    let mut out = Picture::new(SIZE * COLUMNS, SIZE * ROWS);
    let mut jobs: Vec<(usize, Sort, u64, bool)> = vec![];
    for sort in Sort::ALL {
        jobs.extend(sort.leafed().into_iter().enumerate().map(|(i, cell)| (cell, sort, i as u64, true)));
    }
    jobs.extend([(20, Plane, 5, false), (21, Zelkova, 6, false), (22, Willow, 7, false), (23, Redwood, 8, false)]);
    for (cell, sort, seed, leafed) in jobs {
        out.paste(&picture(sort, seed, leafed), [cell % COLUMNS * SIZE, cell / COLUMNS * SIZE]);
    }
    out
}
