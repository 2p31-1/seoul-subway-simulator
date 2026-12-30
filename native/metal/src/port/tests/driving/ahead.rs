//! 서울 급행이 본선에서 간선열차를 만날 때의 신호. 신호는 급행과 같은 방향의 간선열차를 알고, 화면은 신호 안의 자리에 열차를 놓는다.
use crate::{board, runs, stop};
use seoul_port::drive::signals::Cause;
use seoul_port::scene::intercity::{IntercityTraffic, TrainId};
use seoul_port::seoul::service::departures;
use seoul_port::simulation::{Mode, Phase, Simulation};
use std::collections::BTreeSet;

/// 서울 급행 하나를 `from`에서 시각표대로 자동 운전하는 운행.
fn express(number: &str, dir: f64, from: &str) -> Simulation {
    let runs = runs("K1S", 0.);
    let from = stop("K1S", from);
    let trips = departures(&runs, "K1S", from, dir, 0.);
    let booking = trips.iter().find(|b| b.run.number == number).unwrap();
    let mut s = board("K1S", from, dir, Some(booking), Mode::Ride);
    s.set_signals(true);
    s
}

/// 상행 K1904를 안양에서 시각표대로 보낸다. 광명에서 온 고속열차 202와 252(이어 달리는 한 열차)가 금천구청 남쪽에서 본선으로
/// 들어오는 때다. 시각표에서 먼저인 202가 먼저 합류점을 지나고, 급행 앞의 신호가 정지로 바뀌었다가 202가 멀어지면 풀리며, 급행은
/// 제시간에 금천구청을 떠난다. 전에는 신호가 202를 몰라 202가 연결선에서 기다렸다.
#[test]
fn the_seoul_express_follows_the_train_from_gwangmyeong_by_the_signals() {
    let mut s = express("K1904", -1., "안양");
    let c = s.course.clone();
    let geumcheon = c.stations.iter().find(|p| p.stop.name == "금천구청").unwrap();
    // 두 선로가 3.4 m로 다가서는 자리(셈으로 남쪽 약 532 m)보다 조금 안쪽.
    let join = geumcheon.d - 500.;
    let due = s.plan.service.as_ref().unwrap().times[&geumcheon.i].dep;
    let mut traffic = IntercityTraffic::new(&c).unwrap();
    let (mut last, mut still, mut left, mut nearest) = (None, 0., None, f64::INFINITY);
    let mut seen = BTreeSet::new();
    // 202와 급행의 앞 끝이 합류점을 지난 때, 앞의 신호기가 정지였던 때와 급행이 202 때문에 막힌 마지막 때.
    let (mut first, mut second, mut red, mut shut) = (None, None, None, None);
    while s.elapsed < 900. && s.phase != Phase::End && s.position < geumcheon.d + 1500. {
        s.step(0.1);
        traffic.update(&s.state(), &[], s.signals.as_ref());
        let (now, front) = (s.service_time(), s.position + c.half_train);
        let signals = s.signals.as_ref().unwrap();
        let cab = &signals.cab;
        assert_eq!(signals.overlap_of(s.position), None, "{now:.0}초");
        let me: Vec<_> = (-20..=20).map(|i| c.frame(s.position + f64::from(i) * c.half_train / 20.)).collect();
        // 급행의 앞 600 m까지 그 선로의 자리.
        let way: Vec<_> = (0..=120).map(|i| c.frame(front + 5. * f64::from(i))).collect();
        let mut link = vec![];
        for train in traffic.trains() {
            let TrainId::Road(i) = train.id else { continue };
            let path = &traffic.paths()[i];
            if path.forward < 0. {
                continue;
            }
            for car in &train.cars {
                let [x, _, z] = car.position;
                nearest = me.iter().map(|p| (p.x - x).hypot(p.z - z)).fold(nearest, f64::min);
                // 급행의 선로에 보이는 차(두 점 사이 2.5 m와 옆으로 1 m)보다 앞에서 신호가 급행을 세운다.
                if let Some(k) = way.iter().position(|p| (p.x - x).hypot(p.z - z) < 2.8) {
                    assert!(cab.free < 5. * k as f64, "{now:.0}초: {}이 {} m 앞에 있는데 신호는 {:.0} m까지 열림", path.number, 5 * k, cab.free);
                }
            }
            // 화면의 열차는 신호의 열차와 같은 자리에 있다.
            let shown = traffic.run(train.id).unwrap().1;
            let kept = signals.guest(i, now).unwrap_or_else(|| panic!("{now:.0}초: 신호가 {}를 모름", path.number)).0;
            assert!((shown - kept).abs() < 0.01, "{now:.0}초: {} 화면 {shown:.1}, 신호 {kept:.1}", path.number);
            link.push((path.number, train.cars.len()));
            seen.insert(path.number);
        }
        let of = |number: &str| traffic.paths().iter().position(|p| p.number == number && p.forward > 0.).unwrap();
        assert!(signals.guest(of("252"), now).is_none(), "{now:.0}초: 252가 따로 있음");
        let half = traffic.paths()[of("202")].kind.lengths().iter().sum::<f64>() / 2.;
        if first.is_none() && signals.guest(of("202"), now).is_some_and(|g| g.0 + half > join) {
            first = Some(now);
        }
        if second.is_none() && front > join {
            second = Some(now);
        }
        if signals.heads().find(|d| *d > front).and_then(|d| signals.shown_at(d)) == Some(0.) {
            red = red.or(Some(now));
        }
        if cab.cause == Cause::Guest {
            shut = Some(now);
        }
        let state = (cab.cause, cab.limit, link);
        if last.as_ref() != Some(&state) {
            println!("{now:.0}초 금천구청 {:+.0} m, 시속 {:.0} km: {:?}, 신호 {}, 앞 {:.0} m, 보이는 열차 {:?}", s.position - geumcheon.d, s.speed * 3.6, state.0, state.1, cab.free, state.2);
            last = Some(state);
        }
        // 역이 아닌 곳에서 신호를 기다리며 선 시간.
        still = if s.speed == 0. && s.phase == Phase::Driving { still + 0.1 } else { 0. };
        assert!(still < 30., "{now:.0}초 {:+.0} m: {cab:?}", s.position - geumcheon.d);
        if left.is_none() && s.position > geumcheon.d + 5. {
            left = Some(now);
        }
    }
    println!("합류점에 202 {first:?}초, 급행 {second:?}초. 정지 신호 {red:?}초, 202에 막힌 끝 {shut:?}초. 금천구청 출발 {left:?}초(시각표 {due}), 가장 가까운 차 {nearest:.1} m, 보인 번호 {seen:?}");
    assert!(seen.len() == 1 && seen.contains("202"), "{seen:?}");
    let (first, second) = (first.unwrap(), second.unwrap());
    assert!(first < second, "202 {first:.0}초, 급행 {second:.0}초");
    // 급행이 합류점에 닿기 전에 정지가 보였다.
    assert!(red.is_some_and(|t| t < second), "{red:?} {second}");
    // 문을 닫고 떠나 5 m를 가는 데 드는 시간까지.
    assert!(left.is_some_and(|t| t < due + 40.), "{left:?} {due}");
    assert!(nearest > 3.35, "{nearest:.2} m");
}

