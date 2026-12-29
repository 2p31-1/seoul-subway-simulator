//! Trains seen from the trunk at a station where the scene already builds a
//! separate branch. Neither path finding nor the player's signals use these.
use super::{Across, CarPose, Course, Motion, NEAR, Network, Platform, Road, SPEED, Shown, visits};
use crate::lines::clamp;
use crate::scene::{other_lines, traffic, wire_height::at_shoe};
use crate::seoul::{seongsu::seongsu_bounds, service::{read_runs, runs_file}};
use std::sync::Arc;

mod yongsan;

pub(super) struct Branch {
    course: Arc<Course>,
    stop: usize,
    // On a lap that starts at the interchange the last station is the same junction.
    lap_end: Option<f64>,
    extent: f64,
}

/// The same reference courses used to build the scenery. Only these faces
/// have a separate track in the host scene. For instance, the two Geomam
/// timetables alone say nothing about a shared 3D platform.
fn pair(c: &Course, key: &str, name: &str) -> Option<[Arc<Course>; 2]> {
    let home = c.track.lane.as_ref().map_or(c, |l| l.course.as_ref());
    let first = match key {
        "K2S" => {
            let [_, _, down, up] = home.track.seongsu.as_ref()?.courses();
            return Some([down.clone(), up.clone()]);
        }
        "K2D" => other_lines::partners(home, name).into_iter().find(|(o, _)| o.line.code == key)?.0,
        "K1G" => home.track.fork.as_ref()?.courses().iter().find(|o| o.line.code == key)?,
        "Ki" => {
            let row = home.track.guests.iter().find(|g| g.from == "일산" && g.to == "능곡")?;
            let [down, up] = row.courses.courses() else { return None };
            return Some([down.clone(), up.clone()]);
        }
        _ => return None,
    };
    Some([first.clone(), first.track.facing.as_ref()?.0.clone()])
}

pub(super) fn open(c: &Course, net: &Network, read: impl Fn(&str) -> Option<Vec<u8>>) -> Option<Across> {
    if !c.line.shared {
        return None;
    }
    let lines: &[(&str, &str)] = match c.line.code.as_str() {
        "K2" => &[("K2S", "성수"), ("K2D", "신도림")],
        "K1" => &[("K1G", "구로")],
        "Kc" => &[("Ki", "대곡")],
        _ => return None,
    };
    let mut roads = vec![];
    for &(key, name) in lines {
        let mut here = c.stations.iter().filter(|s| s.stop.name == name);
        let Some(host) = here.next() else { continue };
        let lap_end = here.next().map(|s| s.d);
        let Some(line) = net.iter().find(|l| l.code == key) else { continue };
        let Some(index) = line.stops.iter().position(|s| s.name == name) else { continue };
        let Some(courses) = pair(c, key, name) else { continue };
        let days = [0., 1.].map(|day| read(&runs_file(key, day)).and_then(|f| read_runs(&f, key).ok()));
        for course in courses {
            if !course.line.shared || course.line.code != key {
                continue;
            }
            let Some(st) = course.stations.iter().find(|s| s.stop.name == name) else { continue };
            let dir = course.dir;
            let entries = visits(&days, dir, index);
            if entries.iter().all(Vec::is_empty) {
                continue;
            }
            // Keep Guro's shuttle and Daegok's Seohae trains inside the station
            // while the branches are separate. The two Line 2 sites also build
            // the branch approaches up to the junction and tunnel end.
            let extent = match key {
                "K2S" => seongsu_bounds(&course).map(|b| (b.end - b.start).abs()),
                "K2D" => other_lines::third_dark(&course).map(|end| (end - st.d).abs()),
                _ => Some(st.half.max((st.berth - st.d).abs() + course.half_train) + course.half_train),
            };
            let Some(extent) = extent else { continue };
            let branch = Branch { stop: st.index, course, lap_end, extent };
            roads.push(Road {
                line: line.clone(), dir, station: host.clone(), visits: entries, branch: Some(branch),
                way: 0., x: 0., rise: 0., side: 0., current: None, shown: Shown::default(),
            });
        }
    }
    roads.extend(yongsan::through(c, &read));
    (!roads.is_empty()).then_some(Across { roads })
}

impl Branch {
    pub(super) fn near(&self, d: f64) -> bool {
        self.lap_end.is_some_and(|at| (at - d).abs() < NEAR)
    }

