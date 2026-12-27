//! 거리의 나무. telperion이 기른 뼈대에서 굵은 가지만 관으로 남기고, 가는 가지가 있던 자리에
//! 잎가지 그림(`twigs.rs`)을 단다. 거리별 단계 셋을 만들고, 모형은 높이와 수관의 너비가 1이 되게 맞춘다.
use crate::grow::{Limb, Species, Tree};
use crate::paint::Dice;
use crate::raster::*;
use crate::twigs::{Sort, uv};
use std::collections::{BTreeMap, HashMap};
use std::f32::consts::TAU;

/// 단계마다 잎가지의 수와 목질부로 남길 가지의 가장 가는 밑동 굵기(m), 관을 이루는 면의 수.
pub const LEVELS: [(usize, f32, usize); 3] = [(2400, 0.013, 8), (760, 0.030, 5), (240, 0.060, 4)];

pub struct Level {
    pub wood: Mesh,
    pub leaves: Mesh,
    pub twigs: Mesh,
}
pub struct Grown {
    pub levels: Vec<Level>,
    /// 맞추기 전의 높이와 수관의 너비(m).
    pub size: [f32; 2],
}
/// 잔가지 하나가 난 자리와 뻗는 쪽.
#[derive(Clone, Copy)]
struct Tip {
    at: V3,
    ahead: V3,
}

/// 아래 가지를 치고 수관을 다듬는다. `clear`는 가지가 없는 줄기의 높이, `reach`는 수관의 반지름이다.
fn pruned(tree: &Tree, s: &Species) -> Vec<Limb> {
    let h = tree.height;
    let clear = s.number("clear", 0.25) as f32 * h;
    let reach = s.number("reach", 9.) as f32;
    // 높이마다 허락하는 반지름의 몫. 양버즘나무의 전정은 위까지 굵은 원기둥에 가깝다.
    let round = s.number("round", 0.) as f32;
    let hold = |p: V3| {
        let t = ((p[1] - clear) / (h - clear)).clamp(0., 1.);
        let dome = if round > 0. { (1. - (t * 2. - 0.75).abs().min(1.25).powf(2.) / 1.5625).max(0.05).sqrt().powf(round) } else { 1. };
        p[0].hypot(p[2]) <= reach * dome
    };
    let mut kept: HashMap<usize, usize> = HashMap::new();
    let mut out: Vec<Limb> = vec![];
    for (i, limb) in tree.limbs.iter().enumerate() {
        if limb.root || limb.points.len() < 2 {
            continue;
        }
        let parent = match limb.parent {
            Some(p) => match kept.get(&p) {
                Some(p) => Some(*p),
                None => continue,
            },
            None => None,
        };
        let first = limb.points[0].0;
        let mut points = limb.points.clone();
        if let Some(p) = parent {
            let top = limb.points.iter().map(|q| q.0[1]).fold(f32::MIN, f32::max);
            // 줄기에서 낮게 난 가지와, 잘려 나간 자리에서 난 가지는 없앤다.
            let end = out[p].points.last().unwrap().0;
            if first[1] < clear && top < clear + 0.4 * (h - clear) || first[1] < clear * 0.8 || !hold(first) && len(sub(first, end)) > 0.5 {
                continue;
            }
            if let Some(cut) = points.iter().position(|p| !hold(p.0)) {
                points.truncate(cut.max(2));
            }
        }
        kept.insert(i, out.len());
        out.push(Limb { points, along: limb.along, parent, root: false });
    }
    out
}

