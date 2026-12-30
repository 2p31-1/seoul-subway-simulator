//! Tracks, levels and platforms of whole lines.
use crate::{DB, NETWORK, all_runs, board, line, start, stop};
use rayon::prelude::*;
use seoul_port::course::{Course, Platform};
use seoul_port::scene::exterior::exterior;
use seoul_port::scene::turnout::{HEAD_WIDTH, rail_centre, switch_geometry};
use seoul_port::scene::verge::barriers;
use seoul_port::scene::way::gap_at;
use seoul_port::scene::yongsan_flyover::junction;
use seoul_port::scene::yongsan_tracks::{Junction, YongsanPoint, yongsan_tracks, yongsan_train_path};
use seoul_port::seoul::guro_profile::guro_local;
use seoul_port::seoul::network::departure;
use seoul_port::seoul::service::{Booking, Run};
use seoul_port::seoul::track_spacing::{shared_route, spacing};
use seoul_port::simulation::{Mode, Phase};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

fn near(a: f64, b: f64, tolerance: f64, what: &str) {
    assert!((a - b).abs() < tolerance, "{what}: {a} vs {b}");
}
fn upto(end: f64, step: f64) -> impl Iterator<Item = f64> {
    (0..).map(move |i| f64::from(i) * step).take_while(move |d| *d <= end)
}
fn at<'a>(c: &'a Course, name: &str) -> &'a Platform {
    c.stations.iter().find(|p| p.stop.name == name).unwrap_or_else(|| panic!("{} {name}", c.line.code))
}

#[test]
fn the_network_has_its_lines_stations_and_trains() {
    let mut first = BTreeSet::new();
    for line in NETWORK.iter() {
        assert_eq!(line.train.gauge, 1.435);
        assert!(line.train.doors.len() >= 2 && line.home < line.stops.len(), "{}", line.code);
        if line.code.starts_with("K1") {
            first.extend(line.stops.iter().map(|s| s.name.as_str()));
        }
    }
    assert_eq!(first.len(), 102);
    for name in ["연천", "청산", "인천", "수원", "천안", "탕정", "신창", "광명", "서동탄"] {
        assert!(first.contains(name), "{name}");
    }
}

/// Every line in both directions, from end to end without a hand on it.
#[test]
fn passenger_trains_reach_the_end_of_every_line() {
    NETWORK.par_iter().for_each(|line| {
        [1., -1.].map(|dir| run(&line.code, dir));
    });
}
fn run(key: &str, dir: f64) {
    let count = line(key).stops.len();
    let origin = if key == "K2" { 21 } else if dir == 1. { 0 } else { count - 1 };
    let mut s = board(key, origin, dir, None, Mode::Ride);
    let c = s.course.clone();
    let steepest = if key == "Kb" { 0.055 } else if matches!(key.as_bytes()[1], b'1' | b'4' | b'c'..=b'i' | b'o') { 0.03 } else { 0.035 };
    // From the bridges at Wangsimni down under the stream. docs/rail-map.md
    let dive = ["왕십리", "서울숲"].map(|n| c.stations.iter().find(|p| key == "Kd" && p.stop.name == n).map_or(f64::NAN, |p| p.d));
    for d in upto(c.length, 2.) {
        let most = if d >= dive[0].min(dive[1]) && d <= dive[0].max(dive[1]) { 0.035 } else { steepest };
        assert!(c.grade(d).abs() <= most, "{key} {dir} {d}");
    }
    for zones in c.track.zones.windows(2) {
        let ([a, inside, _], [b, next, _]) = (zones[0], zones[1]);
        assert!(b > a && inside != next, "{key} {dir} {b}");
        let near = c.nearest(b);
        assert!((near.d - b).abs() > near.half, "{key} {dir} {}", near.stop.name);
    }
    for p in &c.stations {
        near(c.chainage(p.d), p.stop.d, 0.01, &p.stop.name);
        let f = c.frame(p.d);
        assert!((f.x - p.stop.x).hypot(f.z - p.stop.y) < 180. && f.y.is_finite(), "{key} {}", p.stop.name);
        assert!(p.index == 0 || p.d - c.stations[p.index - 1].d > 250., "{key} {}", p.stop.name);
    }
    let names: Vec<_> = s.calls.iter().map(|i| c.stations[*i].stop.name.as_str()).collect();
    match key {
        "K2" => assert_eq!(names.last(), Some(&"강남")),
        "K6" => {
            let part = if dir == 1. { &names[..7] } else { &names[names.len() - 7..] };
            assert_eq!(part, ["응암", "역촌", "불광", "독바위", "연신내", "구산", "응암"]);
        }
        "K9X" => assert_eq!(names.len(), 16),
        _ => {}
    }
    // Line 2 has come to its end when it begins the next lap.
    let mut round = false;
    while s.elapsed < 24000. && s.phase != Phase::End && !round {
        let position = s.position;
        s.step(1.);
        assert_eq!(s.doors * s.speed, 0.);
        round = s.position < position - 1000.;
    }
    assert_eq!(round, key == "K2", "{key} {dir}");
    if !round && s.phase != Phase::End {
        // 끝까지 가지 못한 열차가 어디에서 무엇에 막혔는지 적는다.
        let (now, next) = (s.position, s.target_platform());
        println!("{key} {dir}: {:?} {:.1} m, {} {:+.1} m, {:.2} m/s, 단 {}", s.phase, now, next.stop.name, now - next.d, s.speed, s.notch);
        for d in (-4..=10).map(|k| now + f64::from(k) * 10.) {
            println!("  {:+.0} m: 제한 {:.0}, 권고 {:.0}, 굽이 {:.5}, 비탈 {:.4}", d - now, c.limit(d), c.suggested(d), c.curvature(d), c.grade(d));
        }
    }
    assert!(round || s.phase == Phase::End, "{key} {dir} {}", s.current_platform().stop.name);
    assert_eq!(s.results.len(), s.calls.len() - 1);
    assert!(s.results.iter().all(|r| !r.corrected && r.error.abs() < 0.15), "{key} {dir}");
}

