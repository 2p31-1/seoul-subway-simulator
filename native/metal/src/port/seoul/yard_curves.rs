//! 배경 선로의 꺾인 점을 둥글린다. 지도의 점은 40 m씩 성겨서 갈라지는 자리 하나에서 9°가 한꺼번에 꺾이는데, 실제
//! 분기기는 텅레일에서 접선으로 떨어져 리드 곡선을 지난다. 둥글린 길이와 반지름은 추정이다.
use crate::js;
use crate::scene::land::Yards;
use std::collections::BTreeMap;

/// 둥글리는 구내 [x, z, x, z]. 천안역 서쪽의 장항선과 유치선이다.
const PLACES: [[f64; 4]; 1] = [[14826., 83500., 14893., 84300.]];
/// 이보다 덜 꺾인 점은 그대로 둔다.
const BEND: f64 = 0.03;
/// 가지를 떼어 낸 뒤 줄기에 남은 꺾임은 두 번째에 고른다. 처음에 놓은 곡선의 칸은 이보다 덜 꺾인다.
const AGAIN: f64 = 0.05;
/// 이보다 더 꺾인 점은 한 선로가 이어지는 자리가 아니다.
const SHARP: f64 = 0.4;
/// 꺾인 점의 앞뒤로 둥글리는 길이. 칸이 짧으면 그 칸의 절반을 넘지 않는다.
const REACH: f64 = 9.;
const SHARE: f64 = 0.48;
const PIECES: usize = 5;
/// 지도에 점 둘이 겹치다시피 찍힌 칸. 없애고 두 점을 그 가운데로 모은다.
const SHORT: f64 = 3.;

