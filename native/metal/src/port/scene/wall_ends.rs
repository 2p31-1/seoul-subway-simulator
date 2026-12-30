//! Where the walls of the tables stop before a platform. The tables count from the platforms
//! as long as the trains need them. Some are drawn longer (`platform_reach`), and there a wall
//! beside the track would stand on the slab: at Jungnang and Samdong, which have a platform on
//! either side of all tracks, and by a hand's breadth at the halls of the EverLine.
use super::guil::guil_limits;
use super::turnout::platform_reach;
use super::wayside::cross_section;
use crate::course::{Course, Platform};
use crate::js;
use crate::material::WEB_LOOK;
use crate::seoul::noise::NoiseRun;

/// From the end of a platform to a wall, as in the tables.
const CLEAR: f64 = 6.;

/// Entrances on the line of a wall: station, and from where to where it is left open. The stair of
/// exit 3 of Wolgye comes down beside the track (stations/wolgye_exit.rs), so there is no wall from
/// its head to 6 m before its door.
const DOORS: [(&str, [[f64; 2]; 2]); 1] = [("월계", [[7138.7, -7318.5], WOLGYE_SOUTH])];
/// 거기서 표의 벽이 다시 시작되는 곳. 문의 기둥까지는 `street_wall.rs`가 잇는다.
pub(super) const WOLGYE_SOUTH: [f64; 2] = [7138.7, -7287.6];

