//! The surface express through Yongsan has its own railway. In particular,
//! it must not follow the player's K1 local from the underground Seoul stop.
use super::{Branch, Course, Road, Shown, read_runs, runs_file};
use super::super::{Entry, Visit};
use crate::seoul::map::l1::seoul_bay;
use crate::seoul::service::Run;

fn passage(c: &Course, run: &Run, station: usize) -> Option<Visit> {
    if run.key != "K1S" || run.type_ != "서울 급행" || run.dir != 1. || run.number != "K1945" {
        return None;
    }
    let i = run.calls.iter().position(|a| a.station == station as f64)?;
    let (a, pass, b) = (run.calls.get(i.checked_sub(1)?)?, &run.calls[i], run.calls.get(i + 1)?);
    if pass.arr != 0. || b.arr != 0. || !(0. < a.dep && a.dep < pass.dep && pass.dep < b.dep) {
        return None;
    }
    let (start, here, end) = (c.stations.get(a.station as usize)?, c.stations.get(station)?, c.stations.get(b.station as usize)?);
    if start.stop.name != "서울역" || here.stop.name != "용산" || end.stop.name != "노량진" || !(start.d < here.d && here.d < end.d) {
        return None;
    }
    let speeds = [(here.d - start.d) / (pass.dep - a.dep), (end.d - here.d) / (b.dep - pass.dep)];
    Some(Visit::Through { time: pass.dep, speeds })
}

pub(super) fn through(c: &Course, read: &impl Fn(&str) -> Option<Vec<u8>>) -> Option<Road> {
    if !c.line.shared || c.line.code != "K1" {
        return None;
    }
    let scheduled = c.track.service.as_deref().and_then(|s| s.signal_trains.as_deref());
    if scheduled.is_some_and(|trains| trains.iter().any(|t| t.number == "K1945")) {
        return None;
    }
    let home = c.track.lane.as_ref().map_or(c, |l| l.course.as_ref());
    let course = home.track.fork.as_ref()?.courses().iter().find(|x| x.dir == 1. && seoul_bay(x).is_some())?;
    let host = c.stations.iter().find(|s| s.stop.name == "용산")?;
    let stop = course.stations.iter().position(|s| s.stop.code == host.stop.code)?;
    let st = &course.stations[stop];
    let days = [0., 1.].map(|day| {
        let file = read(&runs_file("K1S", day))?;
        let rows = read_runs(&file, "K1S").ok()?;
        let mut matches = rows.iter().filter_map(|run| {
            let visit = passage(course, run, stop)?;
            Some(Entry { visit, run: run.clone(), first: false, last: false })
        });
        let entry = matches.next()?;
        matches.next().is_none().then_some(entry)
    });
    if days.iter().all(Option::is_none) {
        return None;
    }
    // Do not extrapolate the visible train across either station throat.
    let extent = host.half.min(st.half) + course.half_train;
    let branch = Branch { course: course.clone(), stop, lap_end: None, extent };
    Some(Road {
        line: course.line.clone(), dir: course.dir, station: host.clone(), visits: days.map(|e| e.into_iter().collect()),
        branch: Some(branch), way: 0., x: 0., rise: 0., side: 0., current: None, shown: Shown::default(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::Vector3;
    use crate::scene::gimpo_trains::Across;
    use crate::scene::other_lines::settle;
    use crate::scene::traffic::{Traffic, free_timetable};
    use crate::seoul::network::{Database, departure, seoul_network};
    use crate::seoul::service::{Call, counterpart, departures};

    fn read(name: &str) -> Option<Vec<u8>> {
        crate::seoul::city::read(&format!("data/{name}")).ok()
    }

    #[test]
    fn k1945_passes_yongsan_once_on_its_surface_road_and_never_on_the_local_pair() {
        let db = Database::read(&read("seoul.json").unwrap()).unwrap();
        let net = seoul_network(&db);
        let data = read(&runs_file("K1S", 0.)).unwrap();
        let south = read_runs(&data, "K1S").unwrap();
        let starts = db.route("K1S").stops.iter().position(|s| s.name == "서울역").unwrap();
        let ground = departures(&south, "K1S", starts, 1., 0.).into_iter().find(|b| b.run.number == "K1945").unwrap();
        let (own_plan, tracks) = departure(&db, "K1S", starts, 1., Some(&ground), None);
        let own = Course::new(&own_plan.line, 1., &tracks);
        assert!(seoul_bay(&own).is_some() && through(&own, &read).is_none());
        let calls: Vec<_> = ground.run.calls.iter().map(|a| Call::new(own.stations[a.station as usize].d, a.arr, a.dep)).collect();
        let local = read_runs(&data, "K1").unwrap();
        let yongsan = db.route("K1").stops.iter().position(|s| s.name == "용산").unwrap();
        let reserved = departures(&local, "K1", yongsan, -1., 0.).into_iter().find(|b| b.run.number == "K160").unwrap();
        const PASS: f64 = 66_930.; // 18:35:30
        assert_eq!(reserved.run.calls[reserved.at].dep + 60., PASS);
        let eye = Vector3 { x: 0., y: 0., z: 0. };
        for (dir, booking) in [(1., None), (-1., None), (-1., Some(&reserved))] {
            let (plan, tracks) = departure(&db, "K1", yongsan, dir, booking, None);
            let c = Course::new(&plan.line, dir, &tracks);
            let here = c.stations.iter().find(|s| s.i == yongsan).unwrap();
            let mut across = Across::open(&c, &net, read).unwrap();
            let timetable = free_timetable(&plan, &c, &net, read);
            let elapsed = plan.service.as_deref().map_or(0., |s| PASS - s.start);
            let mut traffic = Traffic::new(&c, here.berth, elapsed, timetable);
            traffic.update(&c, plan.service.as_deref(), here.berth, elapsed, Some(1_798_383_600. + PASS), None);
            assert!(traffic.scene_runs().all(|r| r.0 != Some("K1945")));
            assert!(plan.service.iter().flat_map(|s| s.signal_trains.iter().flatten()).all(|t| t.number != "K1945"));
            for dt in [-2., 0., 2.] {
                let now = PASS + dt;
                across.update(&c, here.berth, 0, now, eye);
                let mut visible = across.roads.iter().filter(|road| road.current().is_some_and(|r| r.number == "K1945"));
                let road = visible.next().unwrap();
                assert!(visible.next().is_none());
                let train = &road.shown;
                assert!(train.updated && !train.motion.standing && train.open() == 0. && train.edge.is_none());
                assert_eq!(train.cars.len(), own.line.train.count as usize);
                let target = counterpart(&calls, now, false).unwrap();
                assert!(target.v > 0. && (train.motion.speed / 3.6 - target.v).abs() < 1e-5);
                let at = own.on_the_way(target.at, false);
                for car in &train.cars {
                    let [x, _, z] = car.position;
                    let expected = own.coach(own.car(at, car.car as f64));
                    assert!((x - expected.x).hypot(z - expected.z) < 0.3);
                    let local = c.frame(settle(&c, here.d, x, z));
                    assert!((x - local.x).hypot(z - local.z) > c.line.train.width);
                }
            }
            for (day, time) in [(1, PASS), (0, PASS - 90.), (0, PASS + 90.)] {
                across.update(&c, here.berth, day, time, eye);
                assert!(across.roads.iter().filter(|r| r.line.code == "K1S").all(|r| r.current().is_none() && r.shown.cars.is_empty()));
            }
        }
    }
}