/// 검암의 독정 쪽에서 인천2호선은 공항철도의 위를 건넌다. 공항철도에서 가장 높은 것은 급전선을 드는 틀이다.
#[test]
fn incheon_two_clears_the_airport_line_at_geomam() {
    // 레일 윗면에서 고가 바닥판의 아랫면까지와, 공항철도의 레일에서 그 틀의 꼭대기까지.
    const DECK: f64 = 1.56;
    const FRAME: f64 = 8.25;
    let course = |key: &str, dir: f64| {
        let origin = if dir == 1. { 0 } else { line(key).stops.len() - 1 };
        let (plan, tracks) = departure(&DB, key, origin, dir, None, None);
        Course::new(&plan.line, dir, &tracks)
    };
    for way in [1., -1.] {
        let high = course("Kb", way);
        let st = at(&high, "검암").clone();
        near(st.ground.unwrap() - st.platform_depth.unwrap(), high.frame(st.d).y, 0.001, "검암");
        near(high.frame(st.d).y, 23.5, 0.001, "검암");
        for end in [-1., 1.] {
            near(high.frame(st.d + end * high.half_train).y, 23.5, 0.001, "검암의 승강장");
        }
        // 올린 만큼 앞뒤의 비탈이 급해지지 않는다. 굴에서 나오는 비탈은 여기 들지 않는다.
        for d in upto(500. + 881., 1.).map(|u| st.d + way * (u - 500.)) {
            assert!(high.grade(d).abs() < 0.025, "{way} {:+.0} m {}", d - st.d, high.grade(d));
        }
        for dir in [1., -1.] {
            let low = course("Ke", dir);
            let from = at(&low, "검암").d;
            let mut best = (f64::INFINITY, 0.);
            for f in upto(140., 1.).map(|u| high.frame(st.d - way * u)) {
                for g in upto(250., 1.).map(|u| low.frame(from - dir * u)) {
                    let away = (f.x - g.x).hypot(f.z - g.z);
                    if away < best.0 {
                        best = (away, f.y - g.y);
                    }
                }
            }
            assert!(best.0 < 1.5, "{way} {dir}: 만나지 않음 {best:?}");
            assert!(best.1 - DECK > FRAME, "{way} {dir}: 레일의 차 {:.2} m", best.1);
        }
    }
}

