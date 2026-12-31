//! 승객이 고른 역으로 바로 옮겨 가는 것. docs/going-to-a-station.md
use super::NETWORK;
use seoul_port::course::{Course, Platform};
use seoul_port::game::Game;
use seoul_port::material::{Mat, Material, Surfaces};
use seoul_port::model::{Model, Shape};
use seoul_port::scene::gates::REACH;
use seoul_port::scene::geometry::UNITS;
use seoul_port::scene::guro_yard::guro_station;
use seoul_port::scene::gwangmyeong::gwangmyeong_layout;
use seoul_port::scene::incheon_terminal::incheon_island;
use seoul_port::scene::lane_station::on_map;
use seoul_port::scene::platform_finish::{Barrier, platform_finish};
use seoul_port::scene::solids::{Shell, Solids, shells};
use seoul_port::scene::station::Station;
use seoul_port::scene::turnout::platform_end;
use seoul_port::scene::board::StationBoard;
use seoul_port::scene::world::state::board as board_input;
use seoul_port::scene::world::view::Mode as View;
use seoul_port::seoul::environment::Preferences;
use seoul_port::seoul::service::{available, departures, local};
use seoul_port::session::{By, Pick, Railway};
use seoul_port::simulation::saved::{Look, Saved};
use seoul_port::simulation::{Mode, Phase, Simulation};
use std::sync::{Arc, LazyLock};

static RAILWAY: LazyLock<Railway> = LazyLock::new(|| {
    seoul_port::seoul::city::set_source_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets").to_string());
    Railway::open().unwrap()
});
/// 셋째 칸, 짧은 열차면 마지막 칸에 선 승객.
fn look(s: &Simulation) -> Look {
    let cars = s.course.line.train.count as usize;
    Look { view: View::Passenger, car: 2.min(cars - 1), sitting: false, at: None, cab: None }
}
const NOW: f64 = 1.76e12;

fn wishes() -> Preferences {
    Preferences { radio: false, incidents: false, ..Preferences::default() }
}
/// 그 계통의 열차 하나를 탄다. 시각표가 있으면 아침 아홉 시 무렵 멀리 가는 열차다.
fn board(key: &str, dir: f64, booked: bool) -> Option<(Pick, Game)> {
    let n = NETWORK.iter().find(|l| l.code == key).unwrap().stops.len();
    let runs = if booked { Some(RAILWAY.runs(key, 0.).unwrap()) } else { None };
    (0..n - 1).find_map(|k| {
        let index = if dir > 0. { k } else { n - 1 - k };
        let booking = match &runs {
            None => None,
            Some(runs) => {
                let far = |b: &seoul_port::seoul::service::Booking| (b.run.calls[b.at].dep / 3600. - 9.).abs() - 0.1 * (b.run.calls.len() - b.at) as f64;
                let all = departures(runs, key, index, dir, 0.);
                Some(all.into_iter().filter(|b| b.at + 2 < b.run.calls.len()).min_by(|a, b| far(a).total_cmp(&far(b)))?)
            }
        };
        let pick = Pick { key: key.into(), index, dir, booking, vehicle: "312025".into() };
        let game = RAILWAY.depart(&pick, Mode::Ride, wishes(), NOW, None).ok()?;
        Some((pick, game))
    })
}
fn go(pick: &Pick, game: &Game, index: usize) -> (Pick, Game) {
    RAILWAY.go_to(pick, &game.sim, index, look(&game.sim), wishes(), NOW).unwrap_or_else(|| panic!("{} {}: {index}로 옮기지 못함", pick.key, pick.dir))
}
fn clock(game: &Game) -> f64 {
    game.sim.environment_start / 1000. + game.sim.elapsed
}

