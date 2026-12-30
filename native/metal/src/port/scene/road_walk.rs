//! 길가의 보도가 실제로 깔리는 자리.
//!
//! 도로를 그리는 쪽(`seoul_roads`)은 옆길이 붙는 곳과 둥근 모퉁이에서 보도를 끊는다. 출구의 앞바닥과 길가의
//! 물건은 `Land::paving`에 보도의 높이를 묻는데, 예전에는 끊긴 곳을 모르고 토막의 양 끝만 보고 답했다. 그래서
//! 없는 보도에 맞춘 바닥이 모퉁이의 차도 위로 나왔다(청구 3번). 두 쪽이 여기 있는 한 규칙을 쓴다.
use super::land::SideTrack;
use super::road_corner::{Corner, corners, footway, rounded, walk_past, walk_run};
use super::road_elbow::{Elbow, elbows, held};
use super::road_grade::{Grade, RoadGrade};
use super::road_meet::{Meets, rest};
use super::road_network::{Cell, RoadId};
use super::subway_entrances::at_entrance;
use crate::material::KeyMap;
use std::sync::{Arc, RwLock};

/// 두 차도 사이가 이보다 넓으면 분리대가 아니라 땅으로 본다(m). 중앙 정류장 둘레에서는 11 m쯤까지 벌어진다.
pub const MEDIAN: f64 = 14.;
/// 보도 윗면. 도로면에서 잰다.
const TOP: f64 = 0.135;

/// 한 방향 도로의 왼쪽이 마주 보는 차도와의 분리대인가. 두 차도 사이에 출구가 있으면 사람이 다니는 곳이라
/// 보도를 남긴다.
pub fn parted(meets: &Meets, way: u32) -> bool {
    let w = &meets.ways[way as usize];
    let [x, z] = w.at(w.length / 2., -w.width / 2. - 3.);
    meets.parted(way, MEDIAN) && !at_entrance(x, z, w.length / 2. + 4.)
}

/// 도로 한 토막의 한쪽 보도.
#[derive(Debug)]
struct Strip {
    x: f64,
    z: f64,
    dx: f64,
    dz: f64,
    length: f64,
    /// 양 끝의 도로면.
    level: [f64; 2],
    sign: f64,
    /// 가장자리와 보도 바깥까지의 옆 거리.
    near: f64,
    far: f64,
    runs: Vec<[f64; 2]>,
}
impl Strip {
    fn height(&self, t: f64) -> f64 {
        self.level[0] + (self.level[1] - self.level[0]) * t / self.length + TOP
    }
    fn top(&self, x: f64, z: f64) -> Option<f64> {
        let (x, z) = (x - self.x, z - self.z);
        let (t, q) = (x * self.dx + z * self.dz, (z * self.dx - x * self.dz) * self.sign);
        ((self.near..=self.far).contains(&q) && self.runs.iter().any(|[lo, hi]| (*lo..=*hi).contains(&t))).then(|| self.height(t))
    }
    fn edges(&self) -> impl Iterator<Item = SideTrack> + '_ {
        let at = |t: f64| {
            let q = self.far * self.sign;
            [self.x + self.dx * t - self.dz * q, self.z + self.dz * t + self.dx * q, self.height(t)]
        };
        self.runs.iter().map(move |[lo, hi]| {
            let ([x, z, y], [u, v, h]) = (at(*lo), at(*hi));
            SideTrack { x, z, u, v, y, h }
        })
    }
}