#[test]
fn single_track_in_the_north_is_the_same_in_either_direction() {
    let c = start("K1", 1., None, Mode::Drive).course;
    assert_eq!(((2. * rail_centre(c.line.train.gauge) - HEAD_WIDTH) * 1000.).round(), 1435.);
    let sections = c.track.sections.as_ref().unwrap();
    assert!(sections.iter().any(|s| s.metres > 4.3) && sections.iter().all(|s| (4. ..=5.4).contains(&s.metres)));
    for key in ["K1", "K1S"] {
        for dir in [1., -1.] {
            // From stop 0, so that the inbound trip has the section before it.
            let (plan, tracks) = departure(&DB, key, 0, dir, None, None);
            let c = Course::new(&plan.line, dir, &tracks);
            let single: Vec<_> = c.track.sections.as_ref().unwrap().iter().filter_map(|s| s.single).collect();
            assert_eq!(single.len(), 4);
            for [a, b] in single {
                let middle = (a + b) / 2.;
                assert!(b > a && shared_route(&c, middle, 0.));
                assert_eq!(gap_at(&c, middle), 0.);
                for (p, sign) in [(a, -1.), (b, 1.)] {
                    let axis = |d: f64| gap_at(&c, d);
                    let switch = switch_geometry(p, p + sign * 122., &axis, c.line.train.gauge);
                    near(axis(switch.toe), 0.069, 0.001, "toe");
                    near(axis(switch.crossing), 1.502, 0.001, "crossing");
                    assert!((switch.crossing - switch.toe) * sign > 15.);
                }
            }
            let (a, b) = (at(&c, "연천").d, at(&c, "전곡").d);
            let field = (a + b) / 2.;
            assert!(c.frame(field).y > 77. && c.grade(field).abs() < 0.03);
            let wall = |u: f64| {
                let d = a + (b - a) * u;
                barriers(&c, d - 2., d + 2.)
            };
            assert_eq!(wall(0.15)[0].style, "concrete");
            assert_eq!(wall(0.05)[0].side, -dir);
        }
    }
}

#[test]
fn the_outside_camera_clears_the_columns_of_a_tunnel_and_works_on_single_track() {
    for (key, d) in [("Kn", 300.), ("K1", 4300.)] {
        let c = start(key, 1., None, Mode::Drive).course;
        for side in [-1., 1.] {
            let lens = exterior(&c, d, 0., side, 0., 0.);
            assert!(lens.x * side > 1.);
            assert!(key != "Kn" || lens.x.abs() < gap_at(&c, d) / 2. - 0.45);
        }
    }
}

#[test]
fn line_1_raises_the_outer_rail_and_keeps_its_published_curve() {
    for dir in [1., -1.] {
        let (plan, tracks) = departure(&DB, "K1", 0, dir, None, None);
        let c = Course::new(&plan.line, dir, &tracks);
        let height = |d: f64| (c.line.train.gauge + 0.067) * c.frame(d).roll.sin();
        for d in upto(c.length - 29., 2.) {
            let d = d + 14.;
            // 두 선로의 높이가 같은 곳에서는 상행의 레일도 기준 선형의 캔트로 놓인다. 두 선로가 벌어지는 직선에서는 상행의
            // 방위각이 그 선형과 조금 다르므로, 기준 선형의 굽이와 견준다. 높이가 다르면 상행의 레일은 제 굽이대로
            // 기우므로 레일이 놓인 자리에서 잰 방위각과 견준다.
            let laid = |d: f64| {
                let (p, q) = (c.frame(d - 6.), c.frame(d + 6.));
                (p.x - q.x).atan2(p.z - q.z)
            };
            let turn = if c.beside(d) == 0. {
                let yaw = |d: f64| c.track.lane.as_ref().map_or_else(|| c.frame(d).yaw, |lane| lane.course.frame(lane.reference(d)).yaw);
                yaw(d + 14.) - yaw(d - 14.)
            } else {
                let turn = laid(d + 14.) - laid(d - 14.);
                turn.sin().atan2(turn.cos())
            };
            assert!(turn * height(d) >= -1e-9, "{dir} {d}: {turn:.5} {:.4}", height(d));
        }
        // The bend at Gwanghwamun has a radius of 140 m.
        let (a, b) = (at(&c, "종각").d, at(&c, "시청").d);
        let along = || upto((b - a).abs(), 2.).map(|d| a.min(b) + d);
        let sharpest = along().max_by(|x, y| (c.curvature(*x) * dir).total_cmp(&(c.curvature(*y) * dir))).unwrap();
        let radius = 1. / (c.curvature(sharpest) * dir);
        assert!((134. ..=146.).contains(&radius), "{radius}");
        assert!(height(sharpest) * dir > 0.1);
        // 두 방향의 측량 선형을 구간 전체에서 잰 가운데 값이다. 여기서는 한 점을 재므로 지도의 점만큼 어긋난다.
        for (from, to, metres) in [("오류동", "온수", 12.84), ("부천", "중동", 12.96)] {
            // 지도의 간격은 자리마다 달라, 승강장을 벗어난 구간에서 간격이 가운데 값인 자리를 잰다.
            let (a, b) = (at(&c, from).d, at(&c, to).d);
            let mut places: Vec<f64> = upto((b - a).abs() - 600., 10.).map(|u| a.min(b) + 300. + u).collect();
            places.sort_by(|x, y| gap_at(&c, *x).total_cmp(&gap_at(&c, *y)));
            let d = places[places.len() / 2];
            near(gap_at(&c, d), metres, 0.1, from);
            // 완행과 급행은 저마다 8.3 m의 절반만큼 떨어진다. 간격을 지도에서 재므로 위와 같은 폭으로 견준다.
            near(gap_at(&c, d) - spacing(&c, d), 8.3, 0.1, from);
        }
    }
}