/// 그려진 승강장 선로의 양 끝. 구로의 셔틀 정차점은 섬 가운데에서 벗어나 있다.
/// Station::build, Core::new 및 별도 역사에서 일반 승강장 대신 쓰는 범위도 같은 축에서 잰다.
fn platform_span(c: &Course, st: &Platform) -> [f64; 2] {
    let line = &*c.line.code;
    match st.stop.code.as_str() {
        "161" if line == "K1" => incheon_island(c, st),
        "P144-1" => {
            let hall = gwangmyeong_layout(st.d, c.dir);
            [hall.start, hall.end]
        }
        "139" if line.starts_with("K1") => {
            // 영등포 전동차용 높은 승강장. yeongdeungpo_station의 북단과 남단.
            let ends = [-136., 138.].map(|t| st.d + c.dir * t);
            [ends[0].min(ends[1]), ends[0].max(ends[1])]
        }
        "140" if line.starts_with("K1") => [st.d - 105., st.d + 105.],
        "141" if line.starts_with("K1") => {
            let centre = guro_station(c).expect("구로 승강장 중심");
            [centre - 105., centre + 105.]
        }
        "902" | "A05" if st.layout.as_deref() == Some("stacked") => [st.d - st.half, st.d + st.half],
        _ => [-1., 1.].map(|side| platform_end(c, st, side)),
    }
}

/// 차체 문턱의 한 모서리를 지도에 그린 승강장 선로로 투영한다. 옆 선로와 곡선 길이가 다르다.
fn along_platform(home: &Course, mut d: f64, x: f64, z: f64) -> Option<f64> {
    for _ in 0..12 {
        let q = home.frame(d);
        let step = (x - q.x) * q.dx + (z - q.z) * q.dz;
        if step.abs() < 0.001 {
            return Some(d);
        }
        d += step;
    }
    None
}

/// 닫힌 가동 문짝 조각의 실제 위치를 차체 문턱 기준으로 잰다(tests/berths.rs).
/// 같은 층, 내가 내리는 쪽만 쓴다. 반대 선로의 문이나 고정 벽으로 빠진 문짝을 대신하지 않는다.
fn leaf_offset(parts: &[[f64; 3]], [x, y, z]: [f64; 3], [dx, dz]: [f64; 2]) -> Option<f64> {
    let mut sum = 0.;
    let mut n = 0;
    for &[a, b, c] in parts {
        let along = (a - x) * dx + (c - z) * dz;
        let across = (c - z) * dx - (a - x) * dz;
        if along.abs() < 1.6 && across.abs() < REACH && (-1. ..3.).contains(&(b - y)) {
            sum += along;
            n += 1;
        }
    }
    (n > 0).then(|| sum / f64::from(n))
}

/// 열린 가동 문짝 사이에 남은 구간. 승객 높이(tests/door_leaves.rs)에 걸리는 실제 상자의
/// 모서리를 차체 축에 투영한다. 양쪽 가동부 확인 뒤 고정 문틀도 반영한다. 모형상 개구 추정치다.
fn opening(station: &Station, [x, y, z]: [f64; 3], [dx, dz]: [f64; 2]) -> Option<[f64; 2]> {
    let trim = |model: &Model, mut left: f64, mut right: f64| {
        for draw in &model.draws {
            if draw.node != 0 || !matches!(&draw.shape, Shape::Standard(g) if Arc::ptr_eq(g, &UNITS.unit_box)) {
                continue;
            }
            for part in &draw.instances {
                let [a, b, c] = part.columns[3].map(f64::from);
                if (a - x).abs() > 4. || (c - z).abs() > 4. {
                    continue;
                }
                let across = (c - z) * dx - (a - x) * dz;
                if across.abs() >= REACH {
                    continue;
                }
                // 단위 상자 세 축의 반길이를 더하면 여덟 꼭짓점 중 양 끝까지의 거리가 된다.
                let axes = &part.columns[..3];
                let high = axes.iter().map(|v| f64::from(v[1]).abs()).sum::<f64>() * 0.5;
                if b + high <= y + 0.25 || b - high >= y + 1.85 {
                    continue;
                }
                let half = axes.iter().map(|v| (dx * f64::from(v[0]) + dz * f64::from(v[2])).abs()).sum::<f64>() * 0.5;
                let along = (a - x) * dx + (c - z) * dz;
                if along < 0. {
                    left = left.max(along + half);
                } else {
                    right = right.min(along - half);
                }
            }
        }
        [left, right]
    };
    let [a, b] = trim(&station.slide_a.model, f64::NEG_INFINITY, f64::INFINITY);
    let [l, r] = trim(&station.slide_b.model, a, b);
    (l.is_finite() && r.is_finite()).then(|| trim(&station.model, l, r))
}