/// 다른 두 서울 급행도 앞의 간선열차 때문에 역 사이에서 오래 서거나 다음 역을 늦게 떠나지 않는다. K1902의 앞에는 136이 1분 37초,
/// K1945의 앞에는 435가 2분 34초 먼저 간다(시각표의 어림). 신호에 실제로 앞의 간선열차가 있었는지도 센다.
#[test]
fn the_other_seoul_expresses_keep_their_time_behind_the_mainline_trains() {
    for (number, dir, from, to) in [("K1902", -1., "안양", "금천구청"), ("K1902", -1., "수원", "안양"), ("K1904", -1., "수원", "안양"), ("K1945", 1., "금천구청", "안양"), ("K1945", 1., "안양", "수원")] {
        let mut s = express(number, dir, from);
        let c = s.course.clone();
        let stop = c.stations.iter().find(|p| p.stop.name == to).unwrap();
        let due = s.plan.service.as_ref().unwrap().times[&stop.i].dep;
        let (mut still, mut left) = (0., None);
        let paths = IntercityTraffic::new(&c).unwrap().paths().to_vec();
        let mut before = BTreeSet::new();
        while s.elapsed < 2400. && left.is_none() && s.phase != Phase::End {
            s.step(0.1);
            let signals = s.signals.as_ref().unwrap();
            assert_eq!(signals.overlap_of(s.position), None, "{number} {:.0}초", s.service_time());
            let ahead = |i: &usize| signals.guest(*i, s.service_time()).is_some_and(|g| g.0 > s.position);
            before.extend((0..paths.len()).filter(ahead).map(|i| paths[i].number));
            still = if s.speed == 0. && s.phase == Phase::Driving { still + 0.1 } else { 0. };
            assert!(still < 30., "{number} {:.0}초 {to} {:+.0} m: {:?}", s.service_time(), s.position - stop.d, signals.cab);
            if s.position > stop.d + 5. {
                left = Some(s.service_time());
            }
        }
        println!("{number} {to} 출발 {left:?}초(시각표 {due}), 앞에 있던 간선열차 {before:?}");
        // 상행 K1902의 앞은 안양까지 비어 있다(시각표의 어림).
        assert!(!before.is_empty() || (number, to) == ("K1902", "안양"), "{number} {to}");
        assert!(before.contains("136") || (number, to) != ("K1902", "금천구청"), "{before:?}");
        assert!(left.is_some_and(|t| t < due + 40.), "{number} {to} {left:?} {due}");
    }
}