fn booked(runs: &[Arc<Run>], run: &Arc<Run>) -> Booking {
    Booking { run: run.clone(), runs: Arc::new(runs.to_vec()), day: 0., at: 0 }
}
fn weekday() -> Vec<Arc<Run>> {
    all_runs("K1", 0.).into_iter().map(Arc::new).collect()
}
struct Guro {
    platform: String,
    side: f64,
    /// Guil, where this train passes it.
    guil: Option<Guil>,
    /// 실제로 달리는 자리. 상행은 줄기의 한 갈래일 수 있어 선로 자료의 높이는 제 것이 아니다.
    course: Course,
    d: f64,
    way: f64,
}
struct Guil {
    platform: String,
    side: f64,
    siding: String,
    d: f64,
}
impl Guro {
    /// Rail level at a distance beyond Guro.
    fn along(&self, u: f64) -> f64 {
        self.course.frame(self.d + self.way * u).y
    }
    /// The level where this train is abreast of `other` at a distance beyond Guro.
    fn abreast(&self, other: &Self, u: f64) -> f64 {
        let p = other.course.frame(other.d + other.way * u);
        let d = (0..12).fold(self.d + self.way * u, |d, _| {
            let q = self.course.frame(d);
            d + (p.x - q.x) * q.dx + (p.z - q.z) * q.dz
        });
        self.course.frame(d).y
    }
}
/// Both tracks of a train that is booked on them.
fn guro(runs: &[Arc<Run>], key: &str, type_: &str) -> [Guro; 2] {
    // A train that begins or ends here has a platform of its own.
    let ends = |r: &Run| [r.calls.first(), r.calls.last()].into_iter().flatten().any(|c| c.station as usize == stop(key, "구로"));
    let through = |r: &&Arc<Run>| type_.contains('·') || key == "K1G" || !ends(r);
    let run = runs.iter().filter(through).find(|r| r.type_ == type_ && r.key == key).unwrap_or_else(|| panic!("{key} {type_}"));
    let (plan, tracks) = departure(&DB, key, run.calls[0].station as usize, run.dir, Some(&booked(runs, run)), None);
    let train = &plan.line.train;
    let half = train.count * train.length / 2.;
    [0, 1].map(|index| {
        let track = tracks[key][index].clone();
        let find = |name: &str| track.stops.iter().find(|s| plan.line.stops[s.i].name == name);
        let way = if index == 1 { -1. } else { 1. };
        let course = Course::new(&plan.line, way, &tracks);
        let height = |d: f64| course.frame(d).y;
        let (station, guil) = (find("구로").unwrap(), find("구일"));
        near(height(station.d), 21.9, 0.001, key);
        for s in [Some(station), guil].into_iter().flatten() {
            // 역의 깊이는 기준 선로인 하행 완행의 것이다. 구일에서는 그 선로만 위층에 있다.
            let deck = if plan.line.stops[s.i].name == "구일" { 26.3 } else { height(s.d) };
            near(s.ground.unwrap() - s.platform_depth.unwrap(), deck, 0.001, key);
            for sign in [1., -1.] {
                near(height(s.d + sign * half), height(s.d), 0.001, key);
            }
        }
        // Every ramp, including the return to the common level.
        let far = find(if guil.is_some() { "개봉" } else { "가산디지털단지" }).unwrap().d;
        let near_end = find("신도림").unwrap().d;
        let part = near_end.min(far)..=near_end.max(far);
        let points: Vec<_> = track.profile.iter().filter(|p| part.contains(&p[0])).collect();
        for p in points.windows(2) {
            let ([a, y, r], [b, z, s]) = (*p[0], *p[1]);
            let run = b - a - r - s;
            assert!(run > 0. && (z - y).abs() < 0.03 * (run - f64::min(70., 0.145 * run)), "{key} {type_} {a}");
        }
        Guro {
            platform: station.platform.clone().unwrap_or_default(),
            side: station.side,
            guil: guil.map(|g| Guil {
                platform: g.platform.clone().unwrap(),
                side: g.side,
                siding: g.siding.clone().unwrap_or_default(),
                d: g.d,
            }),
            d: station.d,
            way,
            course,
        }
    })
}

