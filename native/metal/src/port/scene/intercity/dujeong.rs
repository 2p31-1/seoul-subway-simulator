//! 두정 북쪽 건넘선부터 천안 북쪽 목까지 장항선 열차의 배치 표본.
//! 경부1선에서 완행으로 옮기는 곳은 선로의 `on_the_locals`에서 정한다.
//! 실열번별 진로는 미공개이며 하행 624334374를 고른 것은 추정이다.

use super::*;

/// 배정된 두정 북쪽 건넘선의 앞쪽 본선부터 천안의 두 안쪽 선로가 모두
/// 벌어진 곳까지. 두정 -1100 m는 선로 검사의 첫 단면이며 천안 -235 m는
/// CHEONAN에서 두 안쪽 선로가 14.2 m, 18.2 m이고 완행은 0 m, 27.9 m다.
pub(super) fn limits(c: &Course, path: &Path) -> Option<[f64; 2]> {
    struct Stations(Option<[f64; 4]>);
    if c.line.code != "K1S" || !c.line.shared || path.via_gm {
        return None;
    }
    let find = || {
        let at = |code: &str| c.stations.iter().find(|s| s.stop.code == code).map(|s| s.d);
        Some([at("P165")?, at("P168")?, at("P169")?, at("P172")?])
    };
    let [north, dujeong, cheonan, south] = c.memo.peek(|| Stations(find())).0?;
    // 평택, 천안, 아산의 정차 순서로 구분한다. 경부 본선의 열차는 고가 밑으로 간다.
    let order = if path.forward * c.dir > 0. { [north, cheonan, south] } else { [south, cheonan, north] };
    let calls = |w: &[Call]| w.iter().zip(order).all(|(q, d)| !q.pass && (q.at - d).abs() < 0.01);
    if !path.calls.windows(3).any(calls) {
        return None;
    }
    let (a, b) = (dujeong - 1100. * c.dir, cheonan - 235. * c.dir);
    Some([a.min(b), a.max(b)])
}

