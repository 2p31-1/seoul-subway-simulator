//! 모든 시발, 종착, 정차에서 문이 열리는 쪽에 승강장이 그려져 있는가. 38개 계통을 함께 쓰는 지도 위에서
//! 지어, 선로 중심에서 승강장 끝까지의 거리를 그려진 면에서 잰다.
use super::lane_station::calls;
use super::solids::{Solids, shells};
use super::station::Station;
use crate::course::Course;
use crate::material::{Material, Surfaces};
use crate::seoul::network::{Database, departure, make_departure, seoul_network};
use crate::seoul::service::{Booking, available, corridor, local, read_runs, runs_file};
use std::collections::{BTreeMap, HashSet};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

/// 선로 중심에서 `side` 쪽(+1이 배치 좌표의 오른쪽)으로 승강장 높이의 면이 처음 있는 거리.
fn edge(c: &Course, solids: &Solids, d: f64, side: f64) -> Option<f64> {
    let floor = c.line.train.floor - 0.026;
    (0..=40).map(|i| 1.2 + f64::from(i) * 0.05).find(|&x| {
        let p = c.place(d, side * x, floor);
        solids.floor(p.x, p.z, p.y + 0.12) >= p.y - 0.15
    })
}

#[test]
fn every_call_has_a_platform_on_the_side_of_its_doors() {
    let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
    let net = Arc::new(seoul_network(&db));
    let (mut jobs, mut seen) = (vec![], HashSet::new());
    for line in net.iter() {
        let key = &*line.code;
        for (dir, end) in [(1., 0), (-1., line.stops.len() - 1)] {
            // 시간표 없는 열차 하나와, 종별, 첫 역, 끝 역, 영등포 정차가 다른 열차 하나씩.
            let mut trains: BTreeMap<(String, usize, usize, bool), Booking> = BTreeMap::new();
            for day in [0., 1.].into_iter().filter(|_| available(key)) {
                let Ok(file) = crate::seoul::city::read(&format!("data/{}", runs_file(key, day))) else { continue };
                let runs = read_runs(&file, key).unwrap();
                let ydp = |station: f64| line.stops.get(station as usize).is_some_and(|s| s.name == "영등포");
                for run in runs.iter().filter(|r| r.dir == dir && r.key == corridor(key) && !(key == "K9X" && local(r))) {
                    let (Some(first), Some(last)) = (run.calls.first(), run.calls.last()) else { continue };
                    let kind = (run.type_.clone(), first.station as usize, last.station as usize, run.calls.iter().any(|c| ydp(c.station)));
                    trains.entry(kind).or_insert_with(|| Booking { run: run.clone(), day, at: 0, runs: runs.clone() });
                }
            }
            for booking in std::iter::once(None).chain(trains.values().map(Some)) {
                // K9X의 역 번호는 K9의 것보다 하나 작다.
                let shift = usize::from(key == "K9X");
                let from = booking.map_or(end, |b| (b.run.calls[0].station as usize).saturating_sub(shift));
                // 아직 켜지 않은 계통(1호선)도 함께 쓰는 지도로 짓는다.
                let (plan, tracks) = if crate::seoul::map::on(key) {
                    departure(&db, key, from, dir, booking, None)
                } else {
                    make_departure(&db, key, from, dir, booking, None, true)
                };
                let c = Arc::new(Course::new(&plan.line, dir, &tracks));
                for (i, st) in c.stations.iter().enumerate() {
                    if st.absent || st.siding.as_deref() == Some("bypass") || !calls(&c, st) {
                        continue;
                    }
                    // 같은 선로의 같은 쪽은 한 번만 짓는다.
                    let p = c.place(st.d, c.door_side(st) * st.edge, 0.);
                    if seen.insert((key.to_string(), st.stop.code.to_string(), p.x.round() as i64, p.z.round() as i64)) {
                        let train = booking.map_or_else(
                            || "시간표 없음".to_string(),
                            |b| format!("{} {}", b.run.type_, b.run.number),
                        );
                        jobs.push((format!("{key} {dir:+} {} {} ({train})", st.stop.code, st.stop.name), c.clone(), i));
                    }
                }
            }
        }
    }
    let (next, wrong) = (AtomicUsize::new(0), Mutex::new(vec![]));
    let work = || {
        let kit = Surfaces::open();
        kit.set("Seoul foliage", Material::standard());
        let mut solids = Solids::default();
        while let Some((name, c, i)) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) {
            let st = &c.stations[*i];
            let parts = shells(&Station::new(c, &kit, st, &net).model);
            let side = c.door_side(st);
            // 열차의 앞, 가운데, 뒤. 계단 자리 하나는 봐준다.
            let found = [-0.6, 0., 0.6].map(|k| {
                let d = st.d + k * c.half_train;
                let p = c.place(d, 0., c.line.train.floor);
                solids.clear(p.x, p.y, p.z, 0);
                parts.iter().for_each(|part| solids.add(part));
                [edge(c, &solids, d, side), edge(c, &solids, d, -side)]
            });
            let met = found.iter().filter(|[own, _]| own.is_some_and(|x| x <= st.edge + 0.5)).count();
            if met < 2 {
                let text = |x: Option<f64>| x.map_or_else(|| "없음".to_string(), |x| format!("{x:.2}"));
                let at = found.map(|[own, other]| format!("{}/{}", text(own), text(other))).join(" ");
                let door = if side > 0. { "오른쪽" } else { "왼쪽" };
                wrong.lock().unwrap().push(format!("{name}: 문 {door}, 승강장 끝까지(문 쪽/반대쪽) {at}, edge {:.2}", st.edge));
            }
        }
    };
    std::thread::scope(|scope| (0..4).for_each(|_| _ = scope.spawn(&work)));
    let mut wrong = wrong.into_inner().unwrap();
    wrong.sort();
    println!("승강장 {}곳", jobs.len());
    assert!(wrong.is_empty(), "{}곳\n{}", wrong.len(), wrong.join("\n"));
}

