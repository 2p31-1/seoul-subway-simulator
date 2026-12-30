//! 월계역 3번 출구의 남쪽에서 길과 노반 사이에 서는 낮은 콘크리트 담과 그 위의 어두운 방음벽(사진 20242, 27044).
//! 입구 기둥의 바로 옆에서 시작하고, 자갈 비탈은 담 뒤에서 끝난다.
//!
//! 사진에는 입구에서 두세 칸까지만 보인다. 그 남쪽은 지도로 정했다. 비탈의 발끝은 바깥 선로에서 약 5 m이고 월계로53길의
//! 차도는 z -7293~-7186에서 선로 가운데에서 2.9~6.4 m라, 비탈과 보도가 함께 들어갈 자리가 없는 데까지 담이 이어진다(추정).
//! 선로에서의 거리, 판의 높이와 색도 어림이다.
use super::geometry::Batch;
use super::turnout::Axis;
use super::verge::{Barrier, Place, barrier};
use super::wall_ends::WOLGYE_SOUTH;
use super::wayside::cross_section;
use crate::course::Course;
use crate::js;
use crate::lines::smoothstep;
use crate::material::{Mat, WEB_LOOK};
use crate::seoul::noise::NoiseRun;

pub(super) const STYLE: &str = "streetGrey";
/// 담의 밑. 옆길은 레일보다 약 2 m 낮다. 남쪽의 높이는 확인하지 못해 넉넉히 내린다.
pub(super) const DEEP: f64 = 6.;
/// 입구 기둥의 남쪽 모서리와, 비탈이 다시 길에 닿지 않는 남쪽 끝.
const DOOR: [f64; 2] = [7140., -7293.9];
const SOUTH: [f64; 2] = [7148., -7186.];
/// 바깥 선로에서 담의 가운데까지. 입구 옆에서는 기둥의 선에 서고, 전주의 기초(2.77 m까지) 앞에서 표의 벽의 선으로 나간다.
const NEAR: f64 = 2.03;
const FAR: f64 = 3.16;
/// 입구에서 그 꺾임까지의 거리.
const TURN: [f64; 2] = [2.9, 4.5];
/// 노반이 끝나는 자리. 멀리서는 받침(반두께 0.17 m) 속이고, 입구 옆에서는 계단 앞의 낮은 담(`rail_ground::behind_stairs`) 속이다.
/// 케이블 홈(3.05 m까지)이 담에 걸린 것으로 보지 않을 만큼은 나간다.
const BED: [f64; 2] = [1.83, 3.06];
/// 담의 남쪽 끝을 지나며 비탈이 다시 퍼지는 길이. 담이 끝나기 조금 전부터다.
const FAN: [f64; 2] = [-1.5, 6.5];

struct Wall {
    side: f64,
    /// 선형에서 남쪽으로 가는 부호.
    way: f64,
    door: f64,
    /// 표의 벽이 시작되는 곳과 담의 남쪽 끝.
    gate: f64,
    end: f64,
}
impl Wall {
    /// 입구에서 남쪽으로 잰 거리.
    fn along(&self, d: f64) -> f64 {
        (d - self.door) * self.way
    }
    fn between(&self, d: f64, [near, far]: [f64; 2]) -> f64 {
        let t = (self.along(d) - TURN[0]) / (TURN[1] - TURN[0]);
        near + (far - near) * js::max(0., js::min(1., t))
    }
}
struct Found(Option<Wall>);
fn wall(c: &Course) -> Option<&Wall> {
    if WEB_LOOK || !c.line.code.starts_with("K1") {
        return None;
    }
    let find = || {
        let st = c.stations.iter().find(|s| s.stop.name == "월계")?;
        let [(door, _), (gate, x), (end, _)] = [DOOR, WOLGYE_SOUTH, SOUTH].map(|[x, z]| cross_section(c, x, z, st.d));
        Some(Wall { side: js::sign(x), way: js::sign(end - door), door, gate, end })
    };
    c.memo.peek(|| Found(find())).0.as_ref()
}

/// 표의 "grey" 벽에서 이 담의 구간만 어두운 벽으로 바꾼다.
pub(super) fn restyle(c: &Course, runs: Vec<NoiseRun>) -> Vec<NoiseRun> {
    let Some(w) = wall(c) else { return runs };
    let (lo, hi) = (js::min(w.gate, w.end), js::max(w.gate, w.end));
    let cut = |r: NoiseRun| {
        if r.style != "grey" || r.side != w.side || r.last <= lo || r.first >= hi {
            return vec![r];
        }
        let here = NoiseRun { first: js::max(lo, r.first), last: js::min(hi, r.last), style: STYLE, ..r };
        let parts = [NoiseRun { last: lo, ..r }, here, NoiseRun { first: hi, ..r }];
        parts.into_iter().filter(|p| p.last - p.first > 0.01).collect()
    };
    runs.into_iter().flat_map(cut).collect()
}