/// 서빙고의 섬 뒤쪽은 난간이다(docs/seoul-station-survey.md, platform-finish.json K112).
/// 지도와 실제 운행의 면, 열린 문 앞 난간의 양 끝과 그 사이 통로를 따로 확인한다.
struct RefugeRail {
    posts: Vec<[f64; 4]>,
    bars: Option<Vec<[f64; 3]>>,
    walls: Vec<Shell>,
    solids: Solids,
}

impl RefugeRail {
    fn at(s: &Simulation, home: &Course, there: &Platform, station: &Station, empty: bool) -> Option<Self> {
        let (c, st) = (&s.course, s.current_platform());
        if c.line.code != "Kc" || st.stop.code != "K112" {
            return None;
        }
        let booking = s.plan.service.as_ref().and_then(|p| p.booking.as_ref());
        let run = booking.map_or("자유", |b| b.run.number.as_str());
        let call = booking.and_then(|b| b.run.calls.get(b.at)).filter(|p| p.station == st.i as f64);
        let times = call.map(|p| (p.arr, p.dep, p.pass_at));
        let rail = platform_finish(&home.line.code, &there.stop.code, there.side, home.dir).and_then(|p| p.through);
        let faces = station.screens.faces();
        let edge = st.side * st.edge;
        let own = faces.iter().any(|x| (x - edge).abs() < 1.);
        let pieces = [&station.slide_a, &station.slide_b].map(|leaf| leaf.instances().map(|(_, list)| list.len()).sum::<usize>());
        println!("K112 {run} {:+} 시각 {times:?} 선로 {:?} 승강장 {:?} 문 쪽 {edge:+.2} m, 지도 {} {:+} {:?} 난간 {rail:?} 안전문 면 {faces:.2?} 가동부 {pieces:?} 타선 {}",
            c.dir, st.siding, st.platform, home.line.code, home.dir, there.siding, station.rows.len());
        // 대피를 추정하는 network::refuges만으로는 부족하다. 실제 외측에 선 예약 열차에만 적용한다.
        let waits = booking.is_some_and(|b| local(&b.run) && b.at > 0 && b.at + 1 < b.run.calls.len())
            && call.is_some_and(|p| p.arr > 0. && p.dep - p.arr >= 120.);
        if !(waits && c.dir == -1. && st.siding.as_deref() == Some("outer") && st.outside
            && home.line.code == "Kc" && there.stop.code == "K112" && there.siding.as_deref() == Some("inner")
            && empty && !faces.is_empty() && !own)
        {
            return None;
        }
        let mut bars = match rail? {
            Barrier::Rail => None,
            Barrier::Bars => Some(vec![]),
            _ => return None,
        };
        // through_rail의 양 끝 강관(중간 기둥은 더 가늘고 길다). 문 간격은 가정하지 않는다.
        let mut posts = vec![];
        for draw in &station.model.draws {
            let Shape::Standard(g) = &draw.shape else { continue };
            if draw.node != 0 || draw.material != Mat::STEEL {
                continue;
            }
            let tube = Arc::ptr_eq(g, &UNITS.tube);
            if !tube && !Arc::ptr_eq(g, &UNITS.unit_box) {
                continue;
            }
            for part in &draw.instances {
                let [u, v, w, [x, y, z]] = part.columns.map(|column| column.map(f64::from));
                let len = |[a, b, c]: [f64; 3]| a.hypot(b).hypot(c);
                if tube {
                    let diameter = len(u);
                    if (diameter - 0.046).abs() < 1e-5 && (len(w) - 0.046).abs() < 1e-5 && (v[1].abs() - 1.04).abs() < 1e-5 {
                        posts.push([x, y, z, diameter / 2.]);
                    }
                } else if let Some(bars) = &mut bars
                    && (len(u) - 0.018).abs() < 1e-5 && (len(w) - 0.018).abs() < 1e-5
                    && (v[1] - 0.85).abs() < 1e-5 && v[0].hypot(v[2]) < 1e-5
                {
                    bars.push([x, y, z]);
                }
            }
        }
        println!("K112 {run} 지도 양쪽 대피선 난간 끝기둥 {}개, 세로살 {}개", posts.len(), bars.as_ref().map_or(0, Vec::len));
        let walls = station.models().flat_map(shells).collect();
        Some(Self { posts, bars, walls, solids: Solids::default() })
    }