/// 위의 시험은 열린 문 앞에 면이 있는지만 본다. 본선 곁의 승강장에 그대로 서 있어도 지나가므로, 셋째
/// 선로와 대피선에 서야 하는 1호선의 여섯 자리는 각역 열차의 선로에서 벗어난 거리와 문 쪽을 따로 잰다.
#[test]
fn line_one_stands_on_the_side_roads() {
    let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
    // 계통, 역, 열차의 종별, 그 역에서 떠나는 열차인가, 거리를 재는 줄기, 오른쪽으로 벗어난 거리, 문 쪽.
    let places = [
        ("K1D", "광운대", "일반", false, "K1", 9.6, -1.),
        ("K1S", "병점", "급행", false, "K1S", 9.4, -1.),
        ("K1S", "병점", "일반", false, "K1S", 9.4, -1.),
        ("K1", "의정부", "일반", true, "K1", 12.8, -1.),
        ("K1S", "광운대", "일반", true, "K1", 9.6, -1.),
        ("K1", "양주", "일반", true, "K1", -10.8, 1.),
    ];
    let mut wrong = vec![];
    for (key, name, kind, starts, on, road, side) in places {
        let file = crate::seoul::city::read(&format!("data/{}", runs_file(key, 0.))).unwrap();
        let runs = read_runs(&file, key).unwrap();
        let stops = &db.route(key).stops;
        let here = |station: f64| stops[station as usize].name == name;
        let found = runs.iter().find(|r| {
            let calls = if starts { here(r.calls[0].station) } else { r.calls.iter().any(|c| here(c.station)) };
            r.key == key && r.dir == 1. && r.type_ == kind && calls
        });
        let Some(run) = found else {
            wrong.push(format!("{key} {name} {kind}: 그런 열차가 없음"));
            continue;
        };
        let booking = Booking { run: run.clone(), day: 0., at: 0, runs: runs.clone() };
        let (plan, tracks) = make_departure(&db, key, run.calls[0].station as usize, 1., Some(&booking), None, true);
        let c = Course::new(&plan.line, 1., &tracks);
        let st = c.stations.iter().find(|s| s.stop.name == name).unwrap();
        let [trunk, _] = db.trunk(on);
        let p = c.frame(st.d);
        let mut d = trunk.stations.iter().find(|s| s.stop.name == name).unwrap().d;
        for _ in 0..8 {
            let q = trunk.frame(d);
            d += (p.x - q.x) * q.dx + (p.z - q.z) * q.dz;
        }
        let q = trunk.frame(d);
        let off = (p.z - q.z) * q.dx - (p.x - q.x) * q.dz;
        if (off - road).abs() > 1.2 || c.door_side(st) != side {
            wrong.push(format!("{key} {name} {kind} {}: 선로 {off:+.1} m(기대 {road:+.1}), 문 {:+}(기대 {side:+})", run.number, c.door_side(st)));
        }
    }
    assert!(wrong.is_empty(), "{}곳\n{}", wrong.len(), wrong.join("\n"));
}