#[test]
fn only_the_westbound_local_runs_on_the_upper_deck_of_guil() {
    let runs = weekday();
    for type_ in ["일반", "경원 급행", "급행", "일반·급행선"] {
        let inner = type_ == "급행" || type_ == "일반·급행선";
        let tracks = guro(&runs, "K1", type_);
        assert_eq!(tracks.each_ref().map(|t| t.platform.as_str()), if inner { ["8", "6"] } else { ["4", "2"] });
        for (i, t) in tracks.iter().enumerate() {
            let guil = t.guil.as_ref().unwrap();
            assert_eq!(guil.platform, if inner { ["3", "2"] } else { ["4", "1"] }[i]);
            assert_eq!(guil.side, if inner { 1. } else { -1. });
            assert_eq!(guil.siding, if inner { "bypass" } else { "through" });
            near(t.along(420.), 17.5, 0.001, type_);
            near(t.along(620.), 17.5, 0.001, type_);
            let level = if !inner && i == 0 { 26.3 } else { 17.5 };
            near(t.along(1100.), level, 0.001, type_);
            near(t.course.frame(guil.d).y, level, 0.001, type_);
        }
    }
}

#[test]
fn the_flyovers_of_the_gyeongbu_line_clear_the_gyeongin_tracks() {
    let runs = weekday();
    let [local, reverse] = guro(&runs, "K1", "일반");
    for (key, type_) in [("K1S", "일반"), ("K1D", "일반"), ("K1S", "급행"), ("K1S", "경원 급행")] {
        let tracks = guro(&runs, key, type_);
        assert_eq!(tracks.each_ref().map(|t| t.platform.as_str()), ["3", "1"]);
        for t in &tracks {
            for u in [385., 420., 470., 500.] {
                near(t.along(u) - local.along(u), 8.8, 0.001, key);
                near(t.along(u) - reverse.along(u), 8.8, 0.001, key);
            }
        }
    }
    let (shuttle, main) = (guro(&runs, "K1G", "일반"), guro(&runs, "K1S", "일반"));
    assert_eq!(shuttle.each_ref().map(|t| t.platform.as_str()), ["9", "5"]);
    near(shuttle[1].along(350.), 26.3, 0.001, "K1G");
    near(shuttle[0].along(447.), 20.5, 0.001, "K1G");
    for u in [0., 120., 350.] {
        // 셔틀은 한 지도에서 완행 옆을 달려 구로에서 잰 길이가 서로 다르다. 나란한 자리의 높이를 지도의 허용값으로 견준다.
        near(shuttle[0].along(1353. + u), main[0].abreast(&shuttle[0], 1353. + u), 0.05, "K1G");
        near(shuttle[1].along(1262. + u), main[1].abreast(&shuttle[1], 1262. + u), 0.05, "K1G");
    }
    near(main[0].along(810.) - shuttle[1].along(731.), 8.8, 0.001, "K1G");
    for t in guro(&runs, "K1S", "서울 급행") {
        near(shuttle[0].along(780.) - t.along(805.), 8.8, 0.001, "K1G");
        assert!(main[0].along(970.) - t.along(885.) > 8.8);
    }
    // The short working to Yongsan has the same faces on every route.
    for key in ["K1", "K1S", "K1D"] {
        let tracks = guro(&runs, key, "일반·급행선");
        assert_eq!(tracks.each_ref().map(|t| (t.platform.as_str(), t.side)), [("8", -1.), ("6", 1.)]);
        for t in &tracks {
            near(t.along(400.), 17.5, 0.001, key);
        }
    }
}

