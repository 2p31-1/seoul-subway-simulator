//! 급행을 먼저 보내는 완행이 자기 장면에서 레일 위를 달리는지 본다. 그 대피선은 줄기가 그리지 않고 지도의 측선으로 놓이므로
//! `own_road`처럼 선로 토막만 읽어서는 보이지 않는다. 열차의 선형으로 앱과 같은 땅을 짓고, 그 땅이 그리는 측선의 자리와 높이를
//! 열차가 달리는 자리에서 잰다.
use super::{db, land_of};
use seoul_port::course::Course;
use seoul_port::scene::land::Surface;
use seoul_port::scene::way::gap_at;
use seoul_port::seoul::city;
use seoul_port::seoul::map::l1::held_stances;
use seoul_port::seoul::network::departure;
use seoul_port::seoul::service::{Booking, read_runs, runs_file};
use seoul_port::seoul::trunk::on_trunk;
use std::collections::HashSet;
use std::sync::Arc;

/// 본선에서 이보다 가까운 곳은 지도의 조각 대신 이음이 그린다. 조각이 가려지는 5.8 m보다 조금 넓다.
const APART: f64 = 7.;
const STEP: f64 = 4.;
/// 역에서 대피선이 끝나는 데까지보다 멀다.
const REACH: f64 = 860.;

#[test]
fn a_local_on_a_refuge_road_has_its_rails_on_the_ground() {
    let db = db();
    let names: Vec<String> = db.route("K1S").stops.iter().map(|s| s.name.clone()).collect();
    let stops: Vec<&str> = names.iter().map(String::as_str).collect();
    let (mut seen, mut bad) = (HashSet::new(), vec![]);
    for day in [0., 1.] {
        let runs = read_runs(&city::read(&format!("data/{}", runs_file("K1S", day))).unwrap(), "K1S").unwrap();
        for run in runs.iter().filter(|r| r.key == "K1S") {
            // 수원의 대피선은 줄기가 그린다.
            let held = held_stances("K1S", &stops, run).into_iter().filter(|s| s.name != "수원");
            let fresh: Vec<_> = held.filter(|s| seen.insert((s.name, s.down))).collect();
            if fresh.is_empty() {
                continue;
            }
            let booking = Booking { run: run.clone(), day, at: 0, runs: runs.clone() };
            let (plan, tracks) = departure(&db, "K1S", run.calls[0].station as usize, run.dir, Some(&booking), None);
            let c = Arc::new(Course::new(&plan.line, run.dir, &tracks));
            let (land, own) = (land_of(&c), c.map());
            for stance in fresh {
                let st = c.stations.iter().find(|s| s.stop.name == stance.name).unwrap();
                let (mut count, mut bare, mut buried) = (0, vec![], vec![]);
                for t in (0..).map(|i| f64::from(i) * STEP - REACH).take_while(|t| *t <= REACH) {
                    let d = st.d + t;
                    let at = if run.dir > 0. { d } else { c.length - d };
                    let Some((on, _)) = on_trunk(&own.track.trunks, at).filter(|(on, w)| *w == 1. && on.one_stop()) else { continue };
                    // 줄기에서 본 이 열차의 좌우 거리와, 같은 방향의 본선.
                    let (trunk, there) = (&on.course, on.at(at));
                    let (p, q) = (c.frame(d), trunk.frame(there));
                    let x = q.flat((p.z - q.z) * q.dx - (p.x - q.x) * q.dz) * trunk.layout_sign(there);
                    let main = if stance.down { 0. } else { gap_at(trunk, there) };
                    if (x - main).abs() < APART {
                        continue;
                    }
                    count += 1;
                    if !land.siding_drawn([p.x, p.z], [p.y - 0.15, p.y + 0.15], 0.8) {
                        bare.push(t);
                    }
                    if land.ground(p.x, p.z) > p.y - 0.3 {
                        buried.push(t);
                    }
                }
                let what = format!("{} {}", stance.name, run.number);
                println!("{what}: {count}점, 레일 없음 {}, 땅에 묻힘 {}", bare.len(), buried.len());
                assert!(count > 100, "{what}: {count}");
                for (name, list) in [("레일 없음", bare), ("땅에 묻힘", buried)] {
                    if let (Some(a), Some(z)) = (list.first(), list.last()) {
                        bad.push(format!("{what} {name} {a:+.0}~{z:+.0} m 안의 {}점", list.len()));
                    }
                }
            }
        }
    }
    assert_eq!(seen.len(), 6, "{seen:?}");
    assert!(bad.is_empty(), "{bad:#?}");
}
