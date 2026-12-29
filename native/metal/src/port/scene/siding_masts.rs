//! 측선의 전주가 서는 자리. 지도의 측선은 18 m가 안 되는 토막이라, 토막마다 한 본씩 세우면 실제보다 훨씬 촘촘하다.
//! 분기기에서 분기기까지 이어진 토막들을 한 줄로 보고, 그 위에 나누어 세운다.
//!
//! 간격은 OSM에 적힌 전철주(power=catenary_mast)에서 쟀다. 서울 둘레의 측선과 구내에서 간격의 가운데값은 분기기에서
//! 100 m 넘게 떨어진 곳이 46.5 m(넷에 하나는 50 m 위), 40~100 m가 35.9 m, 40 m 안이 26.9 m이고, 반지름
//! 250~400 m의 곡선에서는 21.4 m다. 아래의 값은 그 선로 58줄(14.8 km, 397칸)의 전주 수에 맞춘 것으로, 셈한 수는
//! 실제의 95 %이고 줄마다 0.7본 어긋난다. 기록이 없는 구내도 같다고 본 것은 추정이다.
use super::land::Yards;
use super::sidetrack_support::joined;
use crate::js;
use crate::lines::mix;
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

type P2 = [f64; 2];
type Row = [f64; 4];
/// 곧고 분기기에서 먼 곳의 간격.
const SPAN: f64 = 50.;
/// 분기기 바로 옆의 간격과, 거기서 `SPAN`까지 늘어나는 거리.
const AT_SWITCH: f64 = 22.;
const REACH: f64 = 100.;
/// 가장 좁은 간격. 지도의 토막(18 m까지)보다 길어서 칸마다 설 마디가 있다.
const LEAST: f64 = 20.;
/// 이보다 짧은 줄에는 세우지 않는다. 전선은 이웃한 줄의 전주에 걸린다. 추정.
const SHORT: f64 = 20.;
/// 굽은 선로에서 전선이 두 전주 사이에서 선로의 가운데를 벗어나는 한도.
const OFF: f64 = 0.25;

/// 전주에서 옆 측선의 가운데까지 비우는 거리, 먼저 지킬 것부터. 열차 너비의 반과 받침의 반은 1.93 m다. 앞의 것은 2.0 m에서, 제 선로가
/// 굽어 자리가 5 mm까지 가까워지는 몫을 뺀 값이다. 어느 마디의 어느 어깨에도 그만한 틈이 없으면 전선이 받침을 잃지 않게 뒤의 것으로 세운다.
/// 뒤의 것은 처음부터 쓰던 값이고 근거는 적혀 있지 않다. 선로 사이가 4 m가 안 되는 구내의 실제 전주 자리는 확인하지 못했다.
pub const CLEAR: [f64; 2] = [1.995, 1.8];

/// 전주 하나가 설 수 있는 자리: 토막과 그 끝의 번호.
pub type Spot = (Row, usize);
/// 한 전주의 자리들, 먼저 고를 것부터.
type Choice = Arc<Vec<Spot>>;

