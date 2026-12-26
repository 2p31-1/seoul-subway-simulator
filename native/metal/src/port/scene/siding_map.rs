//! 지도의 측선 가운데 `seoul-yards.bin`의 토막이 담지 못한 것: 다리, 막힌 끝, 전차선이 없는 선로.
//! `scripts/seoul/sidings.py`가 OpenStreetMap에서 뽑는다. Map data © OpenStreetMap contributors, ODbL.
use crate::js;
use std::collections::HashMap;
use std::sync::LazyLock;

type Cell = (i32, i32);
type P2 = [f64; 2];
const NO_WIRE: u16 = 1;
const BRIDGE: u16 = 4;
const TUNNEL: u16 = 8;
/// 첫 점과 마지막 점에 지도가 차막이를 적었는가.
const STOPS: [u16; 2] = [128, 256];
/// 이보다 긴 다리는 옆 선로의 것이 아니라 따로 그리는 고가다.
const LONGEST: f64 = 250.;

/// 막힌 끝.
#[derive(Clone, Copy, Debug)]
pub struct End {
    pub at: P2,
    /// 선로가 들어가는 쪽.
    pub inward: P2,
    /// 지도에 차막이가 적혀 있는가.
    pub stop: bool,
}
#[derive(Default)]
struct SidingMap {
    ends: HashMap<Cell, Vec<End>>,
    bridges: HashMap<Cell, Vec<Vec<P2>>>,
    /// 전철화하지 않은 선로의 토막, 20 m 칸으로 나눈 것.
    bare: HashMap<Cell, Vec<[f64; 4]>>,
}
fn cell([x, z]: P2, size: f64) -> Cell {
    (js::floor(x / size) as i32, js::floor(z / size) as i32)
}
fn far([x, z]: P2, [u, v]: P2) -> f64 {
    js::hypot(&[u - x, v - z])
}
const BARE: f64 = 20.;

fn tracks() -> Vec<(u16, Vec<[i32; 2]>)> {
    let mut data: &[u8] = include_bytes!("../data/sidings.bin");
    let short = |b: &[u8]| i16::from_le_bytes([b[0], b[1]]);
    let wide = |b: &[u8]| i32::from_le_bytes([b[0], b[1], b[2], b[3]]);
    let mut out = vec![];
    while !data.is_empty() {
        let (head, rest) = data.split_at(12);
        let (flags, n) = (short(head) as u16, short(&head[2..]) as u16 as usize);
        let (steps, rest) = rest.split_at((n - 1) * 4);
        data = rest;
        let mut at = [wide(&head[4..]), wide(&head[8..])];
        let mut points = vec![at];
        for step in steps.chunks_exact(4) {
            at = [at[0] + short(step) as i32, at[1] + short(&step[2..]) as i32];
            points.push(at);
        }
        out.push((flags, points));
    }
    out
}
static MAP: LazyLock<SidingMap> = LazyLock::new(|| {
    let all = tracks();
    // 한 점에서 끝나는 선로의 수. 하나뿐이면 막힌 끝이다.
    let mut meet: HashMap<[i32; 2], u32> = HashMap::new();
    for (_, points) in &all {
        for p in [points[0], points[points.len() - 1]] {
            *meet.entry(p).or_default() += 1;
        }
    }
    let mut out = SidingMap::default();
    for (flags, raw) in &all {
        let points: Vec<P2> = raw.iter().map(|p| p.map(|q| q as f64 / 10.)).collect();
        let last = points.len() - 1;
        if flags & TUNNEL != 0 {
            continue;
        }
        let kind = flags >> 4 & 7;
        for (i, stop) in STOPS.into_iter().enumerate() {
            let end = if i == 0 { 0 } else { last };
            let stop = flags & stop != 0;
            // 표시가 없는 본선과 건넘선의 끝은 지도가 덜 그려진 자리다.
            if meet[&raw[end]] != 1 || !stop && !matches!(kind, 1..=3) {
                continue;
            }
            let on = |k: usize| points[if i == 0 { k } else { last - k }];
            let Some(next) = (1..=last).map(on).find(|p| far(on(0), *p) > 2.) else { continue };
            let at = on(0);
            let length = far(at, next);
            let inward = [(next[0] - at[0]) / length, (next[1] - at[1]) / length];
            out.ends.entry(cell(at, 250.)).or_default().push(End { at, inward, stop });
        }
        if flags & BRIDGE != 0 && points.windows(2).map(|w| far(w[0], w[1])).sum::<f64>() <= LONGEST {
            out.bridges.entry(cell(points[last / 2], 250.)).or_default().push(points.clone());
        }
        if flags & NO_WIRE != 0 {
            for w in points.windows(2) {
                let ([a, b], [u, v]) = (w[0], w[1]);
                let n = js::max(1., js::ceil(far(w[0], w[1]) / BARE));
                for k in 0..n as i32 {
                    let at = |k: f64| [a + (u - a) * k / n, b + (v - b) * k / n];
                    let (p, q) = (at(k as f64), at(k as f64 + 1.));
                    out.bare.entry(cell([(p[0] + q[0]) / 2., (p[1] + q[1]) / 2.], BARE)).or_default().push([p[0], p[1], q[0], q[1]]);
                }
            }
        }
    }
    out
});

/// 250 m 칸 안의 막힌 끝.
pub fn ends(at: Cell) -> &'static [End] {
    MAP.ends.get(&at).map_or(&[], |v| v)
}
/// 가운데가 250 m 칸 안에 있는 짧은 다리들.
pub fn bridges(at: Cell) -> &'static [Vec<P2>] {
    MAP.bridges.get(&at).map_or(&[], |v| v)
}
/// 지도에 전철화하지 않았다고 적힌 선로 위인가.
pub fn unwired(x: f64, z: f64) -> bool {
    let (i, j) = cell([x, z], BARE);
    let near = (i - 1..=i + 1).flat_map(|i| (j - 1..=j + 1).map(move |j| (i, j))).filter_map(|k| MAP.bare.get(&k)).flatten();
    near.into_iter().any(|&[a, b, u, v]| {
        let (dx, dz) = (u - a, v - b);
        let t = js::max(0., js::min(1., ((x - a) * dx + (z - b) * dz) / js::or(dx * dx + dz * dz, 1.)));
        js::hypot(&[x - a - dx * t, z - b - dz * t]) < 0.4
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_map_has_its_ends_bridges_and_bare_tracks() {
        let ends: Vec<_> = MAP.ends.values().flatten().collect();
        let marked = ends.iter().filter(|e| e.stop).count();
        println!("막힌 끝 {}곳(차막이 {marked}), 다리 {}개", ends.len(), MAP.bridges.values().map(Vec::len).sum::<usize>());
        assert!(marked > 850 && ends.len() > marked + 300);
        // 용산 북서쪽 유치선의 끝(OSM 380059548).
        assert!(ends.iter().any(|e| e.stop && far(e.at, [-855.2, 3582.1]) < 0.5 && e.inward[1] > 0.9));
        for e in &ends {
            assert!((far(e.inward, [0., 0.]) - 1.).abs() < 1e-9);
        }
        // 토막이 놓이는 자리에서 비전화 선로를 찾는다.
        let rows = crate::seoul::pack::yards();
        let count = rows.values().flat_map(|r| r.iter()).filter(|[a, b, u, v]| unwired((a + u) / 2., (b + v) / 2.)).count();
        println!("전차선이 없는 토막 {count}칸");
        assert!(count > 2000);
    }
}