/// 레일의 배치 좌표와 자차의 레일에서 잰 높이. 점유 여부는 편성 전체에서 확인한다.
pub(super) fn point(roads: &Roads, c: &Course, path: &Path, d: f64) -> Option<[f64; 2]> {
    let [lo, hi] = limits(c, path)?;
    if !(lo..=hi).contains(&d) {
        return None;
    }
    let down = path.forward * c.dir > 0.;
    let road = usize::from(!down);
    match c.nearest(d).stop.code.as_str() {
        "P168" => match on_the_locals(c, d, down) {
            Some(x) => Some([x, trunk_pair(c, d)[road][1]]),
            None => Some(open_roads(c, d)?[2 + road]),
        },
        "P169" => {
            let x = if path.forward > 0. { siding_at(c, d) } else { far_siding_at(c, d) };
            Some([x, roads.level(c, path, d)])
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seoul::intercity_schedule::tests::{plan, state};
    use crate::seoul::network::{Database, departure, seoul_express};
    use std::sync::Arc;

    const DT: f64 = 0.1;
    const MONDAY: f64 = 1_798_383_600.;

    fn db() -> Arc<Database> {
        Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap()
    }
    fn regular(data: &Arc<Database>, dir: f64) -> Arc<Course> {
        let start = if dir > 0. { 0 } else { data.route("K1S").stops.len() - 1 };
        let (journey, tracks) = departure(data, "K1S", start, dir, None, None);
        Arc::new(Course::new(&journey.line, dir, &tracks))
    }
    fn stop(c: &Course, code: &str) -> f64 {
        c.stations.iter().find(|s| s.stop.code == code).unwrap().d
    }
    fn crossing(path: &Path, d: f64) -> f64 {
        let (mut a, mut b) = (path.calls.first().unwrap().time, path.calls.last().unwrap().time);
        for _ in 0..36 {
            let mid = (a + b) / 2.;
            let x = intercity_position(&path.calls, path.forward, mid).unwrap();
            if (x - d) * path.forward < 0. { a = mid } else { b = mid }
        }
        b
    }
    fn member(traffic: &IntercityTraffic, number: &str) -> (TrainId, Path) {
        let i = traffic.paths().iter().position(|p| p.number == number).unwrap();
        (TrainId::Road(i), traffic.paths()[i].clone())
    }

    #[test]
    fn existing_switches_reach_only_the_janghang_roads() {
        let data = db();
        for dir in [1., -1.] {
            for c in [regular(&data, dir), seoul_express(&data, dir)] {
                let traffic = IntercityTraffic::new(&c).unwrap();
                let roads = Roads::new(&c);
                let mut count = 0;
                for path in traffic.paths() {
                    let eligible = path.row().is_some_and(|row| row.line == "장항선");
                    assert_eq!(limits(&c, path).is_some(), eligible, "{}", path.number);
                    count += usize::from(eligible);
                }
                assert_eq!(count, 18);
                let start = stop(&c, "P168");
                let end = stop(&c, "P169");
                for (number, i, mark) in [("1271", 0, -846.), ("1272", 1, -593.)] {
                    let (_, path) = member(&traffic, number);
                    let [lo, hi] = limits(&c, &path).unwrap();
                    for d in [lo - 0.01, hi + 0.01] {
                        assert!(point(&roads, &c, &path, d).is_none());
                    }
                    // 양 끝에서는 원래 보이던 축과 맞아야 한다.
                    for d in [lo, hi] {
                        let [x, y] = point(&roads, &c, &path, d).unwrap();
                        let axis = roads.axis(&c, &path, d).unwrap();
                        assert!((x - axis).abs() < 0.05 && (y - roads.level(&c, &path, d)).abs() < 0.05);
                    }
                    let d = start + mark * dir;
                    let x = crossovers(&c, d)[i + 1].unwrap();
                    assert!((point(&roads, &c, &path, d).unwrap()[0] - x).abs() < 0.05);
                    for mark in [-500., 0., 300., 304., 650., 900., 1190.] {
                        let d = start + mark * dir;
                        let [x, y] = point(&roads, &c, &path, d).unwrap();
                        let [u, h] = trunk_pair(&c, d)[i];
                        assert!((x - u).abs() < 0.05 && (y - h).abs() < 0.05, "{dir} {number} {mark}");
                    }
                    assert!(point(&roads, &c, &path, end).is_none());
                }
            }
        }
    }

    /// 유효한 통과 구간에서 매 0.1초마다 같은 열차·같은 일곱 칸을 본다.
    /// 자차는 대상 단면의 425 m 뒤에 정지해 전철 두 선로와 편성의 경계가 겹치지 않는다.
    #[test]
    fn seven_cars_clear_the_switch_and_the_old_cut_without_a_local() {
        let data = db();
        for dir in [1., -1.] {
            let c = regular(&data, dir);
            let journey = plan(&c, None);
            for (number, link) in [("1271", -846.), ("1272", -593.)] {
                for mark in [link, 300.] {
                    let mut traffic = IntercityTraffic::new(&c).unwrap();
                    let (id, path) = member(&traffic, number);
                    let target = stop(&c, "P168") + mark * dir;
                    let time = crossing(&path, target);
                    let player = target - 425.;
                    let mut previous = None::<(f64, Vec<[f64; 3]>)>;
                    let mut pairs = 0;
                    let mut max_step = 0f64;
                    for i in -90..=90 {
                        let t = time + f64::from(i) * DT;
                        let sim = DriveState { environment_start: MONDAY * 1000., ..state(&c, &journey, t, player) };
                        let clock = intercity_clock(&sim);
                        assert!(clock.day == 1 && (clock.time - t).abs() < 0.001);
                        let planned = position_on_day(&path.calls, path.forward, path.days, clock).unwrap();
                        traffic.update(&sim, &[], None);
                        let train = traffic.trains().iter().find(|r| r.id == id)
                            .unwrap_or_else(|| panic!("{dir} {number} {mark} {t:.3}초 편성 누락"));
                        assert_eq!(train.cars.len(), 7, "{dir} {number} {mark} {t:.3}");
                        let (shown, center) = traffic.run(id).unwrap();
                        assert_eq!(shown.number, number);
                        assert!((center - planned).abs() < 0.01, "{number} {t:.3} 빈 선로에서 지연");
                        let old = previous.replace((planned, train.cars.iter().map(|car| car.position).collect()));
                        for (j, car) in train.cars.iter().enumerate() {
                            assert_eq!(car.car, j);
                            if let Some((before, cars)) = &old {
                                let here = car.position;
                                let step = js::hypot(&[here[0] - cars[j][0], here[1] - cars[j][1], here[2] - cars[j][2]]);
                                assert!(step <= (planned - *before).abs() + 0.108, "{dir} {number} {t:.3} {j}번 칸 {step:.3} m");
                                max_step = max_step.max(step);
                                pairs += 1;
                            }
                        }
                    }
                    assert_eq!(pairs, 1260);
                    println!("두정 빈 선로 {dir:+} {number} {mark:+} m {time:.3}초, {pairs}쌍, 최대 {max_step:.3} m");
                }
            }
        }
    }

    /// 실제 운행 중 특정 전철이 이 지점에 섰다는 뜻은 아니다.
    /// 기존 두 전철 축에 10량이 멈춰 있으면 끝 칸까지 비우고 기다려야 한다.
    #[test]
    fn occupied_local_roads_hold_the_whole_train_and_release_from_rest() {
        use crate::scene::traffic::{CarPose as LocalCar, Shown, Traffic};
        let data = db();
        let c = regular(&data, 1.);
        let journey = plan(&c, None);
        let occupied = stop(&c, "P168") + 300.;
        // 맞은편 전철의 맨 뒤 칸과 앞차의 맨 뒤 칸이 각각 제일 가깝다.
        for (number, opposing) in [("1272", true), ("1271", false)] {
            let mut traffic = IntercityTraffic::new(&c).unwrap();
            let (id, path) = member(&traffic, number);
            let t0 = crossing(&path, occupied);
            let player = if opposing { occupied } else { occupied - 800. };
            let mut local = Traffic::new(&c, player, 0., None);
            let mut body = Shown::default();
            let count = (2. * c.half_train / c.length_of_car).round() as usize;
            assert_eq!(count, 10);
            for car in 0..count {
                let d = occupied + path.forward * (c.half_train - (car as f64 + 0.5) * c.length_of_car);
                let [x, y] = trunk_pair(&c, d)[usize::from(opposing)];
                let p = c.place(d, x * c.layout_sign(d), y);
                let yaw = if opposing { p.yaw + std::f64::consts::PI } else { p.yaw };
                body.cars.push(LocalCar { car, wire: 0., position: [p.x, p.y, p.z], rotation: [0., yaw, 0.] });
            }
            let positions: Vec<_> = body.cars.iter().map(|p| [p.position[0], p.position[2]]).collect();
            if !opposing {
                local.same.push((0, body));
            }
            let mut previous = None::<f64>;
            let mut stopped = 0;
            let (mut least, mut first_move) = (f64::INFINITY, None);
            for k in -290..=220 {
                let t = t0 + f64::from(k) * DT;
                let sim = DriveState { environment_start: MONDAY * 1000., ..state(&c, &journey, t, player) };
                let busy = k <= 180;
                if opposing {
                    traffic.update(&sim, if busy { &positions } else { &[] }, None);
                } else {
                    if !busy {
                        local.same.clear();
                    }
                    traffic.update_with_locals(&sim, &local, None);
                }
                let train = traffic.trains().iter().find(|r| r.id == id)
                    .unwrap_or_else(|| panic!("{number} {t:.3}초 점유 중 편성 누락"));
                assert_eq!(train.cars.len(), 7, "{number} {t:.3}");
                let (_, center) = traffic.run(id).unwrap();
                let room = (occupied - center) * path.forward - path.kind.formation_length() * 0.5 - c.half_train;
                if busy {
                    assert!(room >= 0., "{number} {t:.3}초 끝 칸과 {room:.3} m");
                    least = least.min(room);
                }
                if let Some(last) = previous.replace(center) {
                    let step = (center - last) * path.forward;
                    let planned = |t| intercity_position(&path.calls, path.forward, t).unwrap();
                    let limit = (planned(t) - planned(t - DT)).abs() + 0.108;
                    assert!((-1e-6..=limit).contains(&step), "{number} {t:.3}초 한 번에 {step:.3} m");
                    if busy && step.abs() < 1e-6 {
                        stopped += 1;
                    } else if !busy && step > 1e-6 {
                        first_move.get_or_insert(step);
                    }
                }
            }
            let first = first_move.expect("점유가 풀린 뒤 출발해야 한다");
            assert!(stopped > 5 && first <= 0.5 * DT * DT + 1e-6, "{number} 대기 {stopped}틱, 첫 움직임 {first:.4} m");
            println!("두정 {number} 전철 10량 점유, 최소 여유 {least:.3} m, 대기 {stopped}틱, 출발 {first:.4} m");
        }
    }

    /// 배치가 끝난 차량 중심선 사이의 거리. 각 차체의 두 끝과 선분 교차를 보고,
    /// 운행기의 점유 구간이나 제한 속도 계산을 다시 쓰지 않는다.
    fn spacing(c: &Course, a: &Train, b: &crate::scene::traffic::Shown) -> f64 {
        let mut least = f64::INFINITY;
        for car in &a.cars {
            let [x, y, z] = car.position;
            let (u, v) = car.rotation[1].sin_cos();
            let half = a.kind.lengths()[car.car] * 0.5;
            for metro in &b.cars {
                let [i, j, k] = metro.position;
                if (j - y).abs() >= 4.5 {
                    continue;
                }
                let (m, n) = metro.rotation[1].sin_cos();
                let length = c.length_of_car * 0.5;
                let (dx, dz) = (i - x, k - z);
                let det = (u * n - v * m).abs();
                if det > 0. && (dx * n - dz * m).abs() <= half * det && (dx * v - dz * u).abs() <= length * det {
                    return 0.;
                }
                let to = |dx: f64, dz: f64, s: f64, t: f64, h: f64| {
                    (dx * t - dz * s).hypot(((dx * s + dz * t).abs() - h).max(0.))
                };
                for end in [-1., 1.] {
                    least = least.min(to(dx + end * m * length, dz + end * n * length, u, v, half));
                    least = least.min(to(dx + end * u * half, dz + end * v * half, m, n, length));
                }
            }
        }
        least
    }

    /// 두정의 전철 정차 시각은 표에 있고 무궁화호의 두정 통과는 평택과 천안 사이의
    /// 보간이다. 같은 시각에 있다는 이유로 같은 축을 쓴다고 보지 않는다. 전철을
    /// 빼고 배치했을 때의 차체까지 견준다. 실제 열번에 어느 선로를 썼는지는 미상이다.
    #[test]
    fn dujeong_weekday_and_sunday_calls_keep_their_cars_apart() {
        use crate::scene::traffic::{Traffic, free_timetable};
        use crate::seoul::network::seoul_network;
        let data = db();
        let net = seoul_network(&data);
        let c = regular(&data, 1.);
        let journey = plan(&c, None);
        let station = stop(&c, "P168");
        let player = station - 760.;
        for (day, number, other, arr, dep) in [
            (1, "1279", "K1923", 50580., 50670.),
            (7, "1275", "K623", 31140., 31320.),
        ] {
            let read = |key: &str| crate::seoul::city::read(&format!("data/{key}")).ok();
            let table = free_timetable(&journey, &c, &net, read).unwrap();
            let mut metro = Traffic::new(&c, player, 0., Some(table));
            let mut traffic = IntercityTraffic::new(&c).unwrap();
            let (id, path) = member(&traffic, number);
            let when = crossing(&path, station);
            assert!((arr..dep).contains(&when));
            let wall = MONDAY - (if day == 1 { 0. } else { 86400. }) + when - 28.;
            let mut least = f64::INFINITY;
            let mut previous = None::<f64>;
            for k in 0..=280 {
                let elapsed = f64::from(k) * DT;
                let sim = DriveState { environment_start: wall * 1000., ..state(&c, &journey, elapsed, player) };
                let clock = intercity_clock(&sim);
                assert!(clock.day == day && (clock.time - when + 28. - elapsed).abs() < 0.001);
                metro.update(&c, None, player, elapsed, Some(wall + elapsed), None);
                let (index, local) = metro.same.iter().find(|(i, _)| metro.free_train(*i).is_some_and(|r| r.number == other))
                    .unwrap_or_else(|| panic!("{other} {:.3}초 선행 전철 누락", clock.time));
                assert_eq!(local.cars.len(), 10, "{other} {k}틱");
                traffic.update_with_locals(&sim, &metro, None);
                let shown = traffic.trains().iter().find(|r| r.id == id)
                    .unwrap_or_else(|| panic!("{number} {:.3}초 간선 열차 누락", clock.time));
                assert_eq!(shown.cars.len(), 7, "{number} {k}틱");
                let gap = spacing(&c, shown, local);
                assert!(gap.is_finite() && gap >= ABREAST, "{number} {other} {:.3}초 {gap:.3} m", clock.time);
                least = least.min(gap);
                let (_, at) = traffic.run(id).unwrap();
                if let Some(old) = previous.replace(at) {
                    let planned = |t| intercity_position(&path.calls, path.forward, t).unwrap();
                    let limit = (planned(clock.time) - planned(clock.time - DT)).abs() + 0.108;
                    assert!((-1e-6..=limit).contains(&(at - old)), "{number} {k}틱 {:.3} m", at - old);
                }
                if k == 280 {
                    let run = metro.free_train(*index).unwrap();
                    assert!(run.calls.iter().any(|q| q.arr == arr && q.dep == dep && (q.station - station).abs() < 1.));
                    assert!(local.motion.standing);
                    let mut empty = IntercityTraffic::new(&c).unwrap();
                    empty.update(&sim, &[], None);
                    let control = empty.trains().iter().find(|r| r.id == id).unwrap();
                    assert_eq!(control.cars.len(), 7);
                    assert!((empty.run(id).unwrap().1 - station).abs() < 0.01);
                    let without = spacing(&c, control, local);
                    assert!(without.is_finite());
                    if without < ABREAST {
                        assert!(at < station - c.half_train - path.kind.formation_length() / 2.);
                    }
                    println!("두정 {number} {other} {when:.3}초 281틱, 전철 제외 시 {without:.3} m, 최단 {least:.3} m, 정차점 앞 {:.3} m", station - at);
                }
            }
        }
    }

    /// 구간을 드나들 때도 대차는 같은 레일을 타고 시각표 보간의 진행량만큼 나아간다.
    /// 두정 북쪽은 본선, 천안 북쪽부터 승강장까지는 안쪽 두 선로의 기존 배치다.
    /// 서울 급행은 관찰자의 선형만 바꾼다. 사전 예약이나 신호를 덧붙이지 않는다.
    #[test]
    fn dujeong_and_cheonan_edges_keep_seven_cars_through_the_stop() {
        let data = db();
        for dir in [1., -1.] {
            for c in [regular(&data, dir), seoul_express(&data, dir)] {
                let journey = plan(&c, None);
                let kind = if crate::seoul::map::l1::is_limited(&c) { "급행" } else { "완행" };
                for number in ["1271", "1272"] {
                    for (code, mark) in [("P168", -1100.), ("P169", -460.), ("P169", -235.), ("P169", 0.)] {
                        let mut traffic = IntercityTraffic::new(&c).unwrap();
                        let (id, path) = member(&traffic, number);
                        let (way, lengths) = (path.forward, path.kind.lengths());
                        let tag = format!("{kind} {dir:+} {number} {code} {mark:+} m");
                        let target = stop(&c, code) + mark * dir;
                        let player = target - 425.;
                        let (start, ticks) = if mark == 0. {
                            let call = path.calls.iter().find(|q| !q.pass && (q.at - target).abs() < 0.01).unwrap();
                            (call.time - 25., 500)
                        } else {
                            let from = crossing(&path, target - 110. * way);
                            let to = crossing(&path, target + 110. * way);
                            (from - DT, ((to - from) / DT).ceil() as usize + 2)
                        };
                        let mut previous = None::<(f64, f64, Vec<[f64; 3]>)>;
                        let mut extreme = [f64::INFINITY, f64::NEG_INFINITY];
                        let (mut pairs, mut peak, mut largest_error) = (0, 0f64, 0f64);
                        for k in 0..=ticks {
                            let t = start + k as f64 * DT;
                            let sim = DriveState { environment_start: MONDAY * 1000., ..state(&c, &journey, t, player) };
                            let planned = intercity_position(&path.calls, way, t).unwrap();
                            traffic.update(&sim, &[], None);
                            let train = traffic.trains().iter().find(|r| r.id == id)
                                .unwrap_or_else(|| panic!("{tag} {t:.3}초 편성 누락"));
                            let (_, at) = traffic.run(id).unwrap();
                            assert!((at - planned).abs() < 0.01, "{tag} {t:.3}초 지연 {:.3} m", planned - at);
                            assert_eq!(train.cars.len(), 7, "{tag} {t:.3}초");
                            let travel = (at - target) * way;
                            extreme = [extreme[0].min(travel), extreme[1].max(travel)];
                            if mark == 0. && (100..=400).contains(&k) {
                                assert!(travel.abs() < 0.01, "{tag} {t:.3}초 정차점");
                                if k == 250 {
                                    assert!(train.doors == [1., 0.] || train.doors == [0., 1.], "{tag} 승강문 {:?}", train.doors);
                                }
                            }
                            let old = previous.replace((at, planned, train.cars.iter().map(|car| car.position).collect()));
                            let mut left = path.kind.formation_length() * 0.5;
                            for (j, car) in train.cars.iter().enumerate() {
                                assert_eq!(car.car, j, "{tag} {t:.3}초");
                                let length = lengths[j];
                                let center = at + (left - length * 0.5) * way;
                                left -= length;
                                // 새 표시 도우미로 스스로를 검증하지 않는다. 레일 양쪽 대차의 원좌표를 쓴다.
                                let rail = |d: f64| {
                                    let x = if code == "P168" {
                                        open_roads(&c, d).unwrap()[2 + usize::from(way * dir < 0.)][0]
                                    } else if way > 0. {
                                        siding_at(&c, d)
                                    } else {
                                        far_siding_at(&c, d)
                                    };
                                    c.place(d, x * c.layout_sign(d), 0.)
                                };
                                let (a, b) = (rail(center - length * 0.35), rail(center + length * 0.35));
                                let [x, y, z] = car.position;
                                let error = (x - (a.x + b.x) * 0.5).hypot(z - (a.z + b.z) * 0.5);
                                assert!(error < 0.05, "{tag} {t:.3}초 {j}번 칸 선로에서 {error:.3} m");
                                largest_error = largest_error.max(error);
                                if let Some((last, before, cars)) = &old {
                                    let delta = (at - *last) * way;
                                    let expected = (planned - *before) * way;
                                    assert!((delta - expected).abs() < 0.001, "{tag} {t:.3}초 진행량 {delta:.4} vs {expected:.4} m");
                                    let [a, b, e] = cars[j];
                                    let step = js::hypot(&[x - a, y - b, z - e]);
                                    assert!(step <= expected + 0.108, "{tag} {t:.3}초 {j}번 칸 {step:.3} m");
                                    peak = peak.max(step);
                                    pairs += 1;
                                }
                            }
                        }
                        assert_eq!(pairs, 7 * ticks);
                        let span = if mark == 0. { 1. } else { 110. };
                        assert!(extreme[0] <= -span && extreme[1] >= span, "{tag} {extreme:?}");
                        println!("{tag} {start:.3}초부터 {ticks}구간 {pairs}쌍, 최대 {peak:.3} m, 수평 이탈 최대 {largest_error:.3} m");
                    }
                }
            }
        }
    }
}