#[test]
fn locals_that_turn_at_guro_use_the_middle_roads_to_the_crossovers_beyond_gaebong() {
    let runs = weekday();
    let here = stop("K1", "구로") as f64;
    for dir in [1., -1.] {
        let ends = |r: &&Arc<Run>| if dir == 1. { r.calls[0].station } else { r.calls.last().unwrap().station } == here;
        let run = runs.iter().filter(|r| r.key == "K1" && r.type_ == "일반" && r.dir == dir).find(ends).unwrap();
        let (plan, tracks) =
            departure(&DB, "K1", run.calls[0].station as usize, dir, Some(&booked(&runs, run)), None);
        let track = &tracks["K1"][usize::from(dir != 1.)];
        let find = |name: &str| track.stops.iter().find(|s| plan.line.stops[s.i].name == name).unwrap();
        let (guil, gaebong) = (find("구일"), find("개봉"));
        let own = Course::new(&plan.line, dir, &tracks);
        near(own.frame(guil.d).y, 17.5, 0.001, "구일");
        assert_eq!(guil.side, 1.);
        assert_eq!(guil.platform.as_deref(), Some(if dir == 1. { "3" } else { "2" }));
        assert_eq!(gaebong.platform, guil.platform);
        assert_eq!(gaebong.side, -1.);
        assert_eq!(find("오류동").siding.as_deref(), Some("outer"));
        assert!(track.path.windows(2).all(|p| p[1][2] > p[0][2]));
        // 개봉 너머의 건넘선에서 가운데 선로를 떠나 여느 완행의 선로에 붙는다.
        let (plan, usual) = departure(&DB, "K1", if dir == 1. { 0 } else { 64 }, dir, None, None);
        let usual = Course::new(&plan.line, dir, &usual);
        let from = at(&own, "개봉").d;
        let apart = |u: f64| {
            let p = own.frame(from + dir * u);
            let near = upto(3000., 1.).map(|e| usual.frame(at(&usual, "개봉").d + dir * (e - 500.)));
            near.map(|q| (p.x - q.x).hypot(p.z - q.z)).fold(f64::INFINITY, f64::min)
        };
        assert!(apart(0.) > 3., "{dir}: {}", apart(0.));
        let joined = upto(1600., 10.).find(|u| apart(*u) < 0.6);
        assert!(joined.is_some_and(|u| (850. ..1050.).contains(&u)), "{dir}: {joined:?}");
    }
}

#[test]
fn gyeongin_stations_have_one_level_for_both_directions() {
    let runs = weekday();
    for kind in ["free", "급행", "구로 착발"] {
        let mut common = BTreeMap::new();
        for dir in [1., -1.] {
            let suits = |r: &&Arc<Run>| match kind {
                "구로 착발" => guro_local(Some(&booked(&runs, r))),
                kind => r.type_ == kind,
            };
            let run = runs.iter().filter(|r| r.key == "K1" && r.dir == dir).find(suits);
            assert_eq!(run.is_none(), kind == "free");
            let booking = run.map(|r| booked(&runs, r));
            let origin = run.map_or(if dir == 1. { 0 } else { 64 }, |r| r.calls[0].station as usize);
            let (plan, tracks) = departure(&DB, "K1", origin, dir, booking.as_ref(), None);
            let c = Course::new(&plan.line, dir, &tracks);
            let level = |d: f64| c.frame(d).y;
            let [guil, gaebong, incheon] = ["구일", "개봉", "인천"].map(|n| at(&c, n).d);
            let deck = if kind == "free" && dir == 1. { 26.3 } else { 17.5 };
            // 두 방향의 구일은 저마다 제 선로로 잰 자리라, 개봉으로 오르는 비탈이 시작하는 곳이 조금 다르다.
            near(level(guil + dir * 490.), deck, 0.1, kind);
            for (d, y) in [
                (guil, deck),
                (gaebong, 17.8),
                (at(&c, "백운").d, 34.2),
                (incheon, 9.2),
            ] {
                near(level(d), y, 0.001, kind);
            }
            for p in c.stations.iter().filter(|p| dir * (p.d - gaebong) >= 0.) {
                let rail = level(p.d);
                assert_eq!(p.elevation_source.as_deref(), Some("model"));
                assert_eq!(p.rail_z, None);
                near(p.ground.unwrap() - p.platform_depth.unwrap(), rail, 0.001, &p.stop.name);
                for end in [-1., 1.] {
                    near(level(p.d + end * c.half_train), rail, 0.001, &p.stop.name);
                }
                near(rail, *common.entry(p.stop.code.clone()).or_insert(rail), 0.001, &p.stop.name);
            }
            assert_eq!(common.len(), 19);
            for d in upto((incheon - guil).abs(), 0.5).map(|u| guil + dir * u) {
                assert!(c.grade(d).abs() <= 0.03, "{kind} {dir} {d}");
                assert!(dir * (d - gaebong) < 0. || level(d) - c.surface_level(d) < 5., "{kind} {dir} {d}");
            }
        }
    }
}

