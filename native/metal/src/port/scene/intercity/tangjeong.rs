//! 아산의 저상 승강장부터 배방까지, 전철과 같은 진로를 쓸 수 있는 장항선 일반열차.
//! 위치를 읽는 부분만 담당한다. 실제 선로 점유·간격은 편성 전체를 놓는 쪽에서 확인한다.
use super::*;

/// 시각표에는 아산·온양온천이 연이어 나온다. 두 정차점 사이에 정차역을
/// 추가하거나 승강장이 다른 갈래로 바뀐 경우에는 이 구간을 적용하지 않는다.
pub(super) fn limits(c: &Course, path: &Path) -> Option<[f64; 2]> {
    if c.line.code != "K1S" || path.via_gm || path.forward.abs() != 1. {
        return None;
    }
    struct Section(Option<[f64; 3]>);
    let find = || {
        let stop = |code: &str| c.stations.iter().find(|s| s.stop.code == code);
        let (a, t, b, o) = (stop("P172")?, stop("P173")?, stop("P174")?, stop("P176")?);
        if a.siding.as_deref() != Some("outer") || t.siding.is_some() || b.siding.as_deref() != Some("inner")
            || ![a.d, t.d, b.d, o.d].windows(2).all(|w| (w[1] - w[0]) * c.dir > 0.)
        {
            return None;
        }
        Some([a.d, b.d, o.d])
    };
    let [asan, baebang, onyang] = c.memo.peek(|| Section(find())).0?;
    let [from, to] = if path.forward * c.dir > 0. { [asan, onyang] } else { [onyang, asan] };
    let through = path.calls.windows(2).any(|w| {
        !w[0].pass && !w[1].pass && w[0].at == from && w[1].at == to && w[0].time < w[1].time
    });
    through.then_some([asan.min(baebang), asan.max(baebang)])
}