/// 가지를 관으로 만든다. 곧은 토막은 줄인다.
fn tube(mesh: &mut Mesh, points: &[(V3, f32)], sides: usize, fine: f32, tone: impl Fn(V3) -> V3) {
    let mut line = vec![points[0]];
    for (i, p) in points.iter().enumerate().skip(1) {
        let last = *line.last().unwrap();
        let end = i + 1 == points.len();
        let next = points[(i + 1).min(points.len() - 1)].0;
        let turn = dot(unit(sub(p.0, last.0)), unit(sub(next, p.0)));
        if end || len(sub(p.0, last.0)) > fine * 6. || turn < 0.985 && len(sub(p.0, last.0)) > fine {
            line.push(*p);
        }
    }
    let start = mesh.corners.len() as u32;
    let mut u = unit(cross(unit(sub(line[1].0, line[0].0)), [0.31, 0.2, 0.93]));
    for (i, (p, r)) in line.iter().enumerate() {
        let along = unit(sub(line[(i + 1).min(line.len() - 1)].0, line[i.saturating_sub(1)].0));
        u = unit(sub(u, mul(along, dot(u, along))));
        let v = cross(along, u);
        for k in 0..sides {
            let (s, c) = (k as f32 / sides as f32 * TAU).sin_cos();
            let n = add(mul(u, c), mul(v, s));
            mesh.corners.push(Corner { at: add(*p, mul(n, *r)), normal: n, uv: [0.; 2], tone: tone(*p) });
        }
    }
    let n = sides as u32;
    for i in 0..line.len() as u32 - 1 {
        for k in 0..n {
            let (a, b) = (start + i * n + k, start + i * n + (k + 1) % n);
            mesh.faces.extend([[a, b, b + n], [a, b + n, a + n]]);
        }
    }
}

/// 가는 가지를 따라 잎가지가 날 자리를 모은다.
fn tips(limbs: &[Limb]) -> Vec<Tip> {
    let mut out = vec![];
    for limb in limbs {
        let mut since = 0.;
        let n = limb.points.len();
        for i in 1..n {
            let ((a, _), (b, r)) = (limb.points[i - 1], limb.points[i]);
            since += len(sub(b, a));
            if r < 0.016 && (since > 0.16 || i + 1 == n) {
                out.push(Tip { at: a, ahead: unit(sub(b, a)) });
                since = 0.;
            }
        }
    }
    out
}
/// `count`를 넘지 않도록 이웃한 자리를 하나로 묶는다. 묶은 칸의 한 변도 낸다.
fn thinned(tips: &[Tip], count: usize) -> (Vec<Tip>, f32) {
    let cells = |side: f32| {
        let mut held: BTreeMap<[i32; 3], (V3, V3, usize)> = BTreeMap::new();
        for t in tips {
            let e = held.entry(t.at.map(|v| (v / side).floor() as i32)).or_insert(([0.; 3], [0.; 3], 0));
            *e = (add(e.0, t.at), add(e.1, t.ahead), e.2 + 1);
        }
        held
    };
    let (mut low, mut high) = (0.02, 3.);
    for _ in 0..18 {
        let mid = (low + high) / 2.;
        if cells(mid).len() > count { low = mid } else { high = mid }
    }
    (cells(high).into_values().map(|(p, d, n)| Tip { at: mul(p, 1. / n as f32), ahead: unit(add(d, [0., 0.001, 0.])) }).collect(), high)
}