#[test]
fn booked_gyeongin_trains_use_the_faces_of_their_roads() {
    let twins = [
        "개봉", "오류동", "온수", "역곡", "소사", "부천", "중동", "송내", "부개", "부평", "백운", "동암", "간석", "주안",
        "도화", "제물포", "도원", "동인천",
    ];
    let express = ["개봉", "역곡", "부천", "송내", "부평", "동암", "주안", "제물포", "동인천"];
    let name = |i: f64| line("K1").stops[i as usize].name.as_str();
    for day in [0., 1.] {
        let runs: Vec<_> = all_runs("K1", day).into_iter().map(Arc::new).collect();
        let mut patterns = vec![("급행", "용산", "동인천"), ("일반", "구로", "인천"), ("일반", "동두천", "인천")];
        if day == 0. {
            patterns.push(("경원 급행", "동두천", "인천"));
        }
        for (type_, from, to) in patterns {
            for dir in [1., -1.] {
                let (first, last) = if dir == 1. { (from, to) } else { (to, from) };
                let suits = |r: &&Arc<Run>| {
                    (r.key.as_str(), r.type_.as_str(), r.dir) == ("K1", type_, dir)
                        && name(r.calls[0].station) == first
                        && name(r.calls.last().unwrap().station) == last
                };
                let run = runs.iter().find(suits).unwrap_or_else(|| panic!("{day} {type_} {from} {to} {dir}"));
                let booking = Booking { run: run.clone(), runs: Arc::new(vec![run.clone()]), day, at: 0 };
                let (_, tracks) = departure(&DB, "K1", run.calls[0].station as usize, dir, Some(&booking), None);
                let track = &tracks["K1"][usize::from(dir != 1.)];
                let times = &track.service.as_ref().unwrap().times;
                let of = |i: usize| name(i as f64);
                let stops: Vec<_> =
                    track.stops.iter().filter(|s| twins.contains(&of(s.i)) && times.contains_key(&s.i)).collect();
                let mut expected = if type_ == "급행" { express.to_vec() } else { twins.to_vec() };
                if dir != 1. {
                    expected.reverse();
                }
                assert_eq!(stops.iter().map(|s| of(s.i)).collect::<Vec<_>>(), expected);
                if to == "인천" {
                    let end = track.stops.iter().find(|s| of(s.i) == "인천").unwrap();
                    let face = (end.layout.as_deref(), end.platform.as_deref(), end.side, end.parallel);
                    assert_eq!(face, (Some("island"), Some(if dir == 1. { "1" } else { "2" }), 1., false));
                }
                for s in stops {
                    let inner = type_ == "급행" || from == "구로" && of(s.i) == "개봉";
                    let platform = match (dir == 1., inner) {
                        (true, true) => "3",
                        (true, false) => "4",
                        (false, true) => "2",
                        (false, false) => "1",
                    };
                    let face = (s.layout.as_deref(), s.platform.as_deref(), s.side);
                    assert_eq!(face, (Some("twin"), Some(platform), if inner { -1. } else { 1. }), "{}", of(s.i));
                }
            }
        }
    }
}