/// 한 칸의 도로에 딸린 보도.
#[derive(Debug, Default)]
pub struct Walks {
    strips: Vec<Strip>,
    corners: Vec<Corner>,
    elbows: Vec<Elbow>,
}
impl Walks {
    /// `laid`는 그 도로에 땅에서 걸어 오를 수 있는 보도가 있는지, `level`은 `RoadGrade::profile`과 같은 높이를, `turns`는 꺾인 마디의
    /// 모퉁이로 이어지는지(`road_elbow::grounded`) 답한다.
    fn new(grade: &RoadGrade, cell: Cell, laid: &dyn Fn(RoadId) -> bool, level: &dyn Fn(RoadId) -> Grade, turns: &dyn Fn(RoadId) -> bool) -> Self {
        let ids: Vec<RoadId> = grade.roads.corrected(cell).filter(|id| laid(*id)).collect();
        let mut out = Self::default();
        if ids.is_empty() {
            return out;
        }
        let meets = Meets::with(grade, cell, level);
        let mut known: KeyMap<u32, Vec<Corner>> = KeyMap::default();
        for id in ids {
            let r = &grade.roads[id];
            let g = level(id);
            let length = r.length();
            let way = meets.find(id).filter(|i| meets.ways[*i as usize].main);
            let round = way.map_or_else(Default::default, |way| {
                let near: Vec<u32> = meets.around(way).chain([way]).collect();
                for i in &near {
                    known.entry(*i).or_insert_with(|| corners(&meets, *i, meets.around(*i)));
                }
                out.corners.extend(&known[&way]);
                rounded(&meets.ways[way as usize], near.iter().flat_map(|i| &known[i]))
            });
            let bends = way.map_or([None, None], |way| elbows(grade, &meets, way, turns));
            out.elbows.extend(bends.iter().flatten().filter(|e| e.own).cloned());
            let divided = r.divided || r.back == 0. && way.is_some_and(|i| parted(&meets, i));
            let (half, side) = (r.width * 0.5, footway(r.width));
            for (sign, round) in [1., -1.].into_iter().zip(round) {
                if divided && sign < 0. {
                    continue;
                }
                let mut cuts = way.map_or_else(Vec::new, |i| meets.openings(i, sign * (half + 0.1), sign * (half + side)));
                cuts.extend(round);
                let round = held(&bends, sign);
                let out_by = |turn: f64, held: bool| if held { 0. } else { walk_past(turn * 0.01, sign, r.width, length) };
                let past = [-out_by(r.begin, round[0]), length + out_by(r.end, round[1])];
                let runs: Vec<_> = rest(0., length, &mut cuts).into_iter().filter_map(|run| walk_run(run, length, past, round)).collect();
                if !runs.is_empty() {
                    let (dx, dz) = ((r.u - r.x) / length, (r.v - r.z) / length);
                    out.strips.push(Strip { x: r.x, z: r.z, dx, dz, length, level: [g.a, g.b], sign, near: half, far: half + side + 0.1, runs });
                }
            }
        }
        out
    }
    /// 이 점에 깔린 보도의 윗면. 없으면 -∞.
    pub fn top(&self, x: f64, z: f64) -> f64 {
        let corners = self.corners.iter().filter_map(|c| Some(c.walk([x, z])? + TOP));
        let elbows = self.elbows.iter().filter_map(|e| Some(e.walk([x, z])? + TOP));
        self.strips.iter().filter_map(|s| s.top(x, z)).chain(corners).chain(elbows).fold(f64::NEG_INFINITY, f64::max)
    }
    /// 둥근 모퉁이의 아스팔트나 연석 위인가.
    pub fn round(&self, x: f64, z: f64) -> bool {
        self.corners.iter().any(|c| c.covers([x, z], 0.)) || self.elbows.iter().any(|e| e.covers([x, z]))
    }
    /// 보도의 바깥 가장자리.
    pub fn edges(&self) -> impl Iterator<Item = SideTrack> + '_ {
        let round = self.corners.iter().flat_map(|c| c.rim()).chain(self.elbows.iter().flat_map(|e| e.rim())).map(|[a, b]| SideTrack { x: a[0], z: a[1], u: b[0], v: b[1], y: a[2] + TOP, h: b[2] + TOP });
        self.strips.iter().flat_map(Strip::edges).chain(round)
    }
}