fn key(row: Row) -> [u64; 4] {
    row.map(|q| (q + 0.).to_bits())
}
/// 토막의 `end` 쪽 끝.
fn at(row: Row, end: usize) -> P2 {
    [row[2 * end], row[2 * end + 1]]
}
fn long(row: Row) -> f64 {
    js::hypot(&[row[2] - row[0], row[3] - row[1]])
}
/// `row`가 든 줄의 토막들과, 줄을 따라갈 때 저마다 나중에 닿는 끝. 어느 토막에서 시작해도 차례가 같다.
fn chain(yards: &Yards, row: Row) -> Vec<Spot> {
    let mut seen = HashSet::from([key(row)]);
    let mut walk = |end: usize| {
        let (mut out, mut last) = (vec![], (row, end));
        loop {
            let (now, [x, z]) = (last.0, at(last.0, last.1));
            let mut others = joined(yards, x, z).filter(move |r| **r != now);
            let (Some(next), None) = (others.next(), others.next()) else { return out };
            if !seen.insert(key(*next)) {
                return out;
            }
            last = (*next, usize::from(at(*next, 0) == [x, z]));
            out.push(last);
        }
    };
    let (on, back) = (walk(1), walk(0));
    // 거꾸로 걸은 쪽은 차례와 방향을 뒤집는다.
    let mut out: Vec<Spot> = back.into_iter().rev().map(|(r, end)| (r, 1 - end)).collect();
    out.push((row, 1));
    out.extend(on);
    let (first, last) = (at(out[0].0, 1 - out[0].1), at(out[out.len() - 1].0, out[out.len() - 1].1));
    if (last[0], last[1]) < (first[0], first[1]) {
        out.reverse();
        out.iter_mut().for_each(|spot| spot.1 = 1 - spot.1);
    }
    out
}
/// 줄의 한 자리에서 이웃한 전주까지의 거리. `end`는 가까운 분기기나 줄 끝까지의 거리, `bend`는 1 m에 도는 각이다.
fn span(end: f64, bend: f64) -> f64 {
    let open = mix(AT_SWITCH, SPAN, js::min(1., end / REACH));
    // 반지름 R의 곡선에서 s만큼 떨어진 두 전주 사이의 가운데는 s²/8R을 벗어난다.
    let curved = js::sqrt(8. * OFF / js::max(1e-9, bend));
    js::max(LEAST, js::min(open, curved))
}
/// 줄의 처음부터 토막마다의 끝까지를 그 자리의 간격으로 나눈 값. 1이 전주 한 칸이다.
fn bays(chain: &[Spot]) -> Vec<f64> {
    let way = |&(row, end): &Spot| {
        let ([x, z], [u, v]) = (at(row, 1 - end), at(row, end));
        [u - x, v - z]
    };
    let turns: Vec<f64> = chain
        .windows(2)
        .map(|w| {
            let ([a, b], [c, d]) = (way(&w[0]), way(&w[1]));
            js::abs(js::atan2(a * d - b * c, a * c + b * d))
        })
        .collect();
    let length: f64 = chain.iter().map(|spot| long(spot.0)).sum();
    let (mut s, mut sum) = (0., 0.);
    let piece = |(k, spot): (usize, &Spot)| {
        let own = long(spot.0);
        let near = &turns[k.saturating_sub(1)..(k + 1).min(turns.len())];
        let bend = near.iter().sum::<f64>() / js::max(1., near.len() as f64) / own;
        let middle = s + own / 2.;
        s += own;
        sum += own / span(js::min(middle, length - middle), bend);
        sum
    };
    chain.iter().enumerate().map(piece).collect()
}
/// 줄의 전주들. 줄의 두 끝은 분기기나 막힌 끝이라 그 사이의 마디에만 선다.
fn choices(chain: &[Spot]) -> Vec<Vec<Spot>> {
    if chain.iter().map(|spot| long(spot.0)).sum::<f64>() < SHORT {
        return vec![];
    }
    let bays = bays(chain);
    let total = bays[bays.len() - 1];
    let n = js::max(1., js::round(total));
    let mut out: Vec<Vec<(f64, Spot)>> = vec![vec![]; n as usize];
    for (spot, upto) in chain[..chain.len() - 1].iter().zip(&bays) {
        let q = upto / total * n;
        let k = js::min(js::floor(q), n - 1.);
        out[k as usize].push((js::abs(q - k - 0.5), *spot));
    }
    for places in &mut out {
        js::sort_by(places, |p, q| p.0 - q.0);
    }
    out.into_iter().map(|places| places.into_iter().map(|p| p.1).collect()).collect()
}