#[test]
fn the_roads_through_yongsan_are_those_the_trains_run_on() {
    let distance = |p: YongsanPoint, x: f64, z: f64| (p.x - x).hypot(p.z - z);
    let course = |key: &str, dir| start(key, dir, None, Mode::Drive).course;
    for dir in [1., -1.] {
        for key in ["K1", "Kc"] {
            let c = course(key, dir);
            let hub = yongsan_tracks(&c).unwrap();
            let of = |hub: &Junction| match (key, dir > 0.) {
                ("K1", true) => hub.one_down.clone(),
                ("K1", false) => hub.one_up.clone(),
                (_, true) => hub.down.clone(),
                _ => hub.up.clone(),
            };
            // 지도의 선로와, 모형이 실제로 그리는 선로.
            let (road, drawn_road) = (of(&hub), of(&junction(&c).unwrap()));
            assert!(hub.from < hub.yongsan && hub.yongsan < hub.to);
            let off = |p: &YongsanPoint| {
                let q = c.frame(hub.yongsan + dir * p.s);
                (distance(*p, q.x, q.z), p.y - q.y)
            };
            let far: Vec<_> = road.points().iter().filter(|p| off(p).0 >= 0.3 || off(p).1.abs() >= 0.005).collect();
            if let (Some(a), Some(z)) = (far.first(), far.last()) {
                let most = far.iter().map(|p| off(p).0).fold(0., f64::max);
                let high = far.iter().map(|p| off(p).1.abs()).fold(0., f64::max);
                println!("{key} {dir}: {} of {} points from {:.0} to {:.0}, {most:.2} m aside and {high:.3} m in height", far.len(), road.points().len(), a.s, z.s);
            }
            // 남영 쪽에서는 구내 모형의 끝(-1250 m)까지만 모형이 선로를 놓고, 그 북쪽은 줄기가 남영의 자리에 맞춰 놓는다.
            let drawn = |p: &&YongsanPoint| key != "K1" || p.s >= -1250.;
            // 상행이 차선이면 거리는 기준 선로의 것이라 점의 호 길이와 몇 m 다르다. 점 옆의 자리를 찾는다.
            let beside = |p: &YongsanPoint| {
                let d = (0..4).fold(hub.yongsan + dir * p.s, |d, _| {
                    let q = c.frame(d);
                    d + (p.x - q.x) * q.dx + (p.z - q.z) * q.dz
                });
                (d, c.frame(d))
            };
            // OSM의 1호선 상행은 용산 승강장 옆에서 하행과 비스듬하다. 모형의 승강장은 곧아서, 그 앞 200 m부터는
            // 지도의 자리가 아니라 모형이 그리는 자리만 본다.
            let on_the_map = |p: &&YongsanPoint| (key, dir) != ("K1", -1.) || p.s < -200.;
            for p in road.points().iter().filter(drawn).filter(on_the_map) {
                let (d, q) = beside(p);
                let (off, over) = (distance(*p, q.x, q.z), q.y - p.y);
                assert!(off < 0.3 && over.abs() < 0.005, "{key} {}: {off:.3} {over:.3}", p.s);
                assert!(c.grade(d).abs() <= 0.03 && (p.dx * q.dx + p.dz * q.dz) * dir > 0.999, "{key} {}", p.s);
            }
            for p in drawn_road.points().iter().filter(drawn).filter(|_| c.line.shared) {
                let q = beside(p).1;
                let off = distance(*p, q.x, q.z);
                assert!(off < 0.05, "{key} {dir} {}: 그려진 선로에서 {off:.3}", p.s);
            }
            if key == "Kc" {
                let mouth = |s: f64| c.tunnel(hub.yongsan + dir * (road.start + s));
                assert!(mouth(-10.) && !mouth(10.));
                for p in hub.down.points().iter().filter(|p| (-845. ..=-782.).contains(&p.s)) {
                    let q = hub.up.point(p.s + 5.);
                    let gap = (q.z - p.z) * p.dx - (q.x - p.x) * p.dz;
                    assert!(gap > 3.86 && gap < 4.4, "{gap}");
                }
            }
        }
    }
    let hub = yongsan_tracks(&course("K1", 1.)).unwrap();
    // The surveyed ends of the bridges, and the height above Line 1.
    for (road, [x, z], [u, v]) in [
        (&hub.down, [-786.8, 3462.6], [-791.4, 3679.2]),
        (&hub.up, [-790.9, 3464.3], [-795.5, 3678.]),
        (&hub.ktx, [-747.7, 3548.3], [-769., 3655.2]),
        (&hub.spur, [-753.4, 3554.2], [-774.3, 3659.3]),
    ] {
        assert!(distance(road.point(road.bridge_start), x, z) < 0.7);
        assert!(distance(road.point(road.bridge_end), u, v) < 0.7);
        for lower in [&hub.one_down, &hub.one_up] {
            let mut crossed = false;
            for p in road.points() {
                for q in lower.points().iter().filter(|q| distance(*p, q.x, q.z) <= 2.) {
                    assert!(p.s > road.bridge_start && p.s < road.bridge_end);
                    assert!((9.5..10.5).contains(&(p.y - q.y)));
                    crossed = true;
                }
            }
            assert!(crossed);
        }
    }
    let (ktx, spur) = (&hub.ktx, &hub.spur);
    let begin = spur.point(spur.start);
    assert!(distance(ktx.point(spur.start), begin.x, begin.z) < 0.3);
    let aside = spur.point(-600.);
    assert!(distance(ktx.point(-600.), aside.x, aside.z) > 3.5);
    for road in [ktx, spur, &hub.down, &hub.up, &hub.one_down, &hub.one_up] {
        assert!(road.points().iter().all(|p| p.pitch.tan().abs() < 0.03));
        for p in road.points().windows(2) {
            let ds = p[1].s - p[0].s;
            assert!(ds > 0. && ds <= 2.001 && (distance(p[1], p[0].x, p[0].z) - ds).abs() < 0.04);
        }
        assert_eq!(road.point(road.start - 5.).s, road.start);
        assert_eq!(road.point(road.end + 5.).s, road.end);
    }
    for key in ["K1", "K1D", "K1S", "Kc"] {
        for dir in [1., -1.] {
            let path = yongsan_train_path(&course(key, dir)).unwrap();
            assert!(path.track.start < path.track.bridge_start - 150. && path.track.end > path.track.bridge_end + 150.);
            assert!(path.from < path.yongsan && path.to > path.yongsan);
        }
    }
    for key in ["K1G", "KcS", "K2"] {
        assert!(yongsan_tracks(&course(key, 1.)).is_none(), "{key}");
    }
}
