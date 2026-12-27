//! 셋째 선로와 대피선에 서야 하는 1호선의 여섯 자리. 문 앞에 승강장이 있는지는 passengers/kerb의
//! `every_train_opens_its_doors_to_a_platform`이 모든 계통에서 재지만, 본선 곁의 승강장에 그대로 서 있어도
//! 지나간다. 여기서는 각역 열차의 선로에서 벗어난 거리와 문 쪽을 따로 잰다.
use crate::course::Course;
use crate::seoul::network::{Database, make_departure};
use crate::seoul::service::{Booking, read_runs, runs_file};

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