    /// 같은 층, 같은 면의 가장 가까운 두 기둥 안쪽. 그 사이에 가로대가 걸쳐도 실패한다.
    fn gap(&mut self, [x, y, z]: [f64; 3], [dx, dz]: [f64; 2], side: f64, width: f64) -> Result<([f64; 2], Option<f64>), &'static str> {
        let mut ends: [Option<[f64; 4]>; 2] = [None, None];
        for &[a, b, c, radius] in &self.posts {
            let along = (a - x) * dx + (c - z) * dz;
            let across = (c - z) * dx - (a - x) * dz;
            if along.abs() >= 1.6 || !(0. ..REACH).contains(&(across * side)) || !(0.25..0.80).contains(&(b - y)) {
                continue;
            }
            let end = &mut ends[usize::from(along > 0.)];
            if end.is_none_or(|[d, ..]| d.abs() > along.abs()) {
                *end = Some([along, across, radius, b]);
            }
        }
        let [Some([l, a, r, ly]), Some([h, b, t, hy])] = ends else { return Err("양쪽 기둥 확인 불가") };
        self.solids.clear(x, y, z, 0);
        self.walls.iter().for_each(|wall| self.solids.add(wall));
        if let Some(bars) = &self.bars {
            // through_rail의 첫 살은 개구 바깥으로 0.17 m쯤(0.9 m 이상을 반올림해 5등분 이상).
            // 등분 오차와 차체 축 투영에 3 cm, 같은 선과 중심 높이차(0.595 − 0.52)에는 살 한 폭을 둔다.
            for (post, across, height, out) in [(l, a, ly, -1.), (h, b, hy, 1.)] {
                let Some(&[px, py, pz]) = bars.iter().find(|&&[px, py, pz]| {
                    let du = (px - x) * dx + (pz - z) * dz - post;
                    let dv = (pz - z) * dx - (px - x) * dz - across;
                    (du * out - 0.17).abs() < 0.03 && dv.abs() < 0.018 && (py - height - 0.075).abs() < 0.018
                }) else { return Err("양쪽 기둥 바깥 첫 세로살 확인 불가") };
                // 가로대를 피한 살 중앙에서는 아래 통로 검사와 같은 충돌망에 반드시 닿는다.
                if self.solids.touch(px, pz, py - 0.1, py + 0.1, 0.01).is_none() {
                    return Err("세로살의 충돌면 확인 불가");
                }
            }
        }
        let steps = (width / 0.01).ceil() as usize;
        let hit = (0..=steps).map(|i| width * (i as f64 / steps as f64 - 0.5)).find(|&u| {
            let v = a + (b - a) * (u - l) / (h - l);
            self.solids.touch(x + u * dx - v * dz, z + u * dz + v * dx, y + 0.25, y + 1.85, 0.01).is_some()
        });
        Ok(([l + r, h - t], hit))
    }
}

#[derive(Default)]
struct DoorChecks {
    stops: usize,
    doors: usize,
    inside: usize,
    aligned: usize,
    clear: usize,
    without_psd: usize,
    rail: usize,
    unknown: usize,
}