/// Roads::road와 같은 원래 선형. 아산의 저상 선로와 배방의 바깥 선로를
/// 탕정까지 연장하지 않는다. 반대 방향은 진행 쪽의 선로를 대칭 복사하지 않는다.
pub(super) fn point(roads: &Roads, c: &Course, path: &Path, d: f64) -> Option<[f64; 2]> {
    let [from, to] = limits(c, path)?;
    if !(from..=to).contains(&d) {
        return None;
    }
    // 아산 남쪽 +469 m에서 저상선이 합쳐진 뒤 탕정까지는 짧은 굴 안에도
    // 전철 본선 두 가닥이 이어진다. 별도 선로를 찾는 Roads::road는 굴에서 None이다.
    let station = c.nearest(d);
    let main = || if path.forward > 0. { 0. } else { gap_at(c, d) };
    let x = match station.stop.code.as_str() {
        "P173" => main(),
        "P172" if c.tunnel(d) => {
            use crate::scene::turnout::{far_turnout_end, turnout_end};
            let ends = [turnout_end(c, station, c.dir), far_turnout_end(c, station, c.dir)];
            if ends.iter().any(|&end| (d - end) * c.dir <= 0.) {
                return None;
            }
            main()
        }
        "P172" | "P174" if !c.tunnel(d) => if path.forward > 0. { siding_at(c, d) } else { far_siding_at(c, d) },
        _ => return None,
    };
    Some([x, roads.level(c, path, d)])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seoul::intercity_schedule::tests::{plan, state};
    use crate::seoul::network::{Database, departure, seoul_express};
    use std::sync::Arc;

    fn at(c: &Course, code: &str) -> f64 {
        c.stations.iter().find(|s| s.stop.code == code).unwrap().d
    }

    fn crossing(path: &Path, target: f64) -> f64 {
        let (mut lo, mut hi) = (path.calls.first().unwrap().time, path.calls.last().unwrap().time);
        for _ in 0..36 {
            let t = (lo + hi) * 0.5;
            let d = intercity_position(&path.calls, path.forward, t).unwrap();
            if (d - target) * path.forward < 0. { lo = t } else { hi = t }
        }
        lo
    }

    #[test]
    fn asan_and_baebang_keep_the_original_roads_for_the_janghang_trains() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        for (dir, limited) in [(1., false), (-1., false), (1., true), (-1., true)] {
            let c = if limited {
                seoul_express(&db, dir)
            } else {
                let first = if dir > 0. { 0 } else { db.route("K1S").stops.len() - 1 };
                let (journey, tracks) = departure(&db, "K1S", first, dir, None, None);
                Arc::new(Course::new(&journey.line, dir, &tracks))
            };
            let (a, b) = (at(&c, "P172"), at(&c, "P174"));
            let (low, high) = (a.min(b), a.max(b));
            let roads = Roads::new(&c);
            // 이미 있는 선형을 비교하는 검사 전용 조회다. 실제 배치와 점유에는 쓰지 않는다.
            let reference = Roads { room: f64::NEG_INFINITY, ..roads };
            let mut ways = [0; 2];
            let mut samples = 0;
            let mut bore = 0;
            for p in intercity_paths(&c, &ROWS, None) {
                let Some(train) = p.row().filter(|r| r.line == "장항선") else {
                    assert!(limits(&c, &p).is_none(), "{}", p.number);
                    continue;
                };
                assert!(train.stops.windows(2).any(|s| matches!((s[0].0, s[1].0), ("아산", "온양온천") | ("온양온천", "아산"))));
                assert_eq!(limits(&c, &p), Some([low, high]), "{}", p.number);
                ways[usize::from(p.forward < 0.)] += 1;
                for d in [low - 0.01, high + 0.01] {
                    assert!(point(&roads, &c, &p, d).is_none());
                }
                for d in [low, at(&c, "P173"), high] {
                    let x = reference.road(&c, &p, d, false).unwrap();
                    assert_eq!(point(&roads, &c, &p, d), Some([x, reference.level(&c, &p, d)]));
                }
                if !matches!(p.number, "1271" | "1272") {
                    continue;
                }
                let mut detour = p.clone();
                detour.via_gm = true;
                assert!(limits(&c, &detour).is_none());
                let mut stopping = p.clone();
                let i = stopping.calls.iter().position(|q| q.at == a).unwrap();
                let t = stopping.calls[i].time;
                let mut calls = stopping.calls.to_vec();
                calls.insert(i + usize::from(dir * p.forward > 0.), Call { at: at(&c, "P173"), time: t + dir * p.forward, pass: false });
                stopping.calls = Calls::new(calls, stopping.kind);
                assert!(limits(&c, &stopping).is_none());
                // 두 목과 원래 선로의 이음도 같은 2 m 간격으로 대조한다.
                for d in js::upto(low - 8., high + 8., 2.) {
                    let raw = reference.road(&c, &p, d, false);
                    if c.tunnel(d) {
                        assert!(raw.is_none());
                        let x = if p.forward > 0. { 0. } else { gap_at(&c, d) };
                        assert!(crate::scene::wayside::any_axis(&c, d, |rail| rail == x));
                        assert!(!roads.walled_off(&c, d, x));
                        assert_eq!(point(&roads, &c, &p, d), Some([x, roads.level(&c, &p, d)]));
                        bore += 1;
                    } else if (low..=high).contains(&d) {
                        let old = raw.unwrap();
                        assert_eq!(point(&roads, &c, &p, d), Some([old, reference.level(&c, &p, d)]), "{} {dir:+} {d}", p.number);
                    } else {
                        assert_eq!(roads.axis(&c, &p, d), Some(raw.unwrap()));
                    }
                    samples += 1;
                }
            }
            println!("TANG_ROAD dir={dir:+} express={limited} ways={ways:?} samples={samples} bore={bore} ends={low:.3}/{high:.3}");
            assert_eq!(ways, [9, 9]);
            assert!(bore > 0);
        }
    }

    // 0.1초 간격으로 앞차와 맞은편을 한 편성씩 확인한다. 점유자가 없는 대조군으로
    // 시각표 계산값을 바꾸지 않고, 미리 주입한 차체 대신 실제 배치 결과를 읽는다.
    #[test]
    fn free_janghang_trains_cross_tangjeong_on_time_with_every_car() {
        const MONDAY: f64 = 1_798_383_600.;
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        for c in db.trunk("K1S") {
            let journey = plan(&c, None);
            let roads = Roads::new(&c);
            let (a, mid) = (at(&c, "P172"), at(&c, "P173"));
            let tunnel: Vec<_> = js::upto(a.min(mid), a.max(mid), 2.).filter(|&d| c.tunnel(d)).collect();
            let opposite = if c.dir > 0. { "1272" } else { "1271" };
            for (run, mid, site) in [
                ("1271", mid, "P173"), ("1272", mid, "P173"),
                (opposite, tunnel[0], "portal-a"), (opposite, *tunnel.last().unwrap(), "portal-b"),
            ] {
                let mut traffic = IntercityTraffic::new(&c).unwrap();
                let index = traffic.paths().iter().position(|p| p.number == run).unwrap();
                let path = traffic.paths()[index].clone();
                let way = path.forward;
                let at_time = |t| intercity_position(&path.calls, way, t).unwrap();
                let lo = crossing(&path, mid);
                let half = path.kind.formation_length() / 2.;
                let start = lo - 1.;
                // 같은 방향은 첫 시점부터 뒤차 선두와 이 편성 꼬리 사이에 400 m 넘게 둔다.
                let player = if way > 0. { at_time(start) - half - c.half_train - 415. } else { mid - c.half_train - 75. };
                let mut previous: Vec<CarPose> = vec![];
                let mut peak = 0f64;
                for tick in 0..=20 {
                    let elapsed = f64::from(tick) * 0.1;
                    let sim = DriveState { environment_start: (MONDAY + start) * 1000., ..state(&c, &journey, elapsed, player) };
                    let centre = position_on_day(&path.calls, way, path.days, intercity_clock(&sim)).unwrap();
                    traffic.update(&sim, &[], None);
                    let id = TrainId::Road(index);
                    let (_, drawn) = traffic.run(id).unwrap_or_else(|| panic!("{run} {way:+} {tick} {centre}"));
                    assert!((drawn - centre).abs() < 1e-6, "{run} {way:+} {tick} {drawn} {centre}");
                    let cars = &traffic.trains().iter().find(|r| r.id == id).unwrap().cars;
                    assert_eq!(cars.len(), 7);
                    let mut left = half;
                    let speed = |t: f64| (at_time(t + 0.1) - at_time(t - 0.1)).abs() / 0.2;
                    let t = start + elapsed;
                    let allowed = 0.1 * speed(t).max(speed(t - 0.1)) + 0.5 * 1.6 * 0.01 + 0.10;
                    for (i, &len) in path.kind.lengths().iter().enumerate() {
                        let ca = centre + way * (left - len / 2.);
                        left -= len;
                        let pin = |d: f64| {
                            let x = if way > 0. { 0. } else { gap_at(&c, d) };
                            c.place(d, x * c.layout_sign(d), roads.level(&c, &path, d))
                        };
                        let [a, b] = [pin(ca - len * 0.35 * way), pin(ca + len * 0.35 * way)];
                        let dist = |[x, y, z]: [f64; 3]| {
                            let [u, v, w] = cars[i].position;
                            js::hypot(&[u - x, v - y, w - z])
                        };
                        assert_eq!(cars[i].car, i);
                        assert!(dist([(a.x + b.x) * 0.5, (a.y + b.y) * 0.5, (a.z + b.z) * 0.5]) < 1e-5);
                        if tick > 0 {
                            let step = dist(previous[i].position);
                            assert!(step <= allowed, "{run} {way:+} {tick} {i} {step} {allowed}");
                            peak = peak.max(step);
                        }
                    }
                    previous.clone_from(cars);
                }
                println!("TANG_FREE run={run} dir={:+} site={site} way={way:+} time={lo:.3} ticks=21 pairs=20 cars=140 peak={peak:.6}", c.dir);
            }
        }
    }

    /// 정지한 자차가 탕정을 차지하면 같은 선로 뒤의 무궁화호가 대기한다.
    /// 자차가 0.8 m/s²로 출발할 때도 제동·정차 중 보이던 편성 그대로 따라온다.
    #[test]
    fn janghang_waits_for_the_stopped_local_then_follows_it_from_rest() {
        const MONDAY: f64 = 1_798_383_600.;
        const DT: f64 = 0.1;
        const EPS: f64 = 1e-6;
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        for c in db.trunk("K1S") {
            let journey = plan(&c, None);
            let mid = at(&c, "P173");
            let mut traffic = IntercityTraffic::new(&c).unwrap();
            let run = if c.dir > 0. { "1271" } else { "1272" };
            let index = traffic.paths().iter().position(|p| p.number == run).unwrap();
            let path = traffic.paths()[index].clone();
            assert_eq!(path.forward, 1.);
            let id = TrainId::Road(index);
            let half = path.kind.formation_length() / 2.;
            let start = crossing(&path, mid) - 28.;
            let mut previous: Option<(f64, f64)> = None;
            let mut braked = 0;
            let mut parked = 0;
            let mut pairs = 0;
            let mut resumed = 0;
            let mut closest = f64::INFINITY;
            let mut first = 0.;
            let mut last = vec![];
            for tick in 0..=520 {
                let dt = f64::from(tick) * DT;
                let moving = (dt - 42.).max(0.);
                let player = mid + 0.4 * moving.powi(2);
                let sim = DriveState {
                    speed: 0.8 * moving,
                    environment_start: (MONDAY + start) * 1000.,
                    ..state(&c, &journey, dt, player)
                };
                let scheduled = position_on_day(&path.calls, path.forward, path.days, intercity_clock(&sim)).unwrap();
                traffic.update(&sim, &[], None);
                let Some((_, centre)) = traffic.run(id) else {
                    assert!(previous.is_none() && scheduled < mid - c.half_train - half - BEFORE,
                        "{run} missing {dt} plan={scheduled} player={player} previous={previous:?}");
                    continue;
                };
                let cars = &traffic.trains().iter().find(|t| t.id == id).unwrap().cars;
                assert_eq!(cars.len(), path.kind.lengths().len());
                let room = player - c.half_train - centre - half;
                assert!(room >= BEFORE - EPS, "{run} {dt} clearance={room}");
                closest = closest.min(room);
                let fellow = traffic.fellows.iter().find(|f| f.0 == index).unwrap().1;
                let v = fellow.late.unwrap().v;
                assert!(v >= 0. && (centre - fellow.at).abs() < EPS);
                if let Some((here, old)) = previous {
                    let step = centre - here;
                    let dv = v - old;
                    assert!((-0.6 * DT - EPS..=PULL * DT + EPS).contains(&dv), "{run} {dt} dv={dv}");
                    // 가속도가 감소하면 적분한 거리가 양 끝 속도의 사다리꼴보다
                    // 길다. 저크 절댓값 1 m/s³에서 두 값의 차는 DT³/12까지다.
                    let error = (step - (v + old) * DT / 2.).abs();
                    assert!(step >= -EPS && error <= DT.powi(3) / 12. + EPS, "{run} {dt} dx={step} old={old} v={v}");
                    if dv < -EPS { braked += 1 }
                    if moving == 0. && v < EPS && old < EPS {
                        assert!(step.abs() < EPS);
                        parked += 1;
                    }
                    if moving > 0. && step > EPS {
                        assert!(parked > 0);
                        resumed += 1;
                        if resumed == 1 {
                            first = step;
                            assert!(step <= PULL * DT * DT / 2. + EPS, "{run} restarted {step}");
                        }
                        if resumed == 2 {
                            assert!(step <= 1.5 * PULL * DT * DT + EPS);
                        }
                    }
                    for (i, before) in last.iter().enumerate() {
                        let [x, y, z]: [f64; 3] = *before;
                        let [u, w, r] = cars[i].position;
                        assert_eq!(cars[i].car, i);
                        let jump = js::hypot(&[u - x, w - y, r - z]);
                        assert!(jump <= v.max(old) * DT + 0.5 * 1.6 * DT * DT + 0.1, "{run} {dt} car={i} jump={jump}");
                    }
                    pairs += 1;
                }
                last.clear();
                last.extend(cars.iter().map(|p| p.position));
                previous = Some((centre, v));
            }
            println!("TANG_WAIT run={run} dir={:+} pairs={pairs} cars={} min_room={closest:.6} braked={braked} stopped={parked} release={first:.6} moving={resumed}", c.dir, pairs * 7);
            assert!(braked > 0 && parked > 0 && resumed >= 2);
        }
    }

    /// 선로별 점유 대조. 월요일 1275의 탕정 통과 추정 시각에 K628은 반대편에 정차한다.
    /// 같은 시각과 시점에서 전철을 읽었을 때와 읽지 않았을 때의 실제 배치 결과를 비교한다.
    #[test]
    fn tangjeong_dwell_on_the_opposite_road_keeps_both_trains_present() {
        use crate::scene::traffic::{Traffic, free_timetable};
        use crate::seoul::network::{departure_course, seoul_network};
        const MONDAY: f64 = 1_798_383_600.;
        let read = |file: &str| crate::seoul::city::read(&format!("data/{file}")).ok();
        let db = Database::read(&read("seoul.json").unwrap()).unwrap();
        let net = seoul_network(&db);
        let origin = db.route("K1S").stops.iter().position(|st| st.code == "P173").unwrap();
        let (journey, c) = departure_course(&db, "K1S", origin, 1., None, None);
        let mid = at(&c, "P173");
        let player = mid - 330.;
        let mut locals = Traffic::new(&c, player, 0., Some(free_timetable(&journey, &c, &net, read).unwrap()));
        let mut guest = IntercityTraffic::new(&c).unwrap();
        let mut control = IntercityTraffic::new(&c).unwrap();
        let index = guest.paths().iter().position(|p| p.number == "1275").unwrap();
        let p = guest.paths()[index].clone();
        assert_eq!(p.forward, 1.);
        let id = TrainId::Road(index);
        let start = crossing(&p, mid) - 1.;
        let mut closest = f64::INFINITY;
        let mut pairs = 0;
        let mut comparable = 0;
        for tick in 0..=20 {
            let elapsed = f64::from(tick) * 0.1;
            let sim = DriveState { environment_start: (MONDAY + start) * 1000., ..state(&c, &journey, elapsed, player) };
            locals.update(&c, None, player, elapsed, Some(MONDAY + start + elapsed), None);
            let mut near = locals.scene_runs().filter(|r| r.1 && (r.2 - player).abs() <= 480.);
            let (name, _, d, v, interval) = near.next().unwrap();
            assert_eq!((name, v, interval), (Some("K628"), 0., false));
            assert!(near.next().is_none());
            assert_eq!(c.nearest(d).stop.code, "P173");
            let metro = &locals.other;
            assert!(metro.updated && metro.motion.standing);
            assert_eq!(metro.motion.station, c.nearest(d).index);
            assert_eq!(metro.cars.len(), 10);
            control.update(&sim, &[], None);
            guest.update_with_locals(&sim, &locals, None);
            let planned = position_on_day(&p.calls, p.forward, p.days, intercity_clock(&sim)).unwrap();
            for traffic in [&control, &guest] {
                let (_, centre) = traffic.run(id).unwrap();
                assert!((centre - planned).abs() < 1e-6);
                assert_eq!(traffic.trains().iter().filter(|t| t.id == id).count(), 1);
            }
            let plain = &control.trains().iter().find(|t| t.id == id).unwrap().cars;
            let cars = &guest.trains().iter().find(|t| t.id == id).unwrap().cars;
            assert_eq!(cars.len(), 7);
            assert_eq!(cars, plain);
            comparable += cars.len();
            // 두 편성의 전 칸을 길이와 공통 여유 폭의 평면 직사각형으로 보고
            // 각 칸의 진행·가로 양축에 투영한다. 카메라 가시성은 여기서 판정하지 않는다.
            let axes = |yaw: f64| {
                let (x, z) = yaw.sin_cos();
                [[x, z], [z, -x]]
            };
            let dot = |[x, z]: [f64; 2], [u, w]: [f64; 2]| x * u + z * w;
            for (i, car) in cars.iter().enumerate() {
                assert_eq!(car.car, i);
                let [x, _, z] = car.position;
                let a = axes(car.rotation[1]);
                let len = p.kind.lengths()[i];
                for m in &metro.cars {
                    let b = axes(m.rotation[1]);
                    let [u, _, w] = m.position;
                    let apart = |axis| {
                        let span = |q: [[f64; 2]; 2], length: f64| {
                            (dot(axis, q[0]).abs() * length + dot(axis, q[1]).abs() * ABREAST) / 2.
                        };
                        dot(axis, [x - u, z - w]).abs() - span(a, len) - span(b, c.length_of_car)
                    };
                    let margin = a.into_iter().chain(b).map(apart).fold(f64::NEG_INFINITY, f64::max);
                    assert!(margin > 0., "{tick} car={i} metro={} margin={margin}", m.car);
                    closest = closest.min(margin);
                    pairs += 1;
                }
            }
        }
        println!("TANG_BOTH dir=+1 run=1275 local=K628 crossing={:.3} ticks=21 control_ticks=21 cars={comparable} pairs={pairs} min_margin={closest:.6}", start + 1.);
        assert_eq!((comparable, pairs), (147, 1470));
    }

    /// 표시 담당 경계는 아산과 배방의 역 중심이다. 경계 안팎에서 양 대차가
    /// 원래 레일을 읽는지, 아산만 정차하는지 실제 갱신 결과를 0.1초마다 대조한다.
    #[test]
    fn whole_janghang_trains_cross_both_section_edges_on_the_original_clock() {
        const MONDAY: f64 = 1_798_383_600.;
        const DT: f64 = 0.1;
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let mut bad = Vec::new();
        let mut cases = 0;
        for c in db.trunk("K1S") {
            let journey = plan(&c, None);
            let roads = Roads::new(&c);
            for run in ["1271", "1272"] {
                let mut traffic = IntercityTraffic::new(&c).unwrap();
                let index = traffic.paths().iter().position(|p| p.number == run).unwrap();
                let p = traffic.paths()[index].clone();
                let id = TrainId::Road(index);
                let way = p.forward;
                let position = |t: f64| intercity_position(&p.calls, way, t).unwrap();
                let speed = |t: f64| (position(t + DT) - position(t - DT)).abs() / (2. * DT);
                let distance = |a: [f64; 3], b: [f64; 3]| js::hypot(&[a[0] - b[0], a[1] - b[1], a[2] - b[2]]);
                for code in ["P172", "P174"] {
                    let edge = at(&c, code);
                    let player = edge - 425.;
                    let start = (crossing(&p, edge - way * 110.) / DT).floor() as i32;
                    let end = (crossing(&p, edge + way * 110.) / DT).ceil() as i32;
                    assert!((position(start as f64 * DT) - edge) * way <= -110.);
                    assert!((position(end as f64 * DT) - edge) * way >= 110.);
                    let mut last: Option<[[[f64; 3]; 3]; 7]> = None;
                    let (mut stopped, mut open, mut pairs, mut straddled) = (0, 0, 0, 0);
                    let (mut missing, mut wrong, mut jump, mut rate) = (0, 0, 0, 0);
                    let (mut peak, mut error) = (0f64, 0f64);
                    for tick in start..=end {
                        let t = tick as f64 * DT;
                        let sim = DriveState { environment_start: MONDAY * 1000., ..state(&c, &journey, t, player) };
                        let planned = position_on_day(&p.calls, way, p.days, intercity_clock(&sim)).unwrap();
                        traffic.update(&sim, &[], None);
                        let Some((_, centre)) = traffic.run(id) else {
                            missing += 1;
                            last = None;
                            continue;
                        };
                        let train = traffic.trains().iter().find(|r| r.id == id).unwrap();
                        if train.cars.len() != 7 {
                            missing += 1;
                            last = None;
                            continue;
                        }
                        error = error.max((centre - planned).abs());
                        if (centre - planned).abs() > 1e-6 { rate += 1 }
                        if (centre - edge).abs() < 1e-6 && speed(t) < 1e-6 { stopped += 1 }
                        if train.opened().is_some() { open += 1 }
                        let mut left = p.kind.formation_length() / 2.;
                        let mut current = [[[0.; 3]; 3]; 7];
                        let mut inside = 0;
                        for (i, &length) in p.kind.lengths().iter().enumerate() {
                            let d = centre + way * (left - length / 2.);
                            left -= length;
                            // 기존 room 판정도 통과하는 저상선·대피선 구내만 본다.
                            let mut pin = |x: f64| {
                                let side = roads.axis(&c, &p, x).unwrap_or_else(|| panic!("{run} {code} {t} old axis {}", x - edge));
                                let y = roads.level(&c, &p, x);
                                if let Some(q) = point(&roads, &c, &p, x) {
                                    inside += 1;
                                    assert_eq!(q, [side, y]);
                                }
                                c.place(x, side * c.layout_sign(x), y)
                            };
                            let span = 0.35 * length * way;
                            let (a, b) = (pin(d - span), pin(d + span));
                            let car = train.cars[i];
                            let expected = pose(i, &a, &b, way);
                            let off = distance(car.position, expected.position);
                            if car.car != i || off > 1e-5 || distance(car.rotation, expected.rotation) > 1e-6 {
                                wrong += 1;
                            }
                            current[i] = [car.position, [a.x, a.y, a.z], [b.x, b.y, b.z]];
                        }
                        if inside > 0 && inside < 14 { straddled += 1 }
                        if let Some(previous) = last {
                            let limit = DT * speed(t - DT).max(speed(t)) + 0.5 * 1.6 * DT * DT + 0.10;
                            for (a, b) in previous.into_iter().flatten().zip(current.into_iter().flatten()) {
                                let step = distance(a, b);
                                if step > limit {
                                    if jump == 0 { println!("TANG_EDGE_JUMP {run} {code} t={t:.1} step={step:.5} limit={limit:.5}") }
                                    jump += 1;
                                }
                                peak = peak.max(step);
                            }
                            pairs += 1;
                        }
                        last = Some(current);
                    }
                    println!("TANG_EDGE run={run} dir={:+} site={code} ticks={} pairs={pairs} cars={} straddled={straddled} stopped={stopped} open={open} missing={missing} wrong={wrong} rate={rate} max_error={error:.6} jump={jump} peak={peak:.6}", c.dir, end - start + 1, 7 * pairs);
                    let dwell = if code == "P172" { stopped > 0 && open > 0 } else { stopped == 0 && open == 0 };
                    if missing + wrong + jump + rate > 0 || !dwell || straddled == 0 || pairs != end - start {
                        bad.push((run, code, c.dir));
                    }
                    cases += 1;
                }
            }
        }
        assert_eq!(cases, 8);
        assert!(bad.is_empty(), "{bad:?}");
    }

    /// 같은 선로를 공유하는 탕정. 2 m 선형 검사와 달리 시간표 두 벌과 실제
    /// Traffic, IntercityTraffic을 같은 시각으로 갱신한다. 3D 시야 상자나 GPU 판독은 하지 않는다.
    #[test]
    fn tangjeong_replays_the_24_free_run_views_with_their_original_car_transitions() {
        use crate::scene::traffic::{Traffic, free_timetable};
        use crate::seoul::network::{departure_course, seoul_network};
        use crate::seoul::service::{counterpart, free_trains, read_runs, runs_file};
        use std::collections::BTreeSet;

        const MONDAY: f64 = 1_798_383_600.; // 2026-12-28 00:00 KST
        let read = |file: &str| crate::seoul::city::read(&format!("data/{file}")).ok();
        let db = Database::read(&read("seoul.json").unwrap()).unwrap();
        let net = seoul_network(&db);
        let origin = db.route("K1S").stops.iter().position(|st| st.code == "P173").unwrap();
        // 기존 양일 기록. 방향, 열번(1271, 1272), 역(P172, P173, P174) 순.
        // 시야·무점유·무점유 시야 표시·표시·전량·일부·소실·등장.
        const VIEWS: [[usize; 8]; 12] = [
            [131, 44, 19, 106, 40, 73, 7, 0], [131, 44, 0, 0, 0, 0, 0, 0], [131, 44, 44, 91, 41, 73, 0, 7],
            [122, 122, 98, 98, 41, 71, 0, 7], [120, 120, 0, 0, 0, 0, 0, 0], [122, 122, 85, 85, 43, 67, 7, 0],
            [134, 134, 96, 96, 40, 73, 7, 0], [127, 127, 0, 0, 0, 0, 0, 0], [123, 123, 98, 98, 41, 73, 0, 7],
            [128, 47, 47, 91, 41, 71, 0, 7], [123, 42, 0, 0, 0, 0, 0, 0], [119, 42, 17, 94, 43, 67, 7, 0],
        ];
        // The same views with the jerk-limited schedule. The train
        // spends a different number of frames in the camera frustum.
        const FITTED: [[usize; 8]; 12] = [
            [130, 44, 19, 105, 40, 73, 7, 0], [131, 44, 0, 0, 0, 0, 0, 0], [131, 44, 44, 91, 41, 73, 0, 7],
            [127, 127, 101, 101, 40, 75, 0, 7], [120, 120, 0, 0, 0, 0, 0, 0], [120, 120, 84, 84, 43, 67, 7, 0],
            [133, 133, 95, 95, 40, 73, 7, 0], [127, 127, 0, 0, 0, 0, 0, 0], [123, 123, 98, 98, 41, 73, 0, 7],
            [135, 46, 46, 94, 40, 75, 0, 7], [123, 42, 0, 0, 0, 0, 0, 0], [119, 42, 17, 94, 43, 67, 7, 0],
        ];
        let mut rows = 0;
        let mut original = [0_usize; 8];
        let mut fitted = [0_usize; 8];
        let mut fixed = [0_usize; 2];
        let mut waits = [0_usize; 2];
        let mut remaining = [0_usize; 2];
        let mut mismatch = 0;
        let mut old_cars = Vec::<CarPose>::new();
        let ridden = |roads: &Roads, c: &Course, path: &Path, d| {
            if rides_the_mains(c) && path.forward > 0. { roads.same_road(c, path, d) } else { roads.axis(c, path, d) }
        };
        for dir in [1., -1.] {
            let (journey, c) = departure_course(&db, "K1S", origin, dir, None, None);
            let station = |code: &str| c.stations.iter().find(|s| s.stop.code == code).unwrap().d;
            let mut locals = Traffic::new(&c, station("P173"), 0., Some(free_timetable(&journey, &c, &net, read).unwrap()));
            let mut express = IntercityTraffic::new(&c).unwrap();
            let roads = Roads::new(&c);
            let bare = Roads { room: f64::NEG_INFINITY, ..roads };
            for (day, midnight) in [(0., MONDAY), (1., MONDAY + 6. * 86400.)] {
                let runs = read_runs(&read(&runs_file("K1S", day)).unwrap(), "K1S").unwrap();
                for number in ["1271", "1272"] {
                    let index = express.paths().iter().position(|p| p.number == number).unwrap();
                    let path = express.paths()[index].clone();
                    let reverse = path.forward < 0.;
                    let local = free_trains(&runs, &c.line, dir, origin, &c.track, reverse);
                    let half = path.kind.formation_length() / 2.;
                    let at = |t| intercity_position(&path.calls, path.forward, t).unwrap();
                    // 탕정에서 양쪽으로 처음 표시를 허용하는 단면과 탕정 정차점.
                    let transition = |code: &str| {
                        let (mid, out) = (station("P173"), station(code));
                        js::through(0., (out - mid).abs(), 2.)
                            .map(|s| mid + s * (out - mid).signum())
                            .find(|d| ridden(&roads, &c, &path, *d).is_some())
                    };
                    for (site, spot) in [("P172", transition("P172")), ("P173", Some(station("P173"))), ("P174", transition("P174"))] {
                        let spot = spot.unwrap_or_else(|| panic!("{dir:+} {day} {number} {site} no_transition"));
                        let time = |name: &str| path.row().unwrap().stops.iter().find(|r| r.0 == name).unwrap().1;
                        let (a, b) = (time("아산"), time("온양온천"));
                        let crossing_time = |position: &dyn Fn(f64) -> f64| {
                            let (mut lo, mut hi) = (a.min(b), a.max(b));
                            for _ in 0..36 {
                                let t = (lo + hi) * 0.5;
                                if (position(t) - spot) * path.forward < 0. { lo = t } else { hi = t }
                            }
                            lo
                        };
                        let lo = crossing_time(&at);
                        let player = spot - c.half_train - 75.;
                        let eye = c.frame(c.shift(player, c.half_train - 1.5));
                        let in_view = |[x, y, z]: [f64; 3]| {
                            let dist = js::hypot(&[x - eye.x, y - eye.y - 3.1, z - eye.z]);
                            dist <= 120. && (x - eye.x) * eye.dx + (z - eye.z) * eye.dz > dist * 30_f64.to_radians().cos()
                        };
                        let static_view = |centre: f64| {
                            let mut left = half;
                            let mut expected = false;
                            // 비교군은 구형의 양 대차가 모두 정적 간격을 통과한 칸이다.
                            // 같은 진행의 전철·간선 근접이 없던 24구도에서만 원기록과 대조한다.
                            let mut old = Vec::with_capacity(7);
                            for (i, &len) in path.kind.lengths().iter().enumerate() {
                                let d = centre + path.forward * (left - len / 2.);
                                left -= len;
                                let Some(x) = ridden(&bare, &c, &path, d) else { continue };
                                let p = c.place(d, x * c.layout_sign(d), roads.level(&c, &path, d));
                                expected |= in_view([p.x, p.y, p.z]);
                                let pin = |q: f64| {
                                    let side = ridden(&roads, &c, &path, q)?;
                                    Some(c.place(q, side * c.layout_sign(q), roads.level(&c, &path, q)))
                                };
                                let span = len * 0.35 * path.forward;
                                if let (Some(a), Some(b)) = (pin(d - span), pin(d + span)) {
                                    old.push(pose(i, &a, &b, path.forward));
                                }
                            }
                            (expected, old)
                        };
                        // Replay the old static mask independently with the
                        // original 15 s half-dwell and 40 s ramps on this one
                        // nonstop leg. No historic position drives the scene.
                        let pair = path.calls.windows(2).find(|w| w[0].time == a.min(b) && w[1].time == a.max(b)).unwrap();
                        let historical = |time: f64| {
                            let t = (time - pair[0].time - 15.).max(0.);
                            let u = (pair[1].time - 15. - time).max(0.);
                            let duration = pair[1].time - pair[0].time - 70.;
                            let progress = if t < 40. { t * t / 80. } else if u < 40. { duration - u * u / 80. } else { t - 20. };
                            pair[0].at + (pair[1].at - pair[0].at) * progress / duration
                        };
                        let base = crossing_time(&historical) - 8.;
                        let mut reference = [0_usize; 8];
                        let mut prior = Vec::new();
                        for tick in 0..=160 {
                            let centre = historical(base + f64::from(tick) * 0.1);
                            let (expected, cars) = static_view(centre);
                            let open = expected && (reverse || (centre - player).abs() >= half + c.half_train + 20.);
                            let seen = cars.iter().any(|p| in_view(p.position));
                            let missing = |src: &[CarPose], dst: &[CarPose]| tick != 0 && src.iter().any(|p|
                                in_view(p.position) && !dst.iter().any(|q| p.car == q.car));
                            let flags = [expected, open, seen && open, seen, cars.len() == 7,
                                !cars.is_empty() && cars.len() < 7, missing(&prior, &cars), missing(&cars, &prior)];
                            for (total, hit) in reference.iter_mut().zip(flags) { *total += usize::from(hit); }
                            prior = cars;
                        }
                        let (mut raw, mut shown, mut zone, mut clear, mut clear_shown) = (0, 0, 0, 0, 0);
                        let (mut driver, mut book, mut live, mut other) = (0, 0, 0, 0);
                        let (mut full, mut partial, mut loss, mut gain, mut visible) = (0, 0, 0, 0, 0);
                        let mut names = BTreeSet::new();
                        let mut previous: Vec<CarPose> = vec![];
                        let mut closest = f64::INFINITY;
                        old_cars.clear();
                        let (mut old_full, mut old_partial, mut old_visible, mut old_clear) = (0, 0, 0, 0);
                        let (mut held, mut stopped, mut lost, mut recovered, mut paused) = (false, 0, 0, 0, 0);
                        let (mut conflict_steps, mut jumps, mut matched) = (0, 0, 0);
                        let mut events = vec![];
                        let mut other_visible = 0;
                        for tick in 0..=160 {
                            let elapsed = f64::from(tick) * 0.1;
                            let t = lo - 8. + elapsed;
                            let sim = DriveState { environment_start: (midnight + lo - 8.) * 1000., ..state(&c, &journey, elapsed, player) };
                            let clock = intercity_clock(&sim);
                            let centre = position_on_day(&path.calls, path.forward, path.days, clock).unwrap();
                            locals.update(&c, None, player, elapsed, Some(midnight + t), None);
                            express.update_with_locals(&sim, &locals, None);
                            conflict_steps += usize::from(express.conflicts.contains(&index));
                            let waiting = express.fellows.iter().find(|f| f.0 == index)
                                .and_then(|f| f.1.late).is_some_and(|late| late.waits && late.v < 1e-6);
                            stopped += usize::from(waiting);
                            let current = express.trains().iter().find(|r| r.id == TrainId::Road(index))
                                .map_or(&[][..], |r| r.cars.as_slice());
                            let near = |d: f64| (centre - d).abs() < half + c.half_train + 20.;
                            let driver_here = !reverse && near(player);
                            // 같은 방향의 원표 후보도 센다. 플레이어 곁이라는 이유로 장면이 생략한 편성이 있을 수 있다.
                            let mut booked = false;
                            for train in &local {
                                let Some(row) = counterpart(&train.calls, t, reverse) else { continue };
                                let d = c.on_the_way(row.at, reverse);
                                closest = closest.min((centre - d).abs());
                                if near(d) {
                                    names.insert(train.number.clone());
                                    booked = true;
                                }
                            }
                            let present = locals.scene_runs().any(|(_, back, d, _, _)| back == reverse && near(d));
                            let conflict = express.paths().iter().enumerate().any(|(i, p)| {
                                i != index && p.forward == path.forward && to_janghang(&c, p)
                                    && position_on_day(&p.calls, p.forward, p.days, clock).is_some_and(|d|
                                        (d - centre).abs() < half + p.kind.formation_length() / 2. + 20.)
                            });
                            driver += usize::from(driver_here);
                            book += usize::from(booked);
                            live += usize::from(present);
                            other += usize::from(conflict);
                            raw += usize::from(ridden(&bare, &c, &path, centre).is_some());
                            shown += usize::from(ridden(&roads, &c, &path, centre).is_some());
                            let (expected, old) = static_view(centre);
                            let seen = current.iter().any(|p| in_view(p.position));
                            let open = expected && !(driver_here || booked || present || conflict);
                            let was_seen = old.iter().any(|p| in_view(p.position));
                            old_full += usize::from(old.len() == 7);
                            old_partial += usize::from(!old.is_empty() && old.len() < 7);
                            old_visible += usize::from(was_seen);
                            old_clear += usize::from(was_seen && open);
                            zone += usize::from(expected);
                            clear += usize::from(open);
                            clear_shown += usize::from(open && seen);
                            visible += usize::from(seen);
                            full += usize::from(current.len() == path.kind.lengths().len());
                            partial += usize::from(!current.is_empty() && current.len() < path.kind.lengths().len());
                            other_visible += usize::from(!locals.other.cars.is_empty());
                            if tick != 0 {
                                let missing = |a: &[CarPose], b: &[CarPose]| a.iter().any(|p| in_view(p.position) && !b.iter().any(|q| p.car == q.car));
                                loss += usize::from(missing(&previous, current));
                                gain += usize::from(missing(current, &previous));
                                let speed = |s: f64| (at(s + 0.1) - at(s - 0.1)).abs() / 0.2;
                                let bound = 0.1 * speed(t - 0.1).max(speed(t)) + 0.5 * 1.6 * 0.01 + 0.10;
                                let step = |a: &CarPose, b: &CarPose| {
                                    let delta: [f64; 3] = std::array::from_fn(|k| b.position[k] - a.position[k]);
                                    js::hypot(&delta)
                                };
                                for a in &previous {
                                    if let Some(b) = current.iter().find(|q| q.car == a.car) {
                                        matched += 1;
                                        if !(step(a, b) <= bound) { jumps += 1 }
                                    }
                                }
                                // 원래 보이던 칸의 전후에 같은 차호가 있어야 한다. 차호가 이어져도
                                // 정지한 자차 뒤에서 기다리며 보이지 않는 경우는 따로 센다.
                                for (k, (src, dst)) in [(&old_cars, &old), (&old, &old_cars)].into_iter().enumerate() {
                                    let Some(car) = src.iter().find(|a| in_view(a.position) && !dst.iter().any(|b| b.car == a.car)) else { continue };
                                    let key = |a: &&CarPose| a.car == car.car;
                                    let both = previous.iter().find(key).zip(current.iter().find(key));
                                    let class = match both {
                                        Some((a, b)) if step(a, b) <= bound && in_view(if k == 0 { a.position } else { b.position }) => {
                                            fixed[k] += 1;
                                            recovered += 1;
                                            "shown"
                                        }
                                        Some((a, b)) if step(a, b) <= bound && held && waiting => {
                                            waits[k] += 1;
                                            paused += 1;
                                            "wait"
                                        }
                                        _ => {
                                            remaining[k] += 1;
                                            lost += 1;
                                            "unresolved"
                                        }
                                    };
                                    events.push((tick, k, car.car, class));
                                }
                            }
                            old_cars = old;
                            held = waiting;
                            previous.clear();
                            previous.extend_from_slice(current);
                        }
                        let before = [zone, clear, old_clear, old_visible, old_full, old_partial, events.iter().filter(|e| e.1 == 0).count(), events.iter().filter(|e| e.1 == 1).count()];
                        for (total, n) in original.iter_mut().zip(reference) { *total += n; }
                        for (total, n) in fitted.iter_mut().zip(before) { *total += n; }
                        println!("TANG_REPLAY dir={dir:+} day={day} run={number} site={site} old={before:?} events={events:?} shown={recovered} held={paused} unresolved={lost} stopped={stopped} conflict={conflict_steps} jumps={jumps} matched={matched}");
                        let key = usize::from(dir < 0.) * 6 + usize::from(number == "1272") * 3
                            + match site { "P172" => 0, "P173" => 1, "P174" => 2, _ => unreachable!() };
                        assert_eq!(reference, VIEWS[key], "historic {dir:+} {day} {number} {site}");
                        mismatch += usize::from(before != FITTED[key] || full != 161 || matched != 1120 || book + live + other + loss + gain + conflict_steps + jumps > 0);
                        println!("TANG_VIEW dir={dir:+} day={day} run={number} site={site} relative={:.3} at={lo:.3} ticks=161 raw={raw} allow={shown} near={zone} visible={visible} free={clear} free_visible={clear_shown} full={full} partial={partial} loss={loss} gain={gain} driver={driver} booked={book} live={live} guest={other} min_local={closest:.2} trains={names:?} facing_ticks={other_visible}", (spot - station(site)) * dir);
                        assert_eq!(raw, 161);
                        if site == "P173" {
                            assert!(zone > 0);
                            rows += 1;
                        }
                    }
                }
            }
        }
        println!("TANG_TOTAL old={original:?} fitted={fitted:?} shown={fixed:?} wait={waits:?} unresolved={remaining:?} mismatch={mismatch}");
        assert_eq!(rows, 8);
        assert_eq!(original, [3022, 2022, 1008, 1518, 660, 1136, 56, 56]);
        assert_eq!(fitted, [3038, 2024, 1008, 1524, 656, 1152, 56, 56]);
        assert_eq!((fixed, waits), ([56, 28], [0, 28]));
        assert_eq!(remaining, [0, 0]);
        assert_eq!(mismatch, 0);
    }
}