    pub(super) fn pose(&self, shown: &mut Shown, host: &Platform, s: f64, v: f64, stands: Option<[f64; 2]>) {
        let c = &self.course;
        let st = &c.stations[self.stop];
        let through = c.line.code == "K1S" && st.stop.name == "용산";
        let centre = if through { c.on_the_way(st.d + s, false) } else { c.shift(st.berth, s) };
        if (centre - st.d).abs() > self.extent + c.half_train {
            return;
        }
        for car in 0..c.line.train.count as usize {
            let at = c.car(centre, car as f64);
            if (at - st.d).abs() > self.extent {
                continue;
            }
            let p = c.coach(at);
            shown.cars.push(CarPose {
                car, wire: at_shoe(c, at, true), position: [p.x, p.y, p.z], rotation: [p.pitch, p.yaw, p.roll],
            });
        }
        if shown.cars.is_empty() {
            return;
        }
        let side = c.door_side(st);
        let door = stands.map_or(0., |[since, left]| clamp((since - 1.).min(left - 3.) / 1.9, 0., 1.));
        if stands.is_some() {
            let p = c.frame(st.berth);
            shown.edge = Some(traffic::beside(c, st.berth, [p.x, p.y, p.z], side));
        }
        shown.updated = true;
        shown.motion = Motion {
            speed: v * 3.6,
            left: if side < 0. { door } else { 0. },
            right: if side > 0. { door } else { 0. },
            station: host.index,
            standing: stands.is_some(),
            limit: if through { c.limit(centre) } else { SPEED * 3.6 },
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::Vector3;
    use crate::scene::gimpo_trains::Visit;
    use crate::seoul::network::{Database, departure, seoul_network};

    fn read(name: &str) -> Option<Vec<u8>> {
        crate::seoul::city::read(&format!("data/{name}")).ok()
    }

    #[test]
    fn branch_services_occupy_only_their_own_rails() {
        let db = Database::read(&read("seoul.json").unwrap()).unwrap();
        let net = seoul_network(&db);
        let eye = Vector3 { x: 0., y: 0., z: 0. };
        for (host, from, count) in [("K2", "성수", 4), ("K1", "구로", 2), ("Kc", "대곡", 2)] {
            let from = db.route(host).stops.iter().position(|s| s.name == from).unwrap();
            for dir in [1., -1.] {
                let (plan, tracks) = departure(&db, host, from, dir, None, None);
                let c = Course::new(&plan.line, dir, &tracks);
                let mut across = Across::open(&c, &net, read).unwrap();
                // Separate, non-stopping surface express at Yongsan, checked in yongsan.rs.
                assert_eq!(across.roads.len(), count + usize::from(host == "K1"), "{host} {dir}");
                if host == "K1" {
                    assert_eq!(across.roads[count].line.code, "K1S");
                    assert_eq!(across.roads[count].station.stop.name, "용산");
                }
                for i in 0..count {
                    let st = across.roads[i].station.clone();
                    let key = across.roads[i].line.code.clone();
                    let expected = match key.as_str() {
                        "K2S" => [113, 104],
                        "K2D" => [110, 105],
                        "K1G" => [20, 20],
                        "Ki" => [86, 74],
                        _ => panic!("unexpected guest {key}"),
                    };
                    for (day, n) in expected.into_iter().enumerate() {
                        let visits = &across.roads[i].visits[day];
                        assert_eq!(visits.len(), n, "{key} {day}");
                        let entry = &visits[0];
                        let Visit::Stop([arr, dep]) = entry.visit else { panic!("expected a stop") };
                        let (number, first, last) = (entry.run.number.clone(), entry.first, entry.last);
                        let middle = (arr + dep) / 2.;
                        across.update(&c, st.d, day, middle, eye);
                        let r = &across.roads[i];
                        let run = r.current().unwrap();
                        assert_eq!((&run.key, &run.number, run.dir), (&key, &number, r.dir));
                        assert!(r.shown.updated && r.shown.motion.standing && r.shown.open() == 1.);
                        assert_eq!(r.shown.cars.len(), r.line.train.count as usize);
                        assert!(r.shown.faces(r.shown.edge.unwrap()));
                        let b = r.branch.as_ref().unwrap();
                        let p = &b.course.stations[b.stop];
                        for car in &r.shown.cars {
                            let spot = b.course.coach(b.course.car(p.berth, car.car as f64));
                            assert!((spot.x - car.position[0]).hypot(spot.z - car.position[2]) < 0.001);
                            let own = c.frame(other_lines::settle(&c, st.d, spot.x, spot.z));
                            assert!((spot.x - own.x).hypot(spot.z - own.z) > c.line.train.width, "{host} {key} {number}");
                        }
                        if key == "K2D" {
                            assert_eq!(across.roads.iter().filter(|r| r.shown.updated).count(), 1);
                        }
                        if let Some(end) = b.lap_end {
                            across.update(&c, end, day, middle, eye);
                            assert_eq!(across.roads[i].current().unwrap().number, number);
                        }
                        for (at, absent) in [(arr - 1., first), (dep + 1., last)] {
                            across.update(&c, st.d, day, at, eye);
                            let road = &across.roads[i];
                            assert_eq!(road.current().is_none(), absent);
                            assert_eq!(road.shown.cars.is_empty(), absent);
                            if !absent {
                                assert!(road.shown.motion.speed > 0. && road.shown.open() == 0.);
                            }
                        }
                        across.update(&c, -NEAR * 2., day, middle, eye);
                        assert!(across.roads.iter().all(|r| r.current().is_none() && !r.shown.updated && r.shown.cars.is_empty()));
                    }
                }
            }
        }
    }
}