/// 이동한 열차의 실제 중심과 각 칸의 대차로 문턱을 놓는다. 정차 표지로 문 위치를 역산하지 않는다.
fn check_doors(s: &Simulation, kit: &Arc<Surfaces>, checks: &mut DoorChecks, bad: &mut impl FnMut(String)) {
    const LIMIT: f64 = 0.30; // tests/berths.rs의 차 문과 안전문 중심 허용차
    let (c, st) = (&s.course, s.current_platform());
    let t = &c.line.train;
    let shared = on_map(c, st);
    let (home, there) = shared.as_ref().map_or((c, st), |p| (&p.home.course, &p.st));
    let [a, z] = platform_span(home, there);
    let mut station = Station::new(c, kit, st, &NETWORK);
    let shut = [&station.slide_a, &station.slide_b].map(|leaf| {
        leaf.instances().flat_map(|(_, parts)| parts).map(|p| p.columns[3].map(f64::from)).collect::<Vec<_>>()
    });
    station.update(s.doors, &[]);
    let empty = [&station.slide_a, &station.slide_b].iter().all(|leaf| leaf.model.draws.is_empty());
    // 광명 셔틀, 도라산, 의정부경전철 임시승강장은 안전문 없이 지어진다. 승강장 길이는 그대로 검사한다.
    let bare = empty && match st.stop.code.as_str() {
        "P144-1" => c.line.code == "K1G",
        "K338" => c.line.code.starts_with("Kc"),
        "임시" => c.line.code == "KjD",
        _ => false,
    };
    let mut refuge = RefugeRail::at(s, home, there, &station, empty);
    let before = checks.doors;
    let missing = checks.unknown;
    checks.stops += 1;
    if !s.position.is_finite() || !st.berth.is_finite() || st.absent || there.absent || !(a.is_finite() && z.is_finite() && a < z && t.door_width.is_finite() && t.door_width > 0.) {
        bad(format!("승강장 또는 문 치수 확인 불가 [{a:.2}, {z:.2}]"));
    }
    let (mut room, mut off) = (f64::INFINITY, 0_f64);
    let (mut width, mut overlap, mut margin) = (f64::INFINITY, f64::INFINITY, f64::INFINITY);
    for car in 0..t.count as usize {
        let centre = c.car(s.position, car as f64);
        let body = c.coach(centre);
        let side = c.door_side(st) * t.width / 2.;
        let at = |u: f64| (body.x - body.dx * u - body.dz * side, body.z - body.dz * u + body.dx * side);
        let first = checks.doors;
        for (door, u) in t.doors_of(car).enumerate() {
            checks.doors += 1;
            let label = || format!("{}량 {}문", car + 1, door + 1);
            let edges = [-0.5, 0.5].map(|k| {
                let (x, z) = at(u + k * t.door_width);
                along_platform(home, there.d, x, z)
            });
            if let [Some(p), Some(q)] = edges {
                let gap = (p.min(q) - a).min(z - p.max(q));
                room = room.min(gap);
                if gap >= 0. {
                    checks.inside += 1;
                } else {
                    bad(format!("{} 승강장 [{a:.2}, {z:.2}] 밖, 문턱 [{p:.2}, {q:.2}], 여유 {gap:.3} m", label()));
                }
            } else {
                bad(format!("{} 승강장 투영 불가 {edges:?}", label()));
            }
            if bare {
                checks.without_psd += 1;
                continue;
            }
            let (x, point_z) = at(u);
            let sill = [x, body.y + t.floor, point_z];
            let way = [body.dx, body.dz];
            if let Some(rail) = &mut refuge {
                let ([lo, hi], hit) = match rail.gap(sill, way, c.door_side(st), t.door_width) {
                    Ok(gap) => gap,
                    Err(why) => {
                        checks.unknown += 1;
                        bad(format!("{} 대피선 난간 {why}", label()));
                        continue;
                    }
                };
                let half = t.door_width / 2.;
                let common = (hi.min(half) - lo.max(-half)).max(0.);
                let spare = (-half - lo).min(hi - half);
                let error = ((lo + hi) / 2.).abs();
                off = off.max(error);
                width = width.min(hi - lo);
                overlap = overlap.min(common);
                margin = margin.min(spare);
                if error <= LIMIT && spare >= 0. && hit.is_none() {
                    checks.rail += 1;
                } else {
                    bad(format!("{} 대피선 난간 [{lo:.3}, {hi:.3}], 중심 차이 {error:.3}, 겹침 {common:.3}, 여유 {spare:.3} m, 막힘 {hit:?}", label()));
                }
                continue;
            }
            let pair = shut.each_ref().map(|parts| leaf_offset(parts, sill, way));
            if let [Some(left), Some(right)] = pair {
                let error = ((left + right) / 2.).abs();
                off = off.max(error);
                if error <= LIMIT && left * right < 0. {
                    checks.aligned += 1;
                } else {
                    bad(format!("{} 안전문 양쪽 [{left:.3}, {right:.3}], 중심 차이 {error:.3} m", label()));
                }
            } else {
                checks.unknown += 1;
                bad(format!("{} 가동 안전문 확인 불가 {pair:?}", label()));
                continue;
            }
            if let Some([lo, hi]) = opening(&station, sill, way) {
                let half = t.door_width / 2.;
                let common = (hi.min(half) - lo.max(-half)).max(0.);
                let spare = (-half - lo).min(hi - half);
                width = width.min(hi - lo);
                overlap = overlap.min(common);
                margin = margin.min(spare);
                if spare >= 0. {
                    checks.clear += 1;
                } else {
                    bad(format!("{} 차 문 폭 {:.3}, 열린 안전문 추정 [{lo:.3}, {hi:.3}], 겹침 {common:.3}, 여유 {spare:.3} m", label(), t.door_width));
                }
            } else {
                checks.unknown += 1;
                bad(format!("{} 열린 안전문 폭 확인 불가", label()));
            }
        }
        if first == checks.doors {
            bad(format!("{}량의 문이 없음", car + 1));
        }
    }
    let n = checks.doors - before;
    if n == 0 {
        bad("검사할 문이 없음".into());
    } else {
        let psd = if bare {
            "없음".into()
        } else if missing != checks.unknown {
            format!("{}문 확인 불가", checks.unknown - missing)
        } else {
            format!("최대 중심차 {off:.3} m, 차 문 폭 {:.3}, 최소 추정 개구 {width:.3}, 최소 겹침 {overlap:.3}, 최소 여유 {margin:.3} m", t.door_width)
        };
        let face = if refuge.is_some() { "대피선 난간" } else { "안전문" };
        println!("{} {:+} {} {} 정차점 {:+.3} m, 문 {n}개, 최소 여유 {room:.3} m, {face} {psd}",
            c.line.code, c.dir, if s.plan.service.is_some() { "시각표" } else { "자유" }, st.stop.name, s.position - st.berth);
    }
}