type P = [f64; 2];
fn mix([x, z]: P, [u, v]: P, t: f64) -> P {
    [x + (u - x) * t, z + (v - z) * t]
}
/// 칸 하나의 두 끝 가운데 하나.
type End = (usize, usize);
struct Rows {
    rows: Vec<[P; 2]>,
}
impl Rows {
    fn length(&self, i: usize) -> f64 {
        let [a, b] = self.rows[i];
        js::hypot(&[b[0] - a[0], b[1] - a[1]])
    }
    /// 그 끝에서 칸을 따라 안으로 가는 방향.
    fn inward(&self, (i, end): End) -> f64 {
        let (a, b) = (self.rows[i][end], self.rows[i][1 - end]);
        js::atan2(b[0] - a[0], b[1] - a[1])
    }
    /// 한 칸으로 들어와 다른 칸으로 나갈 때 꺾이는 각.
    fn bend(&self, a: End, b: End) -> f64 {
        let turn = self.inward(b) - self.inward(a) - std::f64::consts::PI;
        js::abs(js::atan2(js::sin(turn), js::cos(turn)))
    }
    fn reach(&self, a: End, b: End) -> f64 {
        [a, b].iter().map(|e| self.length(e.0) * SHARE).fold(REACH, js::min)
    }
}
pub fn round_bends(mut yards: Yards) -> Yards {
    for ([x0, z0, x1, z1], least) in PLACES.into_iter().flat_map(|p| [(p, BEND), (p, AGAIN)]) {
        let inside = |[x, z]: P| x >= x0 && x <= x1 && z >= z0 && z <= z1;
        let mut cells: Vec<_> = yards.keys().copied().collect();
        cells.retain(|(i, j)| f64::from(*i) * 250. < x1 + 50. && f64::from(*i + 1) * 250. > x0 - 50. && f64::from(*j) * 250. < z1 + 50. && f64::from(*j + 1) * 250. > z0 - 50.);
        cells.sort_unstable();
        let (mut all, mut home) = (Rows { rows: vec![] }, vec![]);
        for cell in &cells {
            for &[x, z, u, v] in &*yards[cell] {
                all.rows.push([[x, z], [u, v]]);
                home.push(*cell);
            }
        }
        while let Some(i) = (0..all.rows.len()).find(|i| least == BEND && all.length(*i) < SHORT && all.rows[*i].iter().all(|p| inside(*p))) {
            let [a, b] = all.rows.remove(i);
            home.remove(i);
            for p in all.rows.iter_mut().flatten().filter(|p| **p == a || **p == b) {
                *p = mix(a, b, 0.5);
            }
        }
        let mut nodes: BTreeMap<[u64; 2], Vec<End>> = BTreeMap::new();
        for (i, row) in all.rows.iter().enumerate() {
            for end in [0, 1] {
                nodes.entry(row[end].map(f64::to_bits)).or_default().push((i, end));
            }
        }
        // 끝마다 잘라 낸 길이, 칸을 나눌 자리, 새로 놓는 곡선.
        let mut trims = vec![[0.; 2]; all.rows.len()];
        let mut splits: Vec<Vec<(f64, P)>> = vec![vec![]; all.rows.len()];
        let mut added = vec![];
        for ends in nodes.values().filter(|ends| inside(all.rows[ends[0].0][ends[0].1])) {
            let curves: Vec<(End, End, bool)> = match ends[..] {
                [a, b] => vec![(a, b, false)],
                [_, _, _, ..] => {
                    // 한쪽에 칸이 하나뿐이면 그것이 줄기이고, 가장 곧게 이어지는 칸 말고는 가지다.
                    let joins = |a: End| ends.iter().copied().filter(|b| *b != a && all.bend(a, *b) < SHARP).collect::<Vec<_>>();
                    let Some(stem) = ends.iter().copied().find(|a| joins(*a).len() == ends.len() - 1) else { continue };
                    let mut roads = joins(stem);
                    roads.sort_by(|a, b| all.bend(stem, *a).total_cmp(&all.bend(stem, *b)));
                    roads[1..].iter().map(|b| (stem, *b, true)).collect()
                }
                _ => continue,
            };
            for (a, b, branch) in curves {
                let bend = all.bend(a, b);
                if !(least..SHARP).contains(&bend) {
                    continue;
                }
                let t = all.reach(a, b);
                let node = all.rows[a.0][a.1];
                let along = |e: End| mix(node, all.rows[e.0][1 - e.1], t / all.length(e.0));
                let (from, to) = (along(a), along(b));
                if branch {
                    let at = if a.1 == 0 { t } else { all.length(a.0) - t };
                    if !splits[a.0].iter().any(|s| js::abs(s.0 - at) < 1e-6) {
                        splits[a.0].push((at, from));
                    }
                } else {
                    trims[a.0][a.1] = t;
                }
                trims[b.0][b.1] = t;
                let point = |k: usize| {
                    let s = k as f64 / PIECES as f64;
                    if k == 0 { from } else if k == PIECES { to } else { mix(mix(from, node, s), mix(node, to, s), s) }
                };
                added.extend((0..PIECES).map(|k| (home[b.0], [point(k), point(k + 1)])));
            }
        }
        let mut out: BTreeMap<_, Vec<[f64; 4]>> = cells.iter().map(|c| (*c, vec![])).collect();
        let mut put = |cell, [[x, z], [u, v]]: [P; 2]| out.get_mut(&cell).unwrap().push([x, z, u, v]);
        for (i, row) in all.rows.iter().enumerate() {
            let length = all.length(i);
            // 곡선의 끝과 같은 식으로 셈해 두 점이 한 비트도 다르지 않게 한다.
            let end = |k: usize| if trims[i][k] > 0. { mix(row[k], row[1 - k], trims[i][k] / length) } else { row[k] };
            splits[i].sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut at = end(0);
            for (_, p) in &splits[i] {
                put(home[i], [at, *p]);
                at = *p;
            }
            put(home[i], [at, end(1)]);
        }
        for (cell, row) in added {
            put(cell, row);
        }
        for (cell, rows) in out {
            yards.insert(cell, rows.into());
        }
    }
    yards
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(yards: &Yards) -> Rows {
        let [x0, z0, x1, z1] = PLACES[0];
        let mut rows: Vec<[P; 2]> = yards.values().flat_map(|r| r.iter()).map(|&[x, z, u, v]| [[x, z], [u, v]]).collect();
        rows.retain(|r| r.iter().all(|p| p[0] >= x0 && p[0] <= x1 && p[1] >= z0 && p[1] <= z1));
        rows.sort_by(|a, b| a.as_flattened().partial_cmp(b.as_flattened()).unwrap());
        Rows { rows }
    }
    /// 점마다 거기서 만나는 칸.
    fn nodes(all: &Rows) -> BTreeMap<[u64; 2], Vec<End>> {
        let mut out: BTreeMap<_, Vec<End>> = BTreeMap::new();
        for (i, row) in all.rows.iter().enumerate() {
            for end in [0, 1] {
                out.entry(row[end].map(f64::to_bits)).or_default().push((i, end));
            }
        }
        out
    }
    /// 두 선로가 엇갈리는 네 갈래는 세지 않는다.
    fn worst(all: &Rows) -> f64 {
        let straightest = |ends: &Vec<End>, a: End| ends.iter().filter(|b| **b != a).map(|b| all.bend(a, *b)).fold(f64::INFINITY, js::min);
        nodes(all).values().filter(|e| (2..4).contains(&e.len())).flat_map(|ends| ends.iter().map(|a| straightest(ends, *a)).collect::<Vec<_>>()).filter(|b| *b < SHARP).fold(0., js::max)
    }
    /// 천안의 유치선은 한 점에서 3° 넘게 꺾이지 않고, 막힌 끝이 새로 생기지 않으며, 지도에서 0.5 m 안에 있다.
    #[test]
    fn sidings_leave_the_road_on_a_curve() {
        let mapped = crate::seoul::pack::mapped_yards();
        let (before, after) = (rows(&mapped), rows(&round_bends(mapped.clone())));
        let degrees = |v: f64| v * 180. / std::f64::consts::PI;
        let (was, now) = (degrees(worst(&before)), degrees(worst(&after)));
        println!("가장 꺾인 점 {was:.1}° → {now:.1}°, 칸 {} → {}", before.rows.len(), after.rows.len());
        assert!(was > 8., "{was}");
        assert!(now < 3., "{now}");
        // 구내의 경계를 넘어 이어지는 칸도 함께 본다. 구내 안의 칸만 세면 경계에서 잘린 칸이 막힌 끝으로 보인다.
        let dead = |yards: &Yards| {
            let [x0, z0, x1, z1] = PLACES[0];
            let inside = |p: &P| p[0] >= x0 && p[0] <= x1 && p[1] >= z0 && p[1] <= z1;
            let rows = yards.values().flat_map(|r| r.iter()).map(|&[x, z, u, v]| [[x, z], [u, v]]).filter(|r: &[P; 2]| r.iter().any(inside)).collect();
            let all = Rows { rows };
            nodes(&all).values().filter(|e| e.len() == 1 && inside(&all.rows[e[0].0][e[0].1])).count()
        };
        assert_eq!(dead(&mapped), dead(&round_bends(mapped.clone())));
        for p in after.rows.iter().flatten() {
            let off = |[a, b]: &[P; 2]| {
                let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
                let t = js::max(0., js::min(1., ((p[0] - a[0]) * dx + (p[1] - a[1]) * dz) / (dx * dx + dz * dz)));
                js::hypot(&[a[0] + dx * t - p[0], a[1] + dz * t - p[1]])
            };
            let near = before.rows.iter().map(off).fold(f64::INFINITY, js::min);
            assert!(near < 0.5, "{p:?} {near}");
        }
    }
}