/// 지금까지 물은 줄들의 전주.
#[derive(Default)]
pub struct SidingMasts(Mutex<HashMap<[u64; 4], [Option<Choice>; 2]>>);
impl SidingMasts {
    /// 이 토막의 `end` 쪽 끝이 전주의 자리 가운데 하나이면 그 전주의 모든 자리.
    pub fn at(&self, yards: &Yards, row: Row, end: usize) -> Option<Choice> {
        let mut known = self.0.lock().unwrap();
        if !known.contains_key(&key(row)) {
            let chain = chain(yards, row);
            for (row, _) in &chain {
                known.insert(key(*row), [None, None]);
            }
            for places in choices(&chain) {
                let places = Arc::new(places);
                for (row, end) in places.iter() {
                    known.get_mut(&key(*row)).unwrap()[*end] = Some(places.clone());
                }
            }
        }
        known[&key(row)][end].clone()
    }
}
/// 길이 `length`인 다리에서 `part`에 놓인 토막의 처음에 전주가 서는가.
pub fn on_bridge(length: f64, [from, to]: [f64; 2]) -> bool {
    let n = if length < SHORT { 0. } else { js::ceil(length / SPAN) };
    js::floor(from * n + 0.5) < js::floor(to * n + 0.5)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn yards(rows: &[Row]) -> Yards {
        let mut out: HashMap<(i32, i32), Vec<Row>> = HashMap::new();
        for r in rows {
            let cell = [(r[0] + r[2]) / 2., (r[1] + r[3]) / 2.].map(|q| js::floor(q / 250.) as i32);
            out.entry((cell[0], cell[1])).or_default().push(*r);
        }
        out.into_iter().map(|(cell, rows)| (cell, rows.into_boxed_slice())).collect()
    }
    /// 토막의 방향이 섞여 있고 칸의 경계를 넘는 줄에서, 어느 토막부터 물어도 전주는 같은 자리에 선다.
    #[test]
    fn masts_stand_alike_whichever_piece_is_asked_first() {
        let mut rows: Vec<Row> = (0..20).map(|k| [f64::from(k) * 17., 5., f64::from(k + 1) * 17., 5.]).collect();
        rows[3] = [68., 5., 51., 5.];
        rows[11] = [204., 5., 187., 5.];
        let yards = yards(&rows);
        let first = |order: &mut dyn Iterator<Item = &Row>| {
            let masts = SidingMasts::default();
            let mut out = vec![];
            for row in order {
                for end in 0..2 {
                    if masts.at(&yards, *row, end).is_some_and(|places| places[0] == (*row, end)) {
                        out.push(at(*row, end)[0]);
                    }
                }
            }
            js::sort_by(&mut out, |p, q| p - q);
            out
        };
        let stand = first(&mut rows.iter());
        assert_eq!(stand, first(&mut rows.iter().rev()));
        assert_eq!(stand.len(), 9, "{stand:?}");
        assert!(stand.windows(2).all(|w| (17. ..=68.).contains(&(w[1] - w[0]))), "{stand:?}");
    }
    /// 분기기에서 줄이 나뉘고, 짧은 줄에는 서지 않으며, 굽은 줄에는 더 촘촘히 선다.
    #[test]
    fn a_switch_parts_the_rows_and_a_curve_brings_the_masts_closer() {
        let rows = [[0., 5., 17., 5.], [17., 5., 34., 5.], [34., 5., 51., 5.], [34., 5., 50., 9.]];
        let yards = yards(&rows);
        assert_eq!(chain(&yards, rows[1]).len(), 2);
        assert_eq!(chain(&yards, rows[3]).len(), 1);
        assert!(choices(&chain(&yards, rows[3])).is_empty());
        // OSM의 전주에서 잰 간격들.
        for (end, bend, measured) in [(150., 0., 50.), (20., 0., 26.9), (150., 1. / 325., 21.4), (150., 1. / 600., 31.1)] {
            assert!(js::abs(span(end, bend) - measured) < 5., "{end} {bend}: {}", span(end, bend));
        }
    }
    #[test]
    fn a_bridge_has_its_masts_once() {
        let stand = |length: f64, n: i32| (0..n).filter(|k| on_bridge(length, [k, &(k + 1)].map(|k| f64::from(*k) / f64::from(n)))).count();
        assert_eq!([stand(15., 1), stand(40., 3), stand(120., 7), stand(240., 14)], [0, 1, 3, 5]);
    }
    /// 온 지도의 줄에서, 한 칸을 줄여 잡지 않았으면 전주마다 설 마디가 있다.
    #[test]
    fn every_long_siding_of_the_map_has_its_masts() {
        let yards = crate::seoul::pack::yards();
        let (masts, mut pieces, mut stand, mut bare) = (SidingMasts::default(), 0, 0, vec![]);
        for row in yards.values().flat_map(|rows| rows.iter()) {
            pieces += 1;
            stand += (0..2).filter(|end| masts.at(&yards, *row, *end).is_some_and(|places| places[0] == (*row, *end))).count();
            let chain = chain(&yards, *row);
            let places = choices(&chain);
            if bays(&chain)[chain.len() - 1] >= places.len() as f64 && places.iter().any(Vec::is_empty) {
                bare.push(*row);
            }
        }
        println!("측선 {pieces}칸에 전주 {stand}본");
        assert!(stand * 2 < pieces && stand > pieces / 10, "{stand} of {pieces}");
        assert!(bare.is_empty(), "{} {:?}", bare.len(), &bare[..bare.len().min(5)]);
    }
}