/// 첫 역, 가운데 역, 끝 역으로 옮기면 열차가 그 역에 문을 열고 서 있고, 저장했다 이어 갈 수
/// 있으며, 다시 떠나 다음 역에 닿는다.
#[test]
fn a_train_stands_at_the_chosen_station_and_goes_on() {
    let mut wrong = vec![];
    let mut count = 0;
    let mut checks = DoorChecks::default();
    for line in NETWORK.iter().filter(|l| l.code.starts_with('K')) {
        let key = &*line.code;
        let kit = Surfaces::open();
        kit.set("Seoul foliage", Material::standard());
        for (dir, booked) in [(1., false), (-1., false), (1., true), (-1., true)] {
            if booked && !available(key) {
                continue;
            }
            let Some((mut pick, mut game)) = board(key, dir, booked) else {
                println!("{key} {dir} {booked}: 탈 열차가 없음");
                continue;
            };
            for _ in 0..60 {
                game.sim.step(1.);
            }
            let list = RAILWAY.stations(&pick, &game.sim);
            assert_eq!(list.iter().filter(|s| s.here).count(), usize::from(game.sim.stopped()), "{key} {dir}");
            // 앞으로 갔다가 끝에서 지나온 역으로 돌아온다.
            for want in [list[list.len() / 2].clone(), list[list.len() - 1].clone(), list[0].clone(), list[list.len() / 3].clone()] {
                let name = format!("{key} {dir} {} {}", if booked { "시각표" } else { "자유" }, want.name);
                // 방향이 바뀌면 역의 번호도 다를 수 있으므로 지금 목록에서 다시 찾는다.
                let now = RAILWAY.stations(&pick, &game.sim);
                let Some(target) = now.iter().find(|s| s.name == want.name) else {
                    println!("{name}: {}에는 없는 역", pick.key);
                    continue;
                };
                let (to, moved) = go(&pick, &game, target.index);
                count += 1;
                let s = &moved.sim;
                let st = s.current_platform();
                let mut bad = |what: String| wrong.push(format!("{name} → {} {}: {what}", to.key, to.dir));
                if st.stop.name != want.name {
                    bad(format!("{}에 섬", st.stop.name));
                    continue;
                }
                // 긴 열차의 승강장에서 짧은 열차는 앞쪽에 선다. 승강장의 가운데가 아니라 제 정차 위치에서 잰다.
                if s.phase != Phase::Open || s.doors != 1. || s.speed != 0. || (s.position - st.berth).abs() > 0.5 {
                    bad(format!("{:?}, 문 {:.1}, {:.1} m 어긋남", s.phase, s.doors, s.position - st.berth));
                }
                check_doors(s, &kit, &mut checks, &mut bad);
                if !s.events.is_empty() || !s.results.is_empty() {
                    bad("지나친 역의 일이 남음".into());
                }
                if booked != to.booking.is_some() {
                    bad("시각표가 사라짐".into());
                }
                if let Some(service) = &s.plan.service {
                    let call = &service.times[&st.i];
                    if !(call.dep - s.service_time() > 0. && call.dep - s.service_time() < 900.) {
                        bad(format!("떠날 때까지 {:.0}초", call.dep - s.service_time()));
                    }
                    if (clock(&moved) - clock(&game) - (s.service_time() - game.sim.service_time())).abs() > 1e-3 {
                        bad("시각표와 하늘의 시각이 따로 감".into());
                    }
                    // 같은 열차면 시각표가 말하는 만큼만 움직인다.
                    // 2호선은 성수에서 다음 운행을 이어받아 번호가 바뀐다.
                    let (old, new) = (pick.booking.as_ref().unwrap(), to.booking.as_ref().unwrap());
                    let same = old.run.number == new.run.number || old.run.next.as_ref() == Some(&new.run.number);
                    if target.by == By::Same && !same && to.key != "K6" {
                        bad("같은 열차가 아님".into());
                    }
                }
                let text = Saved::new(s, &to, look(s), "real", NOW).unwrap().write();
                match Saved::read(&text, &RAILWAY.network) {
                    None => bad("저장한 운행을 읽지 못함".into()),
                    Some(saved) => {
                        let again = saved.pick(to.booking.as_ref().map(|b| b.runs.clone())).unwrap();
                        let mut on = RAILWAY.depart(&again, Mode::Ride, wishes(), NOW, None).ok().unwrap();
                        if on.resume_from(&saved, "real", NOW).is_err() || on.sim.current_platform().stop.name != want.name {
                            bad("저장한 운행을 이어 가지 못함".into());
                        }
                    }
                }
                let mut s = s.clone();
                let from = s.current;
                let end = s.elapsed + 2400.;
                while s.elapsed < end && !(s.current != from && s.stopped()) && s.derailment.is_none() {
                    s.step(0.5);
                }
                if s.current == from || !s.stopped() || s.derailment.is_some() {
                    bad(format!("다음 역에 닿지 못함({:?}, {:.0} m)", s.phase, s.position));
                }
                (pick, game) = (to, moved);
            }
        }
    }
    println!("옮긴 것 {count}번, 승강장 {}회, 문 {}개 중 안쪽 {}, 안전문 중심 정합 {}, 전폭 통과 {}, 안전문 없는 면 {}, 대피선 난간 전폭 통과 {}, 확인 불가 {}",
        checks.stops, checks.doors, checks.inside, checks.aligned, checks.clear, checks.without_psd, checks.rail, checks.unknown);
    let all = checks.stops == count && checks.doors >= 14_128 && checks.inside == checks.doors && checks.aligned >= 13_892
        && checks.clear == checks.aligned && checks.aligned + checks.without_psd + checks.rail == checks.doors && checks.unknown == 0;
    assert!(count >= 560 && all && wrong.is_empty(), "{}곳\n{}", wrong.len(), wrong.join("\n"));
}

