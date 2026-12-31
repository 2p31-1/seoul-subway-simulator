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

/// 완행 하행과 상행 사이의 거리는 두정 남쪽에서 101 m까지 벌어진다.
/// 곡선 안쪽의 관찰차가 간 1 m는 바깥쪽 선로의 1 m와 다르다. 두 선로에 공통인
/// 세 단면(북쪽 건넘선 뒤 −500 m, 승강장, 두 선로가 다시 붙은 +1250 m)만 고정한다.
/// 신호와 시각표의 위치는 그대로 두고 배치할 때만 상행 선로의 길이로 옮긴다.
struct Lengths {
    first: f64,
    /// 관찰차 거리 0.5 m마다 상행 레일의 길이와 시각표상의 진행량을 누적한다.
    track: Vec<f64>,
    time: Vec<f64>,
}

impl Lengths {
    const STEP: f64 = 0.5;

    fn measure(c: &Course, station: f64) -> Self {
        let (north, south) = (500., 1250.);
        let before = if c.dir > 0. { north } else { south };
        let first = station - before;
        let mid = (before / Self::STEP) as usize;
        let end = ((north + south) / Self::STEP) as usize;
        let at = |i: usize| {
            let d = first + i as f64 * Self::STEP;
            let [x, y] = trunk_pair(c, d)[1];
            c.place(d, x * c.layout_sign(d), y)
        };
        let mut track = Vec::with_capacity(end + 1);
        let mut prev = at(0);
        track.push(0.);
        for i in 1..=end {
            let p = at(i);
            let length = js::hypot(&[p.x - prev.x, p.y - prev.y, p.z - prev.z]);
            track.push(track[i - 1] + length);
            prev = p;
        }
        // 두 고정점 사이의 길이 차만 분산한다. 고정점 양쪽에서 속도 비율은 1이다.
        let time = (0..=end).map(|i| {
            let (a, b) = if i <= mid { (0, mid) } else { (mid, end) };
            let change = track[b] - track[a] - (b - a) as f64 * Self::STEP;
            track[a] + (i - a) as f64 * Self::STEP + change * smoothstep(a as f64, b as f64, i as f64)
        }).collect();
        Self { first, track, time }
    }

    fn metres(&self, lengths: &[f64], d: f64) -> f64 {
        let distance = d - self.first;
        let end = lengths.len() - 1;
        if distance <= 0. {
            return distance;
        }
        let f = distance / Self::STEP;
        let i = f as usize;
        if i >= end {
            return lengths[end] + distance - end as f64 * Self::STEP;
        }
        mix(lengths[i], lengths[i + 1], f - i as f64)
    }

    fn position(&self, lengths: &[f64], metres: f64) -> f64 {
        let i = lengths.partition_point(|&p| p < metres);
        if i == 0 {
            return self.first + metres;
        }
        if i == lengths.len() {
            return self.first + (i - 1) as f64 * Self::STEP + (metres - lengths[i - 1]);
        }
        let f = (metres - lengths[i - 1]) / (lengths[i] - lengths[i - 1]);
        self.first + ((i - 1) as f64 + f) * Self::STEP
    }
}

fn lengths<'a>(c: &'a Course, path: &Path, d: f64, run: f64) -> Option<&'a Lengths> {
    // 상행의 d도 하행 기준 거리의 순서를 거꾸로 읽은 값이다(Lane::reference).
    // 관찰 방향이 바뀌어도 같은 상행에 적용하고 하행은 제 기준 거리를 유지한다.
    if path.forward * c.dir >= 0. || !d.is_finite() || !run.is_finite() {
        return None;
    }
    let [lo, hi] = limits(c, path)?;
    let station = if c.dir > 0. { lo + 1100. } else { hi - 1100. };
    let a = (d - station) * c.dir;
    let b = a + run * c.dir;
    if a.max(b) <= -500. || a.min(b) >= 1250. {
        return None;
    }
    Some(c.memo.peek(|| Lengths::measure(c, station)))
}