/// 급행이 역 사이에 15분 서 있으면 뒤의 간선열차는 급행에도 서로에게도 닿지 않고 신호 앞에 선다. 급행이 다시 가면 모두 따라
/// 움직인다. 상행의 세 자리에서는 영등포 북쪽의 합류점이 아직 앞에 있다.
#[test]
fn the_trains_behind_a_standing_express_wait_and_go_on_after_it() {
    for (number, dir, from, on) in [("K1904", -1., "금천구청", 4000.), ("K1904", -1., "금천구청", 6100.), ("K1904", -1., "안양", 2500.), ("K1945", 1., "서울역", 5000.)] {
        let mut s = express(number, dir, from);
        let c = s.course.clone();
        let paths = IntercityTraffic::new(&c).unwrap().paths().to_vec();
        let halves: Vec<f64> = paths.iter().map(|p| p.kind.lengths().iter().sum::<f64>() / 2.).collect();
        // 신호 안의 간선열차: 번호, 가운데, 길이의 반. 갈래마다 앞의 것부터.
        let trains = |s: &Simulation, link: bool| {
            let at = |i: usize| s.signals.as_ref().unwrap().guest(i, s.service_time()).map(|g| (i, g.0, halves[i]));
            let mut all: Vec<_> = (0..paths.len()).filter(|i| paths[*i].via_gm == link).filter_map(at).collect();
            all.sort_by(|a, b| b.1.total_cmp(&a.1));
            all
        };
        let check = |s: &Simulation| {
            assert_eq!(s.signals.as_ref().unwrap().overlap_of(s.position), None, "{number} {from} {on:+} {:.0}초", s.service_time());
            for link in [false, true] {
                for w in trains(s, link).windows(2) {
                    let gap = w[0].1 - w[0].2 - w[1].1 - w[1].2;
                    assert!(gap > 0., "{number} {:.0}초: {}와 {} 사이 {gap:.0} m", s.service_time(), paths[w[0].0].number, paths[w[1].0].number);
                }
            }
        };
        let place = s.position + on;
        while s.position < place {
            s.step(0.1);
            check(&s);
            assert!(s.elapsed < 1200., "{number} {from} {on:+}");
        }
        let (place, until) = (s.position, s.elapsed + 900.);
        while s.elapsed < until {
            s.step(0.25);
            (s.position, s.speed) = (place, 0.);
            check(&s);
        }
        let near = |s: &Simulation| -> Vec<_> { [false, true].into_iter().flat_map(|link| trains(s, link)).filter(|t| t.1 < place && t.1 > place - 1500.).collect() };
        let behind = near(&s);
        println!("{number} {from} {on:+} m: 뒤에 선 열차 {:?}", behind.iter().map(|t| (paths[t.0].number, (place - t.1).round())).collect::<Vec<_>>());
        assert!(!behind.is_empty(), "{number} {from} {on:+}");
        for _ in 0..3000 {
            s.step(0.1);
            check(&s);
        }
        assert!(s.position > place + 1000., "{number} {from} {on:+}: {:?}", s.signals.as_ref().unwrap().cab);
        for (i, at, _) in behind {
            let now = s.signals.as_ref().unwrap().guest(i, s.service_time());
            assert!(now.is_none_or(|g| g.0 > at + 300.), "{number} {}: {now:?}", paths[i].number);
        }
    }
}

