//! 서울 급행이 본선에서 간선열차를 만날 때의 신호. 신호는 경부선의 간선열차를 모르므로, 화면의 열차가 급행의 앞을 막지 않아야
//! 진행 신호와 맞는다.
use crate::{board, runs, stop};
use seoul_port::scene::intercity::{IntercityTraffic, TrainId, intercity_clock, position_on_day};
use seoul_port::seoul::service::departures;
use seoul_port::simulation::{Mode, Phase};

/// 상행 K1904를 안양에서 시각표대로 보낸다. 광명에서 온 고속열차 202와 252(이어 달리는 한 열차)가 금천구청 남쪽에서 본선으로
/// 들어오는 때다. 신호는 그 열차를 모르므로 그 열차가 연결선에서 기다린다. 한 번호로만 보이고 급행의 앞을 막지 않으며, 급행은
/// 제시간에 금천구청을 떠난다.
#[test]
fn the_seoul_express_keeps_its_time_past_the_link_from_gwangmyeong() {
    let runs = runs("K1S", 0.);
    let from = stop("K1S", "안양");
    let trips = departures(&runs, "K1S", from, -1., 0.);
    let booking = trips.iter().find(|b| b.run.number == "K1904").unwrap();
    let mut s = board("K1S", from, -1., Some(booking), Mode::Ride);
    s.set_signals(true);
    let c = s.course.clone();
    let geumcheon = c.stations.iter().find(|p| p.stop.name == "금천구청").unwrap();
    let due = s.plan.service.as_ref().unwrap().times[&geumcheon.i].dep;
    let mut traffic = IntercityTraffic::new(&c).unwrap();
    let (mut last, mut still, mut left, mut nearest) = (None, 0., None, f64::INFINITY);
    // 보인 번호와, 시각표의 자리보다 가장 많이 뒤처진 거리.
    let (mut seen, mut waited) = (std::collections::BTreeSet::new(), 0f64);
    while s.elapsed < 900. && s.phase != Phase::End && s.position < geumcheon.d + 1500. {
        s.step(0.1);
        traffic.update(&s.state(), &[], s.signals.as_ref());
        let me: Vec<_> = (-20..=20).map(|i| c.frame(s.position + f64::from(i) * c.half_train / 20.)).collect();
        // 급행의 앞 600 m까지 그 선로의 자리.
        let way: Vec<_> = (0..=120).map(|i| c.frame(s.position + c.half_train + 5. * f64::from(i))).collect();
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
                // 두 점 사이 2.5 m와 옆으로 1 m.
                let ahead = way.iter().any(|p| (p.x - x).hypot(p.z - z) < 2.8);
                assert!(!ahead, "{:.0}초 {:+.0} m: {}이 앞을 막음", s.service_time(), s.position - geumcheon.d, path.number);
            }
            link.push((path.number, train.cars.len()));
            seen.insert(path.number);
            let planned = position_on_day(&path.calls, path.forward, path.days, intercity_clock(&s.state()));
            if let Some((planned, (_, center))) = planned.zip(traffic.run(train.id)) {
                waited = waited.max(planned - center);
            }
        }
        let cab = &s.signals.as_ref().unwrap().cab;
        let now = (cab.cause, cab.limit, link);
        if last.as_ref() != Some(&now) {
            println!("{:.0}초 금천구청 {:+.0} m, 시속 {:.0} km: {:?}, 신호 {}, 앞 {:.0} m, 보이는 열차 {:?}", s.service_time(), s.position - geumcheon.d, s.speed * 3.6, now.0, now.1, cab.free, now.2);
            last = Some(now);
        }
        // 역이 아닌 곳에서 신호를 기다리며 선 시간.
        still = if s.speed == 0. && s.phase == Phase::Driving { still + 0.1 } else { 0. };
        assert!(still < 30., "{:.0}초 {:+.0} m: {:?}", s.service_time(), s.position - geumcheon.d, s.signals.as_ref().unwrap().cab);
        if left.is_none() && s.position > geumcheon.d + 5. {
            left = Some(s.service_time());
        }
    }
    println!("금천구청 출발 {left:?}초(시각표 {due}), 가장 가까운 차 {nearest:.1} m, 보인 번호 {seen:?}, 시각표보다 {waited:.0} m 뒤");
    assert!(seen.len() == 1 && seen.contains("202"), "{seen:?}");
    assert!(waited > 50., "{waited:.0} m");
    // 문을 닫고 떠나 5 m를 가는 데 드는 시간까지.
    assert!(left.is_some_and(|t| t < due + 40.), "{left:?} {due}");
    assert!(nearest > 3.35, "{nearest:.2} m");
}