/// 시각표의 위치를 상행 차체 중심이 놓일 단면으로 바꾼다.
pub(super) fn rail(c: &Course, path: &Path, d: f64) -> f64 {
    let Some(q) = lengths(c, path, d, 0.) else { return d };
    q.position(&q.track, q.metres(&q.time, d))
}

/// 점유 중인 실제 단면을 시각표의 위치로 되돌린다.
pub(super) fn clock(c: &Course, path: &Path, d: f64) -> f64 {
    let Some(q) = lengths(c, path, d, 0.) else { return d };
    q.position(&q.time, q.metres(&q.track, d))
}

/// 실제 단면에서 앞뒤 대차까지 차체 길이만큼 기존 레일을 따라간다.
pub(super) fn along(c: &Course, path: &Path, d: f64, run: f64) -> f64 {
    let Some(q) = lengths(c, path, d, run) else { return d + run };
    q.position(&q.track, q.metres(&q.track, d) + run)
}

/// No change to entry or the visibility limit. Use the same rail
/// coordinate and half-length as the bogies of the leading coach.
pub(super) fn nose_in_window(c: &Course, path: &Path, at: f64, half: f64, edge: f64) -> bool {
    c.dir > 0. && path.forward > 0. && limits(c, path).is_some()
        && c.nearest(at).stop.code == "P168"
        && along(c, path, rail(c, path, at), half) >= edge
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
                local.same.push((0, body.clone()));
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
                        if stopped == 1 {
                            use crate::scene::wayside::cross_section;
                            // 앞차의 후미와 간선의 선두를 실제 차체의 회전으로 구한다.
                            let end = |p: [f64; 3], yaw: f64, offset: f64| {
                                cross_section(&c, p[0] - yaw.sin() * offset, p[2] - yaw.cos() * offset, occupied).0
                            };
                            let a = train.cars.first().unwrap();
                            let b = body.cars.last().unwrap();
                            let front = end(a.position, a.rotation[1], path.kind.lengths()[0] * 0.5);
                            let rear = end(b.position, b.rotation[1], -c.length_of_car * 0.5);
                            let gap = spacing(&c, train, &body);
                            let track = measured(&c, !opposing, front, rear) * ((rear - front) * path.forward).signum();
                            println!("두정 {number} 정차 시 차체 최단 {gap:.5} m 선로 여유 {track:.5} m, 앞끝 {:.4} 뒤끝 {:.4}", front - occupied, rear - occupied);
                            assert!(gap.is_finite() && gap >= BEFORE && track >= BEFORE, "{number} 차체 {gap:.5} 선로 {track:.5}");
                        }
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
    /// 긴 경사에서 멀리 떨어진 두 편성도 고도차와 무관하게 모든 쌍을 수평으로 잰다.
    fn spacing(c: &Course, a: &Train, b: &crate::scene::traffic::Shown) -> f64 {
        let mut least = f64::INFINITY;
        for car in &a.cars {
            assert!(car.position.iter().all(|q| q.is_finite()) && car.rotation[1].is_finite());
            let [x, _, z] = car.position;
            let (u, v) = car.rotation[1].sin_cos();
            let half = a.kind.lengths()[car.car] * 0.5;
            for metro in &b.cars {
                assert!(metro.position.iter().all(|q| q.is_finite()) && metro.rotation[1].is_finite());
                let [i, _, k] = metro.position;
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
            let mut last_level = None;
            let mut level_pairs = 0;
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
                let mut level = 0;
                let mut dy = [f64::INFINITY, 0f64];
                for car in &shown.cars {
                    for metro in &local.cars {
                        let h = (car.position[1] - metro.position[1]).abs();
                        dy = [dy[0].min(h), dy[1].max(h)];
                        if h < 4.5 { level += 1; }
                    }
                }
                level_pairs += level;
                let changed = last_level.replace(level > 0) != Some(level > 0);
                if changed || k == 5 || k == 280 {
                    println!("두정 {number} {other} {:.3}초 수평 70쌍 최단 {gap:.4} m 고도차 {dy:.4?} m 4.5 m 미만 {level}쌍", clock.time);
                    println!("{number} xyz {:.4?}", shown.cars.iter().map(|q| q.position).collect::<Vec<_>>());
                    println!("{other} xyz {:.4?}", local.cars.iter().map(|q| q.position).collect::<Vec<_>>());
                }
                assert!(gap.is_finite() && gap >= ABREAST, "{number} {other} {:.3}초 {gap:.3} m", clock.time);
                least = least.min(gap);
                let (_, at) = traffic.run(id).unwrap();
                if k == 0 && number == "1279" {
                    // The new K1923 run has opened enough room by −28 s.
                    // Check the whole gap on this same first frame.
                    let centre = metro.scene_runs().find(|r| r.0 == Some("K1923") && !r.1 && !r.4).unwrap().2;
                    let planned = intercity_position(&path.calls, path.forward, clock.time).unwrap();
                    let keep = c.half_train + path.kind.formation_length() / 2. + BEFORE;
                    assert!((at - planned).abs() < 1e-5 && at - player >= keep && centre - at >= keep,
                        "−28 s: player={player} guest={at} planned={planned} K1923={centre}");
                    assert!(gap >= BEFORE);
                }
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
                    println!("두정 {number} {other} 누적 수평 19670쌍, 고도차 4.5 m 미만 {level_pairs}쌍");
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

    /// 좌표 변환표와 별개로, 양 끝 사이의 레일을 25 cm 이하 간격으로 다시 잰다.
    fn measured(c: &Course, down: bool, first: f64, last: f64) -> f64 {
        let point = |d: f64| {
            let [x, y] = trunk_pair(c, d)[usize::from(!down)];
            c.place(d, x * c.layout_sign(d), y)
        };
        let n = ((last - first).abs() * 4.).ceil().max(1.) as usize;
        let mut prev = point(first);
        let mut length = 0.;
        for j in 1..=n {
            let p = point(first + (last - first) * j as f64 / n as f64);
            length += js::hypot(&[p.x - prev.x, p.y - prev.y, p.z - prev.z]);
            prev = p;
        }
        length
    }

    #[test]
    fn dujeong_distances_return_to_the_clock_and_follow_the_actual_rail() {
        let data = db();
        for dir in [1., -1.] {
            let c = regular(&data, dir);
            let traffic = IntercityTraffic::new(&c).unwrap();
            let station = stop(&c, "P168");
            for number in ["1271", "1272"] {
                let (_, path) = member(&traffic, number);
                let down = path.forward * dir > 0.;
                let (mut round, mut error, mut shift) = (0f64, 0f64, 0f64);
                for i in -1020..=2520 {
                    let offset = f64::from(i) / 2.;
                    let d = station + offset * dir;
                    let real = rail(&c, &path, d);
                    round = round.max((clock(&c, &path, real) - d).abs());
                    shift = shift.max((real - d).abs());
                    if down || !(-500. ..1250.).contains(&offset) || i == 0 {
                        assert!((real - d).abs() < 1e-6);
                    }
                    for run in [-100., 100.] {
                        let end = along(&c, &path, real, run);
                        if down {
                            assert!((end - (d + run)).abs() < 1e-6 && (clock(&c, &path, d) - d).abs() < 1e-6);
                        }
                        round = round.max((along(&c, &path, end, -run) - real).abs());
                    }
                }
                if !down {
                    assert!(shift > 1., "{dir} {number} 바깥 선로를 거치지 않음");
                    for mark in [-350., -100., 0., 300., 420., 500., 700., 800., 1100.] {
                        let d = station + mark * dir;
                        for run in [-100., -23.5, 19.58, 100.] {
                            let end = along(&c, &path, d, run);
                            error = error.max((measured(&c, down, d, end) - run.abs()).abs());
                        }
                    }
                }
                assert!(round <= 0.01 && error <= 0.01, "{dir} {number} 왕복 {round:.6} m 실측 {error:.6} m");
                println!("두정 {dir:+} {number} 투영 차이 {shift:.4} m, 왕복 오차 {round:.6} m, 선로 거리 오차 {error:.6} m");
            }
        }
    }

    /// 평일 K1923의 직산 출발과 두정 도착 사이에 1279편을 관찰한다.
    /// 앞 전철과 관찰차 사이에 일곱 칸이 못 들어가는 순간부터 보는 경우와
    /// 그 전에 접근한 경우를 구분한다. 관찰차는 전철 출발 뒤에만 출발한다.
    #[test]
    fn an_approaching_train_stays_behind_the_observer_when_the_first_gap_is_too_short() {
        use crate::scene::traffic::{Traffic, free_timetable};
        use crate::seoul::network::seoul_network;
        let data = db();
        let net = seoul_network(&data);
        let c = regular(&data, 1.);
        let journey = plan(&c, None);
        let station = stop(&c, "P168");
        let eye = station - 760.;
        // At −28 s the complete train now fits in front (checked in
        // dujeong_weekday_and_sunday_calls_keep_their_cars_apart). At
        // −38 s K1923 has not yet cleared enough road. A train already
        // held behind us must also stay behind when the gap opens.
        const SHORT: i32 = 38;
        for before in [SHORT, 70] {
            let read = |key: &str| crate::seoul::city::read(&format!("data/{key}")).ok();
            let table = free_timetable(&journey, &c, &net, read).unwrap();
            let mut metro = Traffic::new(&c, eye, 0., Some(table));
            let mut guests = IntercityTraffic::new(&c).unwrap();
            let (id, path) = member(&guests, "1279");
            let index = guests.paths().iter().position(|p| p.number == "1279").unwrap();
            let start = crossing(&path, station) - f64::from(before);
            let half = path.kind.formation_length() * 0.5;
            let needed = 2. * (c.half_train + half + BEFORE);
            let mut last = None::<(f64, f64, Vec<[f64; 3]>)>;
            let mut closest = f64::INFINITY;
            let mut first = None;
            let (mut ticks, mut stopped, mut alongside, mut checked) = (0, 0, 0, false);
            let mut approach = None::<(f64, f64, bool)>;
            let mut crossed = None;
            let mut delayed_entry = 0;
            let mut acceleration = None::<f64>;
            let mut jerk = 0_f64;
            let mut seen_merge = false;
            let mut seen_edge = false;
            let mut retained = 0;
            let mut exited = 0;
            let mut offscreen = 0;
            let mut reentered = 0;
            let mut farthest = (0_f64, 0_f64, 0_f64);
            let mut last_tick = 0.;
            let mut history = vec![];
            for i in 0..=(before + 112) * 10 {
                let elapsed = f64::from(i) * DT;
                let t = start + elapsed;
                let sec = (t - 50671.).max(0.);
                let player = eye + 0.25 * sec * sec;
                let sim = DriveState { environment_start: (MONDAY + start) * 1000., speed: sec * 0.5,
                    ..state(&c, &journey, elapsed, player) };
                metro.update(&c, None, player, elapsed, Some(MONDAY + t), None);
                guests.update_with_locals(&sim, &metro, None);
                assert!(!guests.conflicts.contains(&index), "{before}초 전부터 {t:.3}초 점유 충돌");
                let scheduled = intercity_position(&path.calls, path.forward, t).unwrap();
                // 감속은 표시 창 바깥에서 시작된다. 시각표나 선두가 먼저 들어와도
                // 위치 계산이 한 번이라도 빠지면 아직 접근 중이라고 볼 수 없다.
                let mut measured = guests.shared_positions.iter().filter(|(n, _)| *n == index);
                let real = measured.next().unwrap_or_else(|| panic!("{t:.3}초 실위치 없음")).1;
                assert!(measured.next().is_none());
                let at = real.at;
                let v = real.late.map_or_else(|| {
                    let next = intercity_position(&path.calls, path.forward, t + DT).unwrap();
                    (next - scheduled) / DT
                }, |p| p.v);
                let centre_inside = at >= player - 440.;
                // On this southbound main the longitudinal coordinate
                // increases with the train. Use the measured formation
                // length, independently of the product's visibility code.
                let nose = at + half;
                let keep = last.is_some() && !centre_inside && nose >= player - 440.;
                let inside = centre_inside || keep;
                let gap = player - at - c.half_train - half;
                assert!(gap >= BEFORE - 1e-6, "{t:.3}초 자차 뒤 여유 {gap:.5}");
                if crossed.is_some() && player - at > farthest.0 {
                    farthest = (player - at, player - nose, t);
                }
                last_tick = t;
                let train = guests.trains().iter().find(|v| v.id == id);
                let run = guests.run(id);
                let sample = (t, scheduled - player, at - player, at - scheduled, v, at + half - player, inside);
                assert!(at.is_finite() && v.is_finite() && v >= 0. && at < player, "{sample:?}");
                assert_eq!(inside, train.is_some(), "{sample:?}");
                assert_eq!(inside, run.is_some(), "{sample:?}");
                if let Some((old, prior, braking)) = approach {
                    assert!((-0.060001..=0.050001).contains(&(v - prior)), "{sample:?} {prior}");
                    let step = at - old;
                    // 원표의 벽시계 반올림은 최대 한 틱의 1/100000 이내로 대조한다.
                    let delta = if braking { 1e-6 } else { 1e-5 };
                    assert!((-delta..=DT * prior.max(v) + delta).contains(&step), "{sample:?} {step}");
                    if braking && !centre_inside {
                        assert!((step - DT * (prior + v) * 0.5).abs() <= DT.powi(3) / 12. + 1e-6);
                    }
                }
                approach = Some((at, v, real.late.is_some()));
                if real.late.is_some() {
                    let held = guests.fellows.iter().find(|(n, _)| *n == index).unwrap().1;
                    assert_eq!((held.at, held.late.unwrap().v), (at, v));
                    if let Some(prior) = acceleration.replace(held.late.unwrap().a) {
                        jerk = jerk.max((held.late.unwrap().a - prior).abs() / DT);
                        assert!(jerk <= 1. + 1e-6, "{t:.3}초 1279 jerk={jerk}");
                    }
                } else {
                    acceleration = None;
                    assert!((scheduled - at).abs() < 1e-5);
                }
                if !inside && crossed.is_none() && scheduled >= player - 440. {
                    assert!(real.late.is_some() && at + half >= player - 440.);
                    delayed_entry += 1;
                }
                if inside && crossed.is_none() {
                    crossed = Some(history.len());
                }
                history.push(sample);
                let Some(train) = train else {
                    assert!(at < player - 440. && (!keep && (last.is_none() || nose < player - 440.)),
                        "{before}초 전부터 {t:.3}초 편성 누락");
                    if crossed.is_some() {
                        if last.take().is_some() {
                            exited += 1;
                            println!("DUJEONG_EXIT t={t:.6} centre={:.6} nose={:.6} v={v:.6}", at - player, nose - player);
                        }
                        offscreen += 1;
                    }
                    continue;
                };
                if last.is_none() && exited > reentered {
                    assert!(centre_inside);
                    reentered += 1;
                    println!("DUJEONG_REENTRY t={t:.6} centre={:.6} nose={:.6} v={v:.6}", at - player, nose - player);
                }
                retained += usize::from(keep);
                ticks += 1;
                assert_eq!(train.cars.len(), 7);
                assert_eq!(run.unwrap().1, at);
                closest = closest.min(gap);
                if let Some((_, local)) = metro.same.iter().find(|(index, _)| metro.free_train(*index).is_some_and(|r| r.number == "K1923")) {
                    if !local.cars.is_empty() {
                        alongside += 1;
                        let least = spacing(&c, train, local);
                        assert!(least >= ABREAST, "{t:.3}초 K1923 {least:.3} m");
                        if before == 70 && (t - 50685.185).abs() < 0.005 {
                            use crate::scene::wayside::cross_section;
                            let lead = &train.cars[0];
                            let [x, _, z] = lead.position;
                            let yaw = lead.rotation[1];
                            let end = path.kind.lengths()[0] * 0.5;
                            let front = cross_section(&c, x - yaw.sin() * end, z - yaw.cos() * end, at).0;
                            assert!(keep && at < player - 440. && front >= player - 440.);
                            assert_eq!(local.cars.len(), 10);
                            println!("DUJEONG_EDGE t={t:.6} centre={:.6} nose={:.6} front={:.6} v={v:.6} gap={gap:.6} pairs=70 nearest={least:.6}",
                                at - player, nose - player, front - player);
                            seen_edge = true;
                        }
                        if before == 70 && (t - 50681.385).abs() < 0.005 {
                            let (_, _, centre, speed, _) = metro.scene_runs().find(|r| r.0 == Some("K1923") && !r.1 && !r.4).unwrap();
                            let room = centre - c.half_train - at - half;
                            assert_eq!(local.cars.len(), 10);
                            assert!(speed > 0. && v > 0. && room >= BEFORE && least >= BEFORE);
                            println!("DUJEONG_MERGE t={t:.6} pairs=70 room={room:.5} nearest={least:.5} local={speed:.6} guest={v:.6} jerk={jerk:.6}");
                            seen_merge = true;
                        }
                    }
                }
                if i == (before - SHORT) * 10 || i == (before - 28) * 10 {
                    let (local_id, local) = metro.same.iter().find(|(id, _)| metro.free_train(*id).unwrap().number == "K1923").unwrap();
                    let row = metro.free_train(*local_id).unwrap();
                    let due = crate::seoul::service::counterpart(&row.calls, t, false).unwrap();
                    let available = c.on_the_way(due.at, false) - player;
                    let (_, _, centre, speed, _) = metro.scene_runs().find(|r| r.0 == Some("K1923") && !r.1 && !r.4).unwrap();
                    let actual = centre - player;
                    assert_eq!((train.cars.len(), local.cars.len()), (7, 10));
                    let least = spacing(&c, train, local);
                    assert!(least >= ABREAST);
                    println!("두정 K1923/1279 {before}초 전부터 {t:.3}초 전철 간격 예정 {available:.3} m 실제 {actual:.3} m, 필요 {needed:.3} m, 간선 원표 {:.3} m 실제 {:.3} m, 70쌍 최소 {least:.4} m", scheduled - station, at - station);
                    // A fresh view at −38 s finds K1923 in front. A continuous
                    // view from −70 s has already reserved the driver's block:
                    // K1923 must still be behind it, never jump through the cab.
                    if before == SHORT {
                        assert!((actual - available).abs() < 1e-5);
                    } else {
                        let gap = -actual - 2. * c.half_train;
                        assert!((20. ..20.01).contains(&gap) && speed.abs() < 1e-6 && local.open() == 0.);
                    }
                    if i == (before - SHORT) * 10 {
                        assert!(available > 0. && available < needed && scheduled > player && at < player);
                        checked = true;
                    } else {
                        assert!(checked && available >= needed && scheduled > player && at < player);
                    }
                }
                let held = guests.fellows.iter().find(|(n, _)| *n == index).unwrap().1;
                let v = held.late.unwrap().v;
                if let Some((d, speed, ref old)) = last {
                    let delta = at - d;
                    assert!((-0.060001..=0.050001).contains(&(v - speed)), "{t:.3}초 {speed:.5} -> {v:.5}");
                    assert!((-1e-6..=DT * speed.max(v) + 1e-6).contains(&delta), "{t:.3}초 이동 {delta:.6}");
                    if sec == 0. && delta.abs() < 1e-7 {
                        stopped += 1;
                    } else if sec > 0. && delta > 1e-7 {
                        first.get_or_insert(delta);
                    }
                    for (j, car) in train.cars.iter().enumerate() {
                        assert_eq!(car.car, j);
                        let [x, y, z] = car.position;
                        let step = js::hypot(&[x - old[j][0], y - old[j][1], z - old[j][2]]);
                        assert!(step < delta + 0.108, "{t:.3}초 {j}칸 {step:.4}m");
                    }
                }
                last = Some((at, v, train.cars.iter().map(|q| q.position).collect()));
            }
            let entry = crossed.unwrap();
            assert_eq!(entry + ticks + offscreen, history.len());
            assert_eq!(history.len(), ((before + 112) * 10 + 1) as usize);
            assert_eq!(exited - reentered, usize::from(last.is_none()));
            println!("DUJEONG_WINDOW start=-{before} last={last_tick:.6} samples={} drawn={ticks} held={retained} exited={exited} offscreen={offscreen} reentered={reentered} max_behind={:.6} beyond_edge={:.6} nose_behind={:.6} at={:.6} jerk={jerk:.6}",
                history.len(), farthest.0, (farthest.0 - 440.).max(0.), farthest.1, farthest.2);
            if before == 70 {
                assert!(seen_merge && seen_edge && retained > 0);
                let nominal = history.iter().position(|p| p.1 >= -440.).unwrap();
                assert!(0 < nominal && nominal < entry && delayed_entry == entry - nominal);
                for &(t, plan, actual, diff, speed, head, visible) in &history[nominal - 1..=entry + 1] {
                    println!("DUJEONG_ENTRY t={t:.6} plan={plan:.6} actual={actual:.6} diff={diff:.6} speed={speed:.6} head={head:.6} shown={visible}");
                }
            } else {
                assert_eq!((entry, delayed_entry), (0, 0));
            }
            println!("두정 K1923/1279 시작 −{before}초 {ticks}틱, 전철과 같이 {alongside}틱, 자차 뒤 최소 {closest:.5} m 정지 {stopped}틱 첫 이동 {first:.6?} m");
            assert!(checked && ticks >= 1400 && stopped > 100 && alongside >= 281);
            assert!(first.is_some_and(|s| s > 0. && s <= PULL * DT * DT * 0.5 + 1e-6));
        }
    }

    /// 본차를 각 표본 200 m 뒤에 세우면 시각표 그대로는 330틱에 자차와 겹친다.
    /// 이 범위에선 전철이 따로 보이지 않았다. 선행·맞은편 전철은 별도 검사한다.
    #[test]
    fn dujeong_preserves_the_train_on_all_eight_views_of_the_standing_driver() {
        use crate::scene::traffic::{Traffic, CarPose as LocalCar, Shown, free_timetable};
        use crate::seoul::network::seoul_network;
        let data = db();
        let net = seoul_network(&data);
        let mut failures = vec![];
        let mut exposed = 0;
        for dir in [1., -1.] {
            let c = regular(&data, dir);
            let st = stop(&c, "P168");
            let journey = plan(&c, None);
            for number in ["1271", "1272"] {
                for mark in [-595., 300.] {
                    let desc = format!("{dir:+} {number} {mark:+} m");
                    let mut traffic = IntercityTraffic::new(&c).unwrap();
                    let (id, path) = member(&traffic, number);
                    let TrainId::Road(index) = id else { unreachable!() };
                    let target = st + mark * dir;
                    let player = target - 200.;
                    let half = path.kind.formation_length() * 0.5;
                    let start = crossing(&path, target) - 9.;
                    let read = |key: &str| crate::seoul::city::read(&format!("data/{key}")).ok();
                    let table = free_timetable(&journey, &c, &net, read).unwrap();
                    let mut local = Traffic::new(&c, player, 0., Some(table));
                    let mut own = Shown::default();
                    let count = (2. * c.half_train / c.length_of_car).round() as usize;
                    assert_eq!(count, 10);
                    for car in 0..count {
                        let f = c.frame(c.car(player, car as f64));
                        own.cars.push(LocalCar { car, position: [f.x, f.y, f.z], rotation: [f.pitch, f.yaw, f.roll], wire: 0. });
                    }
                    let mut last = None::<(f64, f64, Vec<[f64; 3]>)>;
                    let (mut risk, mut missing, mut blocked, mut apart, mut stopped) = (0, 0, 0, 0, 0);
                    let (mut jump, mut reverse, mut sudden, mut other, mut pairs) = (0, 0, 0, 0, 0);
                    let (mut least, mut peak, mut dv) = (f64::INFINITY, 0f64, 0f64);
                    let mut samples = vec![];
                    for k in 0..=180 {
                        let elapsed = DT * f64::from(k);
                        let t = start + elapsed;
                        let sim = DriveState { environment_start: (MONDAY + start) * 1000., ..state(&c, &journey, elapsed, player) };
                        let scheduled = position_on_day(&path.calls, path.forward, path.days, intercity_clock(&sim)).unwrap();
                        // 보정 전 표본과 같이 원래 중심에서 편성 양끝까지 1 m마다 잰다.
                        let n = (2. * half).ceil() as usize;
                        let overlap = (0..=n).any(|j| {
                            let d = scheduled - half + 2. * half * j as f64 / n as f64;
                            let end = ((d - player).abs() - c.half_train).max(0.);
                            if end >= ABREAST { return false; }
                            let [x, y] = point(&traffic.roads, &c, &path, d).unwrap();
                            y.abs() < 4.5 && c.frame(d).onto(x * c.layout_sign(d)).hypot(end) < ABREAST
                        });
                        risk += usize::from(overlap);
                        local.update(&c, None, player, elapsed, Some(MONDAY + t), None);
                        other += usize::from(!local.other.cars.is_empty() || !local.passing.cars.is_empty()
                            || local.same.iter().any(|(_, t)| !t.cars.is_empty()));
                        traffic.update_with_locals(&sim, &local, None);
                        blocked += usize::from(traffic.conflicts.contains(&index));
                        let Some(train) = traffic.trains().iter().find(|tr| tr.id == id && tr.cars.len() == 7) else {
                            missing += 1;
                            last = None;
                            continue;
                        };
                        let gap = spacing(&c, train, &own);
                        least = least.min(gap);
                        apart += usize::from(gap < ABREAST);
                        let (_, at) = traffic.run(id).unwrap();
                        let held = traffic.fellows.iter().find(|(n, _)| *n == index).and_then(|(_, f)| f.late);
                        let v = held.map_or_else(|| {
                            let next = intercity_position(&path.calls, path.forward, t + DT).unwrap();
                            (next - scheduled).abs() / DT
                        }, |f| f.v);
                        if k <= 1 || k == 180 { samples.push((at - player, v)); }
                        let old = last.replace((at, v, train.cars.iter().map(|car| car.position).collect()));
                        if let Some((before, speed, cars)) = old {
                            let delta = (at - before) * path.forward;
                            reverse += usize::from(delta < -1e-6);
                            stopped += usize::from(delta.abs() < 1e-6);
                            dv = dv.max((speed - v).abs());
                            sudden += usize::from(!(-0.06001..=0.05001).contains(&(v - speed))
                                || delta > speed.max(v) * DT + 1e-5);
                            for (j, q) in train.cars.iter().enumerate() {
                                assert_eq!(q.car, j);
                                let [x, y, z] = q.position;
                                let step = js::hypot(&[x - cars[j][0], y - cars[j][1], z - cars[j][2]]);
                                jump += usize::from(step > speed.max(v) * DT + 0.108);
                                peak = peak.max(step);
                                pairs += 1;
                            }
                        }
                    }
                    exposed += risk;
                    println!("두정 본차 {desc} {start:.3}초 위험 {risk}틱·다른 전철 {other}틱, 누락 {missing}·충돌 {blocked}·겹침 {apart}·역행 {reverse}·속도급변 {sudden}·비약 {jump}, {pairs}쌍, 정지 {stopped}틱, 거리 {least:.4} m, 최대 {peak:.4} m, 속도차 {dv:.5}, 처음·다음·끝 {samples:.4?}");
                    let expected = if path.forward < 0. { 0 } else if number == "1271" { 82 } else { 83 };
                    if missing + blocked + apart + jump + reverse + sudden != 0 || pairs != 1260 || risk != expected
                        || !least.is_finite() || risk > 0 && (stopped == 0 || least < BEFORE)
                    {
                        failures.push(desc);
                    }
                }
            }
        }
        assert!(failures.is_empty() && exposed == 330, "{failures:?}, {exposed}틱");
    }
}