pub fn build(tree: &Tree, s: &Species, seed: u64) -> Grown {
    let sort = Sort::named(s.text("leaf").expect("leaf = 잎의 종류"));
    let green = hex(u32::from_str_radix(s.text("green").unwrap_or("5c783b"), 16).unwrap());
    let bark = hex(u32::from_str_radix(s.text("bark").unwrap_or("6a5f52"), 16).unwrap());
    // 잎가지의 크기, 가지에서 벌어지는 정도, 위(+)나 아래(-)로 쏠리는 몫.
    let (twig, loose, lift) = (s.number("twig", 0.8) as f32, s.number("loose", 0.7) as f32, s.number("lift", 0.3) as f32);
    let limbs = pruned(tree, s);
    let mut all = tips(&limbs);
    let tall = all.iter().map(|t| t.at[1]).fold(0., f32::max) + 0.35 * twig;
    // 보도 위로 늘어진 가지는 친다. `foot`은 가장 낮은 잎의 높이를 나무의 높이로 나눈 값이다.
    let foot = s.number("foot", 0.) as f32 * tall;
    all.retain(|t| t.at[1] >= foot);
    let mut dice = Dice::new(9000 + seed);
    let h = all.iter().map(|t| t.at[1]).fold(0., f32::max) + 0.35 * twig;
    let low = all.iter().map(|t| t.at[1]).fold(f32::MAX, f32::min);
    let middle = mul(all.iter().fold([0.; 3], |s, t| add(s, t.at)), 1. / all.len() as f32);
    let mut far: Vec<f32> = all.iter().map(|t| t.at[0].hypot(t.at[2])).collect();
    far.sort_by(f32::total_cmp);
    let half = far[far.len() * 95 / 100] + 0.3 * twig;
    // 빛이 드는 정도: 위와 바깥에 가지가 얼마나 겹쳤는지를 성긴 칸으로 센다.
    let grid = h / 12.;
    let mut dense: HashMap<[i32; 3], f32> = HashMap::new();
    for t in &all {
        *dense.entry(t.at.map(|v| (v / grid).floor() as i32)).or_default() += 1.;
    }
    let most = dense.values().copied().fold(1., f32::max);
    let open = |p: V3| {
        let out = unit(add(unit(sub(p, middle)), [0., 1.1, 0.]));
        let hidden: f32 = (1..5).map(|i| dense.get(&add(p, mul(out, grid * i as f32 * 0.9)).map(|v| (v / grid).floor() as i32)).copied().unwrap_or(0.)).sum();
        (-1.1 * hidden / most).exp()
    };
    let fit = |p: V3| [p[0] / (2. * half), p[1] / h, p[2] / (2. * half)];
    let turn = |n: V3| unit([n[0] * 2. * half, n[1] * h, n[2] * 2. * half]);
    let levels = LEVELS.iter().enumerate().map(|(i, &(count, thick, sides))| {
        let mut wood = Mesh::default();
        let mut leaves = Mesh { picture: Some(0), thin: 0.55, ..Mesh::default() };
        let mut twigs = Mesh { picture: Some(0), thin: 0., ..Mesh::default() };
        // 가지가 많은 나무는 남길 굵기를 올려 삼각형 수를 지킨다.
        let most = [1600, 1500, 260][i];
        let mut thick = thick;
        while 2 * sides.min(4) * limbs.iter().filter(|l| l.points[0].1 >= thick).map(|l| l.points.len().min(8)).sum::<usize>() > most * 2 {
            thick *= 1.12;
        }
        for limb in &limbs {
            let r = limb.points[0].1;
            // 잎을 친 높이로 늘어진 가지도 함께 친다. 줄기는 땅에서 시작한다.
            let hangs = limb.parent.is_some() && limb.points.last().unwrap().0[1] < foot;
            if r < thick || hangs {
                continue;
            }
            let sides = if r > 0.09 { sides } else if r > 0.03 { sides.min(5) } else { 3 };
            // 끝까지 다 그리면 가지 하나에 관이 너무 길다. 가늘어진 끝은 잎가지가 대신한다.
            let end = limb.points.iter().position(|p| p.1 < thick * 0.45).unwrap_or(limb.points.len()).max(2);
            let fine = [0.10, 0.35, 0.8][i];
            let tone = |p: V3| mul(bark, 0.62 + 0.38 * open(p));
            tube(&mut wood, &limb.points[..end], sides, fine, tone);
        }
        let (spots, side) = thinned(&all, count);
        // 묶은 만큼 판을 키워 수관이 성기지 않게 한다.
        let size = (twig * [0.8, 1., 1.][i]).max(side * [if matches!(sort, Sort::Fringe | Sort::Cherry | Sort::Zelkova) { 1.35 } else { 1.5 }, 1.75, 1.7][i]);
        for (n, t) in spots.iter().enumerate() {
            let round = unit([t.at[0] - middle[0], (t.at[1] - middle[1]) * 0.8 + 0.25 * h * 0.3, t.at[2] - middle[2]]);
            let any = [dice.any(-1., 1.), dice.any(-1., 1.), dice.any(-1., 1.)];
            let ahead = unit(add(add(t.ahead, mul(any, loose)), add(mul(round, 0.35), [0., lift, 0.])));
            // 맨 아래의 잎가지는 처지지 않고 옆으로 뻗는다.
            let ahead = if t.at[1] < foot + size && ahead[1] < 0.1 { unit([ahead[0], 0.1, ahead[2]]) } else { ahead };
            let across = unit(cross(ahead, if ahead[1].abs() < 0.9 { [0., 1., 0.] } else { [1., 0., 0.] }));
            let other = cross(ahead, across);
            // 위에서 본 잎가지는 넓은 쪽을 하늘로 둔다. 조금씩만 돌린다.
            let (sin, cos) = (dice.any(-1.15, 1.15) * if dice.next() < 0.25 { 1.4 } else { 1. }).sin_cos();
            let wide = add(mul(across, cos), mul(other, sin));
            let size = size * dice.any(0.78, 1.2);
            let normal = turn(unit(add(mul(round, 0.9), mul(any, 0.25))));
            let light = open(t.at);
            let high = ((t.at[1] - low) / (h - low)).clamp(0., 1.);
            let shade = (0.60 + 0.38 * light + 0.16 * high) * dice.any(0.84, 1.16);
            let flip = dice.next() < 0.5;
            let fold = dice.any(0.07, 0.15) * if dice.next() < 0.5 { 1. } else { -1. };
            let put = |mesh: &mut Mesh, cell: usize, tone: V3, folded: bool| {
                let start = mesh.corners.len() as u32;
                // 그림의 양옆은 비어 있어 판에 넣지 않는다.
                const TRIM: f32 = 0.13;
                // 가까운 판은 가운데 가지를 따라 접고 끝을 숙여 옆에서도 납작하지 않게 한다.
                let face = cross(wide, ahead);
                let rows = if folded {
                    vec![(TRIM, 0.), (0.5, 0.), (1. - TRIM, 0.), (TRIM, 1.), (0.5, 1.), (1. - TRIM, 1.)]
                } else {
                    vec![(TRIM, 0.), (1. - TRIM, 0.), (1. - TRIM, 1.), (TRIM, 1.)]
                };
                for (u, v) in rows {
                    let bend = if folded { add(mul(face, if u == 0.5 { fold } else { -fold } * size), [0., -0.10 * v * size, 0.]) } else { [0.; 3] };
                    let mut at = add(add(t.at, bend), add(mul(wide, (u - 0.5) * size), mul(ahead, (v - 0.12) * size)));
                    at[1] = at[1].max(foot);
                    mesh.corners.push(Corner { at: fit(at), normal, uv: uv(cell, if flip { 1. - u } else { u }, 1. - v), tone });
                }
                if folded {
                    mesh.faces.extend([[0, 1, 4], [0, 4, 3], [1, 2, 5], [1, 5, 4]].map(|f: [u32; 3]| f.map(|k| k + start)));
                } else {
                    mesh.faces.extend([[start, start + 1, start + 2], [start, start + 2, start + 3]]);
                }
            };
            let vary = [dice.any(0.94, 1.07), 1., 1.];
            put(&mut leaves, sort.leafed()[usize::from(dice.next() < 0.5)], [0, 1, 2].map(|k| green[k] * shade * vary[k]), i == 0);
            // 잎이 지면 겨울의 수관은 여름보다 성기다.
            if n % 5 < 4 {
                put(&mut twigs, sort.bare(), [0.62 + 0.3 * shade; 3], false);
            }
        }
        wood.corners.iter_mut().for_each(|c| (c.at, c.normal) = (fit(c.at), turn(c.normal)));
        Level { wood, leaves, twigs }
    });
    Grown { levels: levels.collect(), size: [h, 2. * half] }
}
/// 다시 실제 크기로 늘린 모습. 미리 볼 때 쓴다.
pub fn scene(g: &Grown, level: usize, leafed: bool, sheet: &Picture) -> Scene {
    let l = &g.levels[level];
    let real = |m: &Mesh, gain: V3| {
        let [h, w] = g.size;
        let mut m = m.clone();
        for c in &mut m.corners {
            c.at = [c.at[0] * w, c.at[1] * h, c.at[2] * w];
            c.normal = unit([c.normal[0] / w, c.normal[1] / h, c.normal[2] / w]);
            c.tone = [0, 1, 2].map(|k| c.tone[k] * gain[k]);
        }
        m
    };
    let crown = if leafed { real(&l.leaves, [1.; 3]) } else { real(&l.twigs, [0.42, 0.37, 0.33]) };
    Scene { meshes: vec![real(&l.wood, [1.; 3]), crown], pictures: vec![sheet.clone()] }
}