/// 담 때문에 노반이 끝나는 자리.
pub(super) struct Edge {
    /// 바깥 선로에서 그 자리까지.
    at: f64,
    /// 그 바깥의 비탈이 제 너비에서 차지하는 몫. 담 앞에서는 0이고 담이 끝나면 1까지 는다.
    past: f64,
}
impl Edge {
    /// 바깥 선로에서 `out` 떨어진 비탈의 점이 놓이는 자리.
    pub fn held(&self, out: f64) -> f64 {
        if out <= self.at { out } else { self.at + (out - self.at) * self.past }
    }
    /// 바깥 비탈이 담 앞에서 한 장으로 접히는 몫. 0이면 폭이 없는 면이 된다.
    pub fn share(&self) -> f64 {
        js::max(0.004, self.past)
    }
    pub fn whole(&self) -> bool {
        self.past <= 0.
    }
    /// 바깥 선로에서 `out` 떨어진 곳에서 바깥으로 남은 폭.
    pub fn room(&self, out: f64) -> f64 {
        js::max(0., self.at - out)
    }
}
pub(super) fn edge(c: &Course, d: f64, side: f64) -> Option<Edge> {
    let w = wall(c).filter(|w| w.side == side)?;
    let (s, end) = (w.along(d), w.along(w.end));
    if s < 0. || s >= end + FAN[1] {
        return None;
    }
    Some(Edge { at: w.between(d, BED), past: smoothstep(end + FAN[0], end + FAN[1], s) })
}
/// `a`와 `z` 사이에 그런 자리가 있는가.
pub(super) fn beside(c: &Course, [a, z]: [f64; 2], side: f64) -> bool {
    wall(c).is_some_and(|w| {
        let (p, q) = (w.along(a), w.along(z));
        w.side == side && js::max(p, q) > 0. && js::min(p, q) < w.along(w.end) + FAN[1]
    })
}
/// 계단 앞의 낮은 담이 이 담에 자리를 내주는 곳인가. 꺾임을 조금 지나 겹친다.
pub(super) fn takes_over(c: &Course, d: f64, side: f64) -> bool {
    edge(c, d, side).is_some() && wall(c).is_some_and(|w| w.along(d) > TURN[0] + 0.4)
}