/// 신내에서 온 6호선 열차는 응암에서 끝나지 않고 순환 구간을 돌아 다시 신내로 간다.
#[test]
fn a_line_six_train_goes_round_the_loop_and_back() {
    for booked in [true, false] {
        let (pick, mut game) = board("K6", -1., booked).unwrap();
        let first = pick.booking.as_ref().map(|b| b.run.number.clone());
        let mut seen = vec![];
        let s = &mut game.sim;
        while s.phase != Phase::End && s.elapsed < 9000. {
            s.step(1.);
            if s.doors == 1. && seen.last() != Some(&s.current) {
                seen.push(s.current);
            }
        }
        // 승강장 전광판도 차내 표시기처럼 부르고, 한 바퀴 뒤의 응암을 종착역이라 하지 않는다.
        let at = game.sim.course.stations[game.sim.current].clone();
        let shown = StationBoard::new(&game.sim.course, &at, false).update(&board_input(&game.sim)).unwrap();
        let english = shown.page % 2. == 1.;
        assert_eq!(shown.dest, if english { "Eungam Loop" } else { "응암순환" }, "{booked}");
        assert_eq!(shown.status, if english { "Now boarding" } else { "열차 정차 중" }, "{booked}");
        let names: Vec<_> = seen.iter().map(|&i| game.sim.course.stations[i].stop.name.as_str()).collect();
        assert_eq!(names[names.len() - 8..], ["새절", "응암", "역촌", "불광", "독바위", "연신내", "구산", "응암"], "{booked}");
        let sim = &game.sim;
        let (to, next) = RAILWAY.onward(&pick, sim, look(sim), wishes(), NOW).expect("다시 신내로 가지 않음");
        assert_eq!((to.dir, &*next.sim.current_platform().stop.name), (1., "응암"));
        assert_eq!((next.sim.distance_travelled, next.sim.results.len()), (sim.distance_travelled, sim.results.len()), "{booked}");
        let ahead = next.sim.course.stations[next.sim.calls[1]].stop.name.clone();
        assert_eq!(ahead, "새절", "{booked}");
        assert!((-1. ..200.).contains(&(clock(&next) - clock(&game))), "{booked}: {}", clock(&next) - clock(&game));
        if booked {
            let number = &sim.plan.train.as_ref().unwrap().number;
            assert_ne!(Some(number), first.as_ref());
            assert_eq!(*number, next.sim.plan.train.as_ref().unwrap().number);
        }
        // 같은 자리에 같은 쪽을 보고 선다.
        let (a, b) = (sim.course.frame(sim.position), next.sim.course.frame(next.sim.position));
        assert!((a.x - b.x).hypot(a.z - b.z) < 3. && (a.yaw - b.yaw).cos() > 0.99, "{booked}: {} m", (a.x - b.x).hypot(a.z - b.z));
        // 직접 몰았으면 결과를 보도록 응암에서 끝난다.
        game.sim.mode = Mode::Drive;
        let driven = RAILWAY.onward(&pick, &game.sim, look(&game.sim), wishes(), NOW);
        assert!(driven.is_none(), "{booked}");
        let mut s = next.sim;
        for _ in 0..600 {
            s.step(1.);
        }
        assert!(s.current > 6, "{booked}: {}", s.current);
    }
}