/// From the middle of a station to the end of its platform, towards the sign of `way`.
pub(super) fn reach(c: &Course, st: &Platform, way: f64) -> f64 {
    if WEB_LOOK { st.half } else { js::max(st.half, platform_reach(c, st, way)) }
}
/// From the end of the platform to where a wall may begin. Trains of the inner pair have the
/// platforms between them and the loops, and a wall stands outside the loops. It comes up to the
/// end of the platform (부발, 사진 682). `way.rs` draws none beside it.
fn clear(st: &Platform) -> f64 {
    if st.siding.as_deref() == Some("inner") { 0. } else { CLEAR }
}
/// Side of the track and from where to where `DOORS` leaves it open.
struct Openings(Vec<(f64, [f64; 2])>);
fn openings(c: &Course) -> &[(f64, [f64; 2])] {
    let find = || {
        let mut out = vec![];
        for (name, ends) in DOORS {
            let there = c.line.code.starts_with("K1").then(|| c.stations.iter().find(|s| s.stop.name == name)).flatten();
            if let Some(st) = there {
                let [(p, x), (q, _)] = ends.map(|[x, z]| cross_section(c, x, z, st.d));
                out.push((js::sign(x), [js::min(p, q), js::max(p, q)]));
            }
        }
        Openings(out)
    };
    if WEB_LOOK { &[] } else { &c.memo.peek(find).0 }
}
/// The openings on one side that have a part between `a` and `z`. The plain retaining walls of
/// `ground_walls.rs` leave them free as well.
pub(super) fn open_between(c: &Course, [a, z]: [f64; 2], side: f64) -> impl Iterator<Item = [f64; 2]> {
    openings(c).iter().filter(move |(s, [lo, hi])| *s == side && *lo < z && *hi > a).map(|(_, open)| *open)
}
/// The runs without what stands beside a platform that is longer than the tables have it.
pub(super) fn off_platforms(c: &Course, mut runs: Vec<NoiseRun>) -> Vec<NoiseRun> {
    if WEB_LOOK {
        return runs;
    }
    for st in &c.stations {
        let [back, on] = [-1., 1.].map(|way| reach(c, st, way));
        if back <= st.half && on <= st.half {
            continue;
        }
        runs = without(runs, None, [st.d - back - clear(st), st.d + on + clear(st)]);
    }
    for (side, open) in openings(c) {
        runs = without(runs, Some(*side), *open);
    }
    // 구일의 고가는 `guil_track`이 난간까지 모두 짓고 표의 벽은 세우지 않는다.
    if let Some(guil) = guil_limits(c) {
        runs = without(runs, None, [guil.a, guil.b]);
    }
    runs
}
/// The runs on one side, or on both, without the stretch from `lo` to `hi`.
fn without(runs: Vec<NoiseRun>, side: Option<f64>, [lo, hi]: [f64; 2]) -> Vec<NoiseRun> {
    let cut = |r: NoiseRun| {
        if r.last <= lo || r.first >= hi || side.is_some_and(|s| js::truthy(r.side) && r.side != s) {
            return vec![r];
        }
        let parts = [NoiseRun { last: lo, ..r }, NoiseRun { first: hi, ..r }];
        parts.into_iter().filter(|p| p.last > p.first).collect()
    };
    runs.into_iter().flat_map(cut).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Surfaces;
    use crate::model::Model;
    use crate::scene::geometry::Batch;
    use crate::scene::guil::{RAILING, guil_axis, guil_track};
    use crate::scene::pieces::pieces;
    use crate::scene::subway_entrances::entrances;
    use crate::scene::verge::{Barrier, barrier, barriers, route_barriers, stands_at};
    use crate::scene::way::outer_axis;
    use crate::seoul::city;
    use crate::seoul::network::{Database, departure};
    use std::sync::Arc;

    /// No wall stands on a platform, and those of these stations still come up to it.
    #[test]
    fn walls_stop_before_the_platforms_that_are_drawn() {
        // Only the app has them.
        if WEB_LOOK {
            return;
        }
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let mut wrong: Vec<String> = vec![];
        // Line, station, and how many walls come up to its two ends.
        let rows: [(&str, &str, usize); 4] =
            [("Kc", "중랑", 4_usize), ("Kf", "중랑", 4_usize), ("Kh", "삼동", 2_usize), ("Kk", "강남대", 4_usize)];
        for (line, name, many) in rows {
            for dir in [1.0_f64, -1.0_f64] {
                let start = if dir > 0.0_f64 { 0 } else { data.route(line).stops.len() - 1 };
                let (plan, tracks) = departure(&data, line, start, dir, None, None);
                let c = Course::new(&plan.line, dir, &tracks);
                let runs = route_barriers(&c);
                if !c.stations.iter().any(|s| s.stop.name == name && s.siding.as_deref() != Some("inner")) {
                    wrong.push(format!("{line} {dir:+}: {name} is not looked at"));
                }
                for st in c.stations.iter().filter(|s| s.siding.as_deref() != Some("inner")) {
                    let [lo, hi] = [-1.0_f64, 1.0_f64].map(|way| st.d + way * platform_reach(&c, st, way));
                    for r in runs.iter().filter(|r| r.last > lo - 5.9_f64 && r.first < hi + 5.9_f64) {
                        wrong.push(format!("{line} {dir:+} {} {}: {:.0} to {:.0}", st.stop.name, r.style, r.first - st.d, r.last - st.d));
                    }
                    if st.stop.name == name {
                        let near = |r: &&NoiseRun| (lo - r.last).abs() < 8.0_f64 || (r.first - hi).abs() < 8.0_f64;
                        let there: Vec<&str> = runs.iter().filter(near).map(|r| r.style).collect();
                        println!("{line} {dir:+} {name}: {lo:.0} to {hi:.0}, {there:?}");
                        if there.len() != many {
                            wrong.push(format!("{line} {dir:+} {name}: {there:?} of {many}"));
                        }
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// 가운데 선로의 열차가 서는 역에서도 표의 벽은 승강장 옆에 없고, 부발의 녹색 판은 여주 쪽 승강장 끝까지 온다.
    #[test]
    fn walls_outside_the_loops_stop_at_the_platforms() {
        if WEB_LOOK {
            return;
        }
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        for dir in [1.0_f64, -1.0_f64] {
            let start = if dir > 0.0_f64 { 0 } else { data.route("Kh").stops.len() - 1 };
            let (plan, tracks) = departure(&data, "Kh", start, dir, None, None);
            let c = Course::new(&plan.line, dir, &tracks);
            let runs = route_barriers(&c);
            for st in c.stations.iter().filter(|s| s.siding.as_deref() == Some("inner")) {
                let [lo, hi] = [-1.0_f64, 1.0_f64].map(|way| st.d + way * platform_reach(&c, st, way));
                let beside: Vec<_> = runs.iter().filter(|r| r.last > lo + 0.01_f64 && r.first < hi - 0.01_f64).map(|r| (r.style, r.first - st.d, r.last - st.d)).collect();
                assert!(beside.is_empty(), "{dir:+} {}: {beside:?}", st.stop.name);
            }
            let bubal = c.stations.iter().find(|s| s.stop.name == "부발").unwrap();
            assert_eq!(bubal.siding.as_deref(), Some("inner"));
            // 세종대왕릉 쪽의 끝. 이천 쪽의 벽은 표에서 승강장보다 멀리 끝난다.
            let end: f64 = bubal.d + dir * platform_reach(&c, bubal, dir);
            let up_to = |r: &&NoiseRun| r.style == "greenBoard" && js::min((r.first - end).abs(), (r.last - end).abs()) < 0.01_f64;
            assert!(runs.iter().any(|r| up_to(&r)), "{dir:+}: 부발의 벽이 승강장 끝까지 오지 않음");
        }
    }

    /// 표의 벽은 구일의 고가에서 끊기고, 개봉 쪽에서는 고가의 끝까지 온다.
    #[test]
    fn walls_stop_at_the_viaduct_of_guil() {
        if WEB_LOOK {
            return;
        }
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        for dir in [1.0_f64, -1.0_f64] {
            let start = if dir > 0.0_f64 { 0 } else { data.route("K1").stops.len() - 1 };
            let (plan, tracks) = departure(&data, "K1", start, dir, None, None);
            let c = Course::new(&plan.line, dir, &tracks);
            let guil = guil_limits(&c).unwrap();
            let runs = route_barriers(&c);
            let on: Vec<_> = runs.iter().filter(|r| r.last > guil.a + 0.01_f64 && r.first < guil.b - 0.01_f64).map(|r| (r.style, r.first, r.last)).collect();
            assert!(on.is_empty(), "{dir:+}: {:.1}..{:.1}, {on:?}", guil.a, guil.b);
            let up_to = |r: &NoiseRun| (if dir > 0.0_f64 { r.first - guil.b } else { guil.a - r.last }).abs() < 0.01_f64;
            assert!(runs.iter().any(up_to), "{dir:+}: 개봉 쪽의 벽이 고가까지 오지 않음");
        }
    }

    /// `at`에 선로와 직각으로 서서 `from`에서 `to`까지 막는 상자들의 가장 높은 윗면(레일 위).
    fn closed(c: &Course, model: &Model, at: f64, [from, to]: [f64; 2]) -> f64 {
        let (lo, hi) = (js::min(from, to) + 0.05_f64, js::max(from, to) - 0.05_f64);
        let mut top: f64 = f64::NEG_INFINITY;
        for p in pieces(model).iter().filter(|p| p.origin.is_some()) {
            let on: Vec<(f64, f64)> = p.points.iter().map(|q| cross_section(c, q.x, q.z, at)).collect();
            let across = on.iter().map(|q| q.1).fold([f64::INFINITY, f64::NEG_INFINITY], |[a, z], x| [a.min(x), z.max(x)]);
            if on.iter().all(|q| (q.0 - at).abs() < 0.2_f64) && across[0] <= lo && across[1] >= hi {
                top = top.max(p.levels()[1] - c.frame(at).y);
            }
        }
        top
    }
    /// 구일 고가의 난간 끝과 개봉 쪽 벽 사이로 바닥이 들여다보이지 않는다.
    #[test]
    fn the_viaduct_of_guil_is_closed_up_to_the_wall() {
        if WEB_LOOK {
            return;
        }
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        for dir in [1.0_f64, -1.0_f64] {
            let start = if dir > 0.0_f64 { 0 } else { data.route("K1").stops.len() - 1 };
            let (plan, tracks) = departure(&data, "K1", start, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            let g = guil_limits(&c).unwrap();
            let (end, inward) = if dir > 0.0_f64 { (g.b, -1.0_f64) } else { (g.a, 1.0_f64) };
            let b = Batch::new(&c, &Surfaces::open(), "");
            guil_track(&b, js::min(end, end + inward * 8.0_f64), js::max(end, end + inward * 8.0_f64), &g);
            let model = b.finish();
            let mut seen: usize = 0;
            for run in barriers(&c, end - 0.1_f64, end + 0.1_f64) {
                for (i, side) in [(0.0_f64, -dir), (3.0_f64, dir)].into_iter().filter(|(_, s)| run.side == 0.0_f64 || run.side == *s) {
                    seen += 1;
                    let rail: f64 = guil_axis(&c, &g, end, i).x + side * RAILING;
                    let wall: f64 = stands_at(&c, &run, side, end).0;
                    let top: f64 = closed(&c, &model, end, [rail, wall]);
                    println!("{dir:+} {}: {rail:.2} to {wall:.2}, {top:.2} m high", run.style);
                    assert!(top > 1.0_f64, "{dir:+} {}: open from {rail:.2} to {wall:.2}, {top:.2}", run.style);
                }
            }
            assert!(seen > 0_usize, "{dir:+}: 고가의 끝에 닿는 벽이 없음");
        }
    }

    /// 바로 이어지지만 서로 다른 선에 서는 두 벽의 이음은 낮은 벽의 높이까지 막혀 있다.
    #[test]
    fn walls_on_two_lines_are_joined() {
        if WEB_LOOK {
            return;
        }
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let mut wrong: Vec<String> = vec![];
        // 노선, 이어지는 두 벽, 그런 이음의 수(온수 뒤에는 둘).
        let rows: [(&str, [&str; 2], usize); 6] = [
            ("K1", ["slopeSheets", "sand"], 1_usize),
            ("K1", ["lowSlate", "sand"], 2_usize),
            ("K1", ["stoneSlots", "sand"], 1_usize),
            ("K1S", ["blueFold", "lowGlass"], 1_usize),
            ("K4", ["ribCast", "foldPane"], 1_usize),
            ("Kb", ["clearPane", "skyGlass"], 1_usize),
        ];
        for (line, styles, many) in rows {
            for dir in [1.0_f64, -1.0_f64] {
                let start = if dir > 0.0_f64 { 0 } else { data.route(line).stops.len() - 1 };
                let (plan, tracks) = departure(&data, line, start, dir, None, None);
                let c = Arc::new(Course::new(&plan.line, dir, &tracks));
                let runs: Vec<Barrier> = barriers(&c, 0.0_f64, c.length).into_iter().filter(|r| styles.contains(&r.style)).collect();
                let mut seen: usize = 0;
                for p in &runs {
                    for q in runs.iter().filter(|q| q.style != p.style && (q.first - p.last).abs() < 0.05_f64) {
                        for side in [-1.0_f64, 1.0_f64].into_iter().filter(|s| [p, q].iter().all(|r| r.side == 0.0_f64 || r.side == *s)) {
                            seen += 1;
                            let at: f64 = p.last;
                            let [[from, low], [to, high]] = [p, q].map(|r| {
                                let (x, [_, top]) = stands_at(&c, r, side, at);
                                [x, top]
                            });
                            let b = Batch::new(&c, &Surfaces::open(), "");
                            for run in [Barrier { a: at - 3.0_f64, ..*p }, Barrier { z: at + 3.0_f64, ..*q }] {
                                barrier(&b, &run, side, &|d| outer_axis(&c, d, side), None);
                            }
                            let (need, top) = (js::min(low, high) - 0.05_f64, closed(&c, &b.finish(), at, [from, to]));
                            let st = c.nearest(at);
                            println!("{line} {dir:+} {} {:+.0}: {from:.2} to {to:.2}, {top:.2} of {need:.2}", st.stop.name, at - st.d);
                            if top < need {
                                wrong.push(format!("{line} {dir:+} {} {:+.0} {styles:?}: {from:.2} to {to:.2} open above {top:.2}", st.stop.name, at - st.d));
                            }
                        }
                    }
                }
                if seen < many {
                    wrong.push(format!("{line} {dir:+} {styles:?}: {seen} of {many} joins"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// The wall at Wolgye leaves the doorway of exit 3 open and goes on at either side of it.
    #[test]
    fn walls_leave_the_doors_beside_the_track_open() {
        if WEB_LOOK {
            return;
        }
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let mut wrong: Vec<String> = vec![];
        for line in ["K1", "K1S"] {
            for dir in [1.0_f64, -1.0_f64] {
                let start = if dir > 0.0_f64 { 0 } else { data.route(line).stops.len() - 1 };
                let (plan, tracks) = departure(&data, line, start, dir, None, None);
                let c = Course::new(&plan.line, dir, &tracks);
                for (name, ends) in DOORS {
                    let st = c.stations.iter().find(|s| s.stop.name == name).unwrap();
                    let door = entrances().find(|e| e.station == name && e.exit == "3").unwrap();
                    let (at, x) = cross_section(&c, door.x, door.z, st.d);
                    let side: f64 = js::sign(x);
                    // The whole stair, which is 23.5 m long, and the way out of its door.
                    let open = ends.map(|[x, z]| cross_section(&c, x, z, st.d).0);
                    let (lo, hi) = (js::min(open[0], open[1]), js::max(open[0], open[1]));
                    assert!(hi - lo > 28.0_f64 && (lo + 3.0_f64..hi - 3.0_f64).contains(&at), "{name}: {lo:.1}..{hi:.1}, door {at:.1}");
                    let runs = barriers(&c, lo - 12.0_f64, hi + 12.0_f64);
                    let beside: Vec<_> = runs.iter().filter(|r| r.side == side).collect();
                    println!("{line} {dir:+} {name}: door {:.1} m on, {x:.2}; open {lo:.1}..{hi:.1}; {} walls", at - st.d, beside.len());
                    // Nor does a plain retaining wall take the place of the other.
                    for (a, z) in crate::scene::ground_walls::pieces(&c, lo - 12.0_f64, hi + 12.0_f64, 0, side) {
                        if z > lo + 0.01_f64 && a < hi - 0.01_f64 {
                            wrong.push(format!("{line} {dir:+} {name}: a retaining wall in the way, {:.1} to {:.1} m", a - at, z - at));
                        }
                    }
                    if beside.is_empty() {
                        wrong.push(format!("{line} {dir:+} {name}: no wall beside the opening"));
                    }
                    for r in beside {
                        for d in js::upto(r.a, r.z, 0.25_f64) {
                            let off: f64 = stands_at(&c, r, side, d).0 - x;
                            if d > lo + 0.3_f64 && d < hi - 0.3_f64 && off.abs() < door.width / 2.0_f64 + 0.3_f64 {
                                wrong.push(format!("{line} {dir:+} {name}: {} in the way, {:.1} m, {off:.1}", r.style, d - at));
                            }
                        }
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}