/// 급행의 바로 앞에 202가 있는 동안 운행을 이어 하거나 신호를 껐다 켜도 202는 그 자리에 있다. 전에는 사라졌다가 급행의 뒤에서
/// 다시 나타났다.
#[test]
fn the_train_ahead_stays_when_the_trip_or_the_signals_begin_again() {
    let mut s = express("K1904", -1., "안양");
    let c = s.course.clone();
    let mut traffic = IntercityTraffic::new(&c).unwrap();
    let i = traffic.paths().iter().position(|p| p.number == "202" && p.forward > 0.).unwrap();
    let place = |s: &Simulation| s.signals.as_ref().unwrap().guest(i, s.service_time()).map(|g| g.0);
    let mut next = 28026.;
    while s.service_time() < 28102. {
        s.step(0.1);
        if s.service_time() < next {
            continue;
        }
        next += 4.;
        let was = place(&s).unwrap();
        for stands in [false, true] {
            let mut again = s.clone();
            if stands {
                again.speed = 0.;
            }
            again.set_signals(false);
            again.set_signals(true);
            let now = place(&again).unwrap_or_else(|| panic!("{:.0}초: 202가 없음", s.service_time()));
            assert!((now - was).abs() < 30. && now > s.position, "{:.0}초: {was:.0}에서 {now:.0}, 급행 {:.0}", s.service_time(), s.position);
            // 그 뒤로도 뒤에서 나타나지 않는다.
            for _ in 0..120 {
                again.step(0.25);
                assert!(place(&again).is_some_and(|at| at > now - 1.), "{:.0}초", again.service_time());
                assert_eq!(again.signals.as_ref().unwrap().overlap_of(again.position), None);
            }
        }
    }
    // 화면에서도 신호를 2초 끈 사이에 튀지 않는다.
    let mut s = express("K1904", -1., "안양");
    while s.service_time() < 28026. {
        s.step(0.1);
    }
    let mut last: Option<f64> = None;
    for k in 0..100 {
        if k == 30 || k == 50 {
            s.set_signals(k == 50);
        }
        s.step(0.1);
        traffic.update(&s.state(), &[], s.signals.as_ref());
        let now = traffic.run(TrainId::Road(i)).map(|r| r.1);
        assert!(now.is_some() || last.is_none(), "{k}: 202가 사라짐");
        if let Some((a, b)) = last.zip(now) {
            assert!((b - a).abs() < 30., "{k}: {a:.0}에서 {b:.0}");
        }
        last = now;
    }
    assert!(last.is_some());
}

/// 달리는 급행이 합류점에 다가가는 동안 신호를 켜도 눈앞의 신호가 갑자기 정지로 바뀌지 않는다. 전에는 급행을 서 있는 것으로 보아
/// 202가 진로를 잡았고, 급행은 설 수 없는 정지 신호를 하나 지났다.
#[test]
fn signals_that_begin_under_way_let_the_express_stop() {
    let mut s = express("K1904", -1., "안양");
    // 신호를 켠 채로 오면 202 때문에 이미 늦춰져 흠이 드러나지 않는다.
    s.set_signals(false);
    let (mut next, mut tried) = (28006., 0);
    while s.service_time() < 28036. {
        s.step(0.1);
        if s.service_time() < next {
            continue;
        }
        next += 2.;
        tried += 1;
        assert!(s.speed > 10., "{:.0}초: 급행이 달리고 있지 않음", s.service_time());
        let from = s.service_time();
        let mut again = s.clone();
        again.set_signals(true);
        for _ in 0..1200 {
            again.step(0.1);
            let signals = again.signals.as_ref().unwrap();
            assert_eq!(signals.cab.passed, 0, "{from:.0}초에 켬, {:.0}초: 정지 신호를 지남", again.service_time());
            assert_eq!(signals.overlap_of(again.position), None, "{from:.0}초에 켬");
        }
    }
    assert!(tried >= 14, "{tried}");
}