/// 급행이 지나는 역은 완행으로 갈아타야 한다고 알리고, 옮기면 완행이 서 있다.
#[test]
fn a_station_the_express_passes_is_reached_by_a_local() {
    for booked in [false, true] {
        let (pick, game) = board("K9X", 1., booked).unwrap();
        let list = RAILWAY.stations(&pick, &game.sim);
        let by = |name: &str| list.iter().find(|s| s.name == name).unwrap();
        assert_eq!((by("샛강").by, by("동작").by), (By::Local, By::Same));
        let (to, moved) = go(&pick, &game, by("샛강").index);
        assert_eq!((&*to.key, &*moved.sim.current_platform().stop.name), ("K9", "샛강"));
        let (to, moved) = go(&pick, &game, by("동작").index);
        assert_eq!((&*to.key, &*moved.sim.current_platform().stop.name), ("K9X", "동작"));
    }
}
/// 시각표가 없는 운행은 가는 데 걸릴 만큼 시각이 흐르고, 지나온 역으로 가면 그만큼 되돌아간다.
#[test]
fn the_clock_moves_with_the_passenger() {
    let (pick, game) = board("K3", 1., false).unwrap();
    let list = RAILWAY.stations(&pick, &game.sim);
    let (there, far) = go(&pick, &game, list[10].index);
    let passed = clock(&far) - clock(&game);
    assert!((900. ..2400.).contains(&passed), "{passed}");
    let (_, back) = go(&there, &far, list[4].index);
    let returned = clock(&back) - clock(&far);
    assert!(returned < -400. && -returned < passed, "{returned}");
    assert_eq!(back.sim.timing().unwrap().late, Some(0.));
}
#[test]
fn the_controls_cannot_be_taken_elsewhere() {
    let (pick, _) = board("K3", 1., false).unwrap();
    let game = RAILWAY.depart(&pick, Mode::Drive, wishes(), NOW, None).ok().unwrap();
    assert!(RAILWAY.stations(&pick, &game.sim).is_empty());
    assert!(RAILWAY.go_to(&pick, &game.sim, 5, look(&game.sim), wishes(), NOW).is_none());
}