/// 입구 기둥에서 표의 벽까지. 출구를 비워 두는 자리(`wall_ends`)라 표에는 없다.
pub(super) fn gate(b: &Batch, a: f64, z: f64, side: f64, outer: Axis) {
    let c = &*b.course;
    let Some(w) = wall(c).filter(|w| w.side == side) else { return };
    let x = |d: f64| outer(d) + side * w.between(d, [NEAR, FAR]);
    // 기둥이 꺾이는 데에 오도록 칸마다 따로 둔다.
    let ends = [w.door, w.door + w.way * TURN[0], w.door + w.way * TURN[1], w.gate];
    for pair in ends.windows(2) {
        let (first, last) = (js::min(pair[0], pair[1]), js::max(pair[0], pair[1]));
        let run = Barrier { first, last, side, style: STYLE, a: js::max(a, first), z: js::min(z, last) };
        if run.a < run.z {
            barrier(b, &run, side, outer, Some(Place { x: &x, lift: &|_| 0., deep: DEEP, free: [false; 2] }));
        }
    }
    // 입구 쪽 끝에서 받침의 속을 막는다.
    if w.door >= a && w.door < z {
        const FOOT: f64 = 0.28;
        b.box_(Mat::CEMENT, w.door, x(w.door), (FOOT - DEEP) / 2., 0.34, FOOT + DEEP, 0.05, 0xa49c8f);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Surfaces;
    use crate::scene::ballast::SHOULDER;
    use crate::scene::pieces::pieces;
    use crate::scene::rail_ground::RAIL_BANK;
    use crate::scene::verge::barriers;
    use crate::scene::way::{outer_axis, track_section};
    use crate::seoul::city;
    use crate::seoul::network::{Database, departure};
    use std::sync::Arc;

    /// 3번 출구의 남쪽에서 자갈 비탈이 담을 넘어 보도로 나오지 않고, 입구 기둥 옆부터 담과 방음벽이 끊기지 않는다.
    /// 담이 끝난 뒤에는 비탈이 다시 있다.
    #[test]
    fn the_bank_ends_behind_the_wall_south_of_wolgye_three() {
        if WEB_LOOK {
            return;
        }
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let kit = Surfaces::open();
        let mut wrong: Vec<String> = vec![];
        for line in ["K1", "K1S"] {
            for dir in [1.0_f64, -1.0_f64] {
                let start = if dir > 0.0_f64 { 0 } else { data.route(line).stops.len() - 1 };
                let (plan, tracks) = departure(&data, line, start, dir, None, None);
                let c = Arc::new(Course::new(&plan.line, dir, &tracks));
                let st = c.stations.iter().find(|s| s.stop.name == "월계").unwrap();
                let [(door, x), (end, _)] = [[7140.0_f64, -7293.9_f64], [7148.0_f64, -7186.0_f64]].map(|[x, z]| cross_section(&c, x, z, st.d));
                let (side, way): (f64, f64) = (js::sign(x), js::sign(end - door));
                let long: f64 = (end - door).abs();
                // 입구에서 남쪽으로 잰 거리, 바깥 선로에서의 거리, 레일 위의 높이.
                let mut earth: Vec<[f64; 3]> = vec![];
                let mut all: Vec<[f64; 3]> = vec![];
                for [from, to] in [[-2.0_f64, 40.0_f64], [40.0_f64, 80.0_f64], [80.0_f64, long + 16.0_f64]] {
                    let (p, q) = (door + way * from, door + way * to);
                    let model = track_section(&c, &kit, p.min(q), p.max(q)).model;
                    for piece in pieces(&model) {
                        let soil = [SHOULDER, RAIL_BANK].contains(&piece.draw.material);
                        for v in &piece.points {
                            let (d, off) = cross_section(&c, v.x, v.z, (p + q) / 2.0_f64);
                            let at = [(d - door) * way, (off - outer_axis(&c, d, side)) * side, v.y - c.frame(d).y];
                            if (0.0_f64..12.0_f64).contains(&at[1]) {
                                all.push(at);
                                if soil {
                                    earth.push(at);
                                }
                            }
                        }
                    }
                }
                let name = format!("{line} {dir:+}");
                // 벽의 바깥 면은 3.33 m다.
                let over: Vec<_> = earth.iter().filter(|p| (0.0_f64..long - 1.6_f64).contains(&p[0]) && p[1] > 3.35_f64).collect();
                if !over.is_empty() {
                    wrong.push(format!("{name}: 비탈의 점 {}개가 담 밖에 있음, {:.2?}", over.len(), over[0]));
                }
                if !earth.iter().any(|p| p[0] > long + 7.0_f64 && p[1] > 4.7_f64) {
                    wrong.push(format!("{name}: 담이 끝난 뒤에 비탈이 없음"));
                }
                for s in [0.4_f64, 1.5_f64, 2.9_f64, 5.4_f64, 8.0_f64, 30.0_f64, 60.0_f64, long - 4.0_f64] {
                    let near = all.iter().filter(|p| (p[0] - s).abs() < 2.2_f64 && (1.8_f64..3.6_f64).contains(&p[1]) && p[2] < 3.6_f64);
                    let [low, high] = near.fold([0.0_f64, 0.0_f64], |[low, high], p| [low.min(p[2]), high.max(p[2])]);
                    if low > -5.5_f64 || high < 3.0_f64 {
                        wrong.push(format!("{name}: 입구에서 {s:.1} m, 벽이 {low:.2}에서 {high:.2}까지"));
                    }
                }
                // 입구 옆의 벽도 열차의 자리를 비킨다.
                let close = |p: &&[f64; 3]| (-0.3_f64..6.5_f64).contains(&p[0]) && (0.4_f64..3.5_f64).contains(&p[2]);
                let least: f64 = all.iter().filter(close).map(|p| p[1]).fold(f64::INFINITY, f64::min);
                println!("{name}: 입구 옆의 벽에서 선로 가운데까지 {least:.3} m");
                if least < 1.8_f64 {
                    wrong.push(format!("{name}: 입구 옆의 벽이 선로 가운데에서 {least:.2} m"));
                }
                let (p, q) = (door.min(end), door.max(end));
                if !barriers(&c, p, q).iter().any(|r| r.style == STYLE && r.side == side) {
                    wrong.push(format!("{name}: 표에 이 벽이 없음"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}