/// 칸마다 한 번 셈해 둔 보도.
#[derive(Default)]
pub struct WalkMap(RwLock<KeyMap<Cell, Arc<Walks>>>);
impl WalkMap {
    pub fn at(&self, grade: &RoadGrade, cell: Cell, laid: &dyn Fn(RoadId) -> bool, level: &dyn Fn(RoadId) -> Grade, turns: &dyn Fn(RoadId) -> bool) -> Arc<Walks> {
        if let Some(found) = self.0.read().unwrap().get(&cell) {
            return found.clone();
        }
        // 셈하는 동안 잠그지 않는다. 두 곳에서 함께 셈해도 답이 같다.
        let made = Arc::new(Walks::new(grade, cell, laid, level, turns));
        self.0.write().unwrap().entry(cell).or_insert(made).clone()
    }
}
/// 이 점에 보도가 닿을 수 있는 도로의 칸. 도로는 가운데가 드는 칸에 적혀 있다.
pub fn cells([x0, z0, x1, z1]: [f64; 4]) -> impl Iterator<Item = Cell> {
    let span = |a: f64, b: f64| ((a - 50.) / 250.).floor() as i32..=((b + 50.) / 250.).floor() as i32;
    let across = span(z0, z1);
    span(x0, x1).flat_map(move |i| across.clone().map(move |j| (i, j)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::road_meet::tests::{divided, meets};

    /// 네거리의 네 모퉁이에서 그려지는 보도의 띠와 답이 같다.
    #[test]
    fn the_walk_of_a_corner_lies_behind_its_kerb() {
        let m = divided();
        let found: Vec<Corner> = (0..8).flat_map(|i| corners(&m, i, (0..8).filter(move |o| *o != i))).collect();
        assert_eq!(found.len(), 4);
        for c in &found {
            let at = |a: f64, b: f64| [0, 1].map(|k| c.at[k] + (c.arms[0][k] * a + c.arms[1][k] * b) * c.size);
            // 모서리는 차도, 호 바로 안쪽은 보도, 호의 중심은 보도 너머의 땅이다.
            let behind = |d: f64| {
                let k = 1. - (1. - d / c.size) * std::f64::consts::FRAC_1_SQRT_2;
                at(k, k)
            };
            assert!(c.covers(at(0.05, 0.05), 0.) && c.walk(at(0.05, 0.05)).is_none());
            assert!(!c.covers(behind(0.6), 0.) && c.walk(behind(0.6)).is_some(), "{c:?}");
            assert!(c.walk(at(0.98, 0.98)).is_none() || c.side.iter().any(|w| w + 0.1 > c.size * 0.9));
            for [a, b] in c.rim() {
                // 가장자리의 조금 안쪽은 보도다.
                let middle = [(a[0] + b[0]) / 2., (a[1] + b[1]) / 2.];
                let toward = [c.at[0] - middle[0], c.at[1] - middle[1]];
                let long = toward[0].hypot(toward[1]);
                assert!(c.walk([middle[0] + toward[0] / long * 0.6, middle[1] + toward[1] / long * 0.6]).is_some(), "{c:?}");
            }
        }
    }
    /// 옆길이 덮는 구간과 둥근 모퉁이 사이에 연석과 점자 블록의 조각이 남지 않는다. 옆길의 폭을 0.3 m 좁혀 재므로
    /// 예전에는 모서리마다 그만큼의 틈이 남았다(청구 3번).
    #[test]
    fn nothing_is_left_between_a_side_street_and_the_corner() {
        // 지하철 출구가 없는 먼 자리의 네거리.
        const O: f64 = 90000.;
        let m = meets(&[[O - 40., O, O, O, 14., 2., 2.], [O, O, O + 40., O, 14., 2., 2.], [O, O - 40., O, O, 14., 2., 2.], [O, O, O, O + 40., 14., 2., 2.]]);
        let found: Vec<Corner> = (0..4).flat_map(|i| corners(&m, i, (0..4).filter(move |o| *o != i))).collect();
        assert_eq!(found.len(), 4);
        for way in 0..4 {
            let w = &m.ways[way as usize];
            for (sign, round) in [1., -1.].into_iter().zip(rounded(w, found.iter())) {
                let mut cuts = m.openings(way, sign * 8.4, sign * 8.8);
                assert_eq!(cuts.len(), 1);
                cuts.extend(round);
                let left = rest(0., w.length, &mut cuts);
                assert!(left.len() == 1 && left[0][1] - left[0][0] > 20., "{way} {sign}: {left:?}");
            }
        }
    }
}
