//! Trains at Gimpo Airport on the roads that are not the player's: the airport
//! railroad across the island from Line 9 or the other way round, and both
//! lines on the other basement. They come, stand and leave by the timetables
//! of their own lines (`data/service`). How they brake is an estimate.
//! At junctions with separate branch tracks, use the other course's rails
//! and stopping points directly (see `branches`).
use super::gimpo_banks::LEVEL;
use super::gimpo_transfer::{GimpoLayout, STUB, gimpo_layout};
use super::traffic::{CarPose, Motion, Shown};
use crate::course::{Course, Platform};
use crate::geom::Vector3;
use crate::js;
use crate::lines::{Line, Network, clamp};
use crate::seoul::service::{Run, Runs, read_runs, runs_file};
use std::sync::Arc;

mod branches;
#[cfg(test)]
mod continuity;

/// Metres from the station within which the trains are made and moved.
const NEAR: f64 = 700.;
const BRAKE: f64 = 0.9;
const SPEED: f64 = 17.;
/// Seconds at the platform of a train whose timetable has only one of the two times.
const STAY: f64 = 30.;

/// What a run does at the station, in seconds of the service day.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Visit {
    Stop([f64; 2]),
    Pass(f64),
    /// The two adjoining scheduled segments on an independently known road.
    Through { time: f64, speeds: [f64; 2] },
}
impl Visit {
    /// The call of a run at a station. A train that only passes has no arrival there.
    fn of(run: &Run, station: usize) -> Option<Self> {
        let (at, last) = (run.calls.iter().position(|c| c.station == station as f64)?, run.calls.len() - 1);
        let c = &run.calls[at];
        Some(match (js::truthy(c.arr), js::truthy(c.dep)) {
            (true, true) => Self::Stop([c.arr, c.dep]),
            (true, false) => Self::Stop([c.arr, c.arr + STAY]),
            (false, true) if at == 0 && last > 0 => Self::Stop([c.dep - STAY, c.dep]),
            (false, true) => Self::Pass(c.dep),
            _ => return None,
        })
    }
    /// Metres past the stopping place, metres a second, and seconds since the
    /// train stopped and until it leaves.
    fn at(self, time: f64) -> (f64, f64, Option<[f64; 2]>) {
        let away = |t: f64| {
            let v = js::min(BRAKE * t, SPEED);
            (v * v / (2. * BRAKE) + SPEED * js::max(0., t - SPEED / BRAKE), v)
        };
        match self {
            Self::Through { time: pass, speeds } => {
                let v = speeds[usize::from(time >= pass)];
                ((time - pass) * v, v, None)
            }
            Self::Pass(t) => ((time - t) * SPEED, SPEED, None),
            Self::Stop([arr, _]) if time < arr => {
                let (s, v) = away(arr - time);
                (-s, v, None)
            }
            Self::Stop([_, dep]) if time > dep => {
                let (s, v) = away(time - dep);
                (s, v, None)
            }
            Self::Stop([arr, dep]) => (0., 0., Some([time - arr, dep - time])),
        }
    }
}

struct Entry {
    run: Arc<Run>,
    visit: Visit,
    first: bool,
    last: bool,
}

fn visits(days: &[Option<Runs>; 2], dir: f64, station: usize) -> [Vec<Entry>; 2] {
    days.each_ref().map(|runs| {
        let mine = runs.iter().flat_map(|r| r.iter()).filter(|r| r.dir == dir);
        let entry = |run: &Arc<Run>| {
            let visit = Visit::of(run, station)?;
            let first = run.calls.first()?.station == station as f64;
            let last = run.calls.last()?.station == station as f64;
            Some(Entry { run: run.clone(), visit, first, last })
        };
        mine.filter_map(entry).collect()
    })
}

pub struct Road {
    pub line: Arc<Line>,
    /// Against or with the distances of the player's line.
    way: f64,
    /// The direction of the line, as in its timetable.
    pub dir: f64,
    x: f64,
    rise: f64,
    /// Side of the island.
    side: f64,
    /// By service day (weekday, holiday).
    visits: [Vec<Entry>; 2],
    current: Option<(usize, usize)>,
    station: Platform,
    branch: Option<branches::Branch>,
    pub shown: Shown,
}
pub struct Across {
    pub roads: Vec<Road>,
}
impl Across {
    /// None where the line does not call at the interchange. `read` gives a
    /// file of the data folder.
    pub fn open(c: &Course, net: &Network, read: impl Fn(&str) -> Option<Vec<u8>>) -> Option<Self> {
        let Some(st) = c.stations.iter().find(|s| s.layout.as_deref() == Some("stacked") && matches!(&*s.stop.code, "902" | "A05")) else {
            return branches::open(c, net, read);
        };
        let own = gimpo_layout(st, c.dir);
        let lines = [("K9", "902"), ("Ke", "A05")].map(|(key, code)| {
            let line = net.iter().find(|l| l.code == key)?;
            let station = line.stops.iter().position(|s| s.code == code)?;
            let runs = [0., 1.].map(|day| read(&runs_file(key, day)).and_then(|f| read_runs(&f, key).ok()));
            Some((line.clone(), station, runs))
        });
        let mut roads = vec![];
        for layout in [own, own.other()] {
            for (i, found) in lines.iter().enumerate() {
                let nine = i == 0;
                let same = layout.upper == own.upper;
                let Some((line, station, runs)) = found.as_ref().filter(|_| !(same && nine == own.nine)) else { continue };
                let dir = if nine == layout.upper { 1. } else { -1. };
                roads.push(Self::road(st, line, &layout, nine, dir, same, visits(runs, dir, *station)));
            }
        }
        Some(Self { roads })
    }
    fn road(st: &Platform, line: &Arc<Line>, layout: &GimpoLayout, nine: bool, dir: f64, same: bool, visits: [Vec<Entry>; 2]) -> Road {
        let u = if nine { 0. } else { layout.airport_track - layout.nine_track };
        let x = if nine { layout.nine_track } else { layout.airport_track };
        let rise = if same { 0. } else if layout.upper { LEVEL } else { -LEVEL };
        let side = if nine { js::sign(layout.airport_track - x) } else { -js::sign(u) };
        // Both lines run to the east on B3 and to the west on B4.
        Road {
            line: line.clone(), way: if same { 1. } else { -1. }, dir, x, rise, side, visits,
            station: st.clone(), current: None, branch: None, shown: Shown::default(),
        }
    }
    pub fn near(&self, d: f64) -> bool {
        self.roads.iter().any(|road| road.near(d))
    }
    /// `d` is the player's place, `time` that of the service day `day`. The
    /// other basement is only seen by somebody at `eye` who has left the train.
    pub fn update(&mut self, c: &Course, d: f64, day: usize, time: f64, eye: Vector3) {
        let day = day.min(1);
        let mut single = None;
        for (index, road) in self.roads.iter_mut().enumerate() {
            road.current = None;
            road.shown.cars.clear();
            road.shown.updated = false;
            road.shown.edge = None;
            if !road.near(d) {
                continue;
            }
            if road.rise != 0. {
                let p = c.frame(road.station.d);
                if ((eye.z - p.z) * p.dx - (eye.x - p.x) * p.dz).abs() <= 1.7 {
                    continue;
                }
            }
            let all = road.visits[day].iter().enumerate().filter_map(|(i, entry)| {
                let (s, v, stands) = entry.visit.at(time);
                // No approach before an origin or departure beyond a terminus.
                if s.abs() > NEAR || s < 0. && entry.first || s > 0. && entry.last {
                    return None;
                }
                Some((i, s, v, stands))
            });
            let Some((i, s, v, stands)) = all.min_by(|a, b| a.1.abs().total_cmp(&b.1.abs())) else { continue };
            if let Some(branch) = &road.branch {
                branch.pose(&mut road.shown, &road.station, s, v, stands);
                if !road.shown.updated {
                    continue;
                }
                // Sindorim's platform 3 is a single road for both directions.
                if road.line.code == "K2D" && single.is_none_or(|(_, away)| s.abs() < away) {
                    single = Some((index, s.abs()));
                }
            } else {
                road.pose(c, s, v, stands);
            }
            road.current = Some((day, i));
        }
        if let Some((occupied, _)) = single {
            for (i, road) in self.roads.iter_mut().enumerate() {
                if i != occupied && road.line.code == "K2D" {
                    road.current = None;
                    road.shown.cars.clear();
                    road.shown.updated = false;
                    road.shown.edge = None;
                }
            }
        }
    }
    /// Where the doors of these trains are open: a point beside each train at
    /// the height of the rails, and how far.
    pub fn doors(&self, c: &Course) -> Vec<([f64; 3], f64)> {
        let open = |r: &Road| {
            let m = &r.shown.motion;
            let point = r.shown.edge.unwrap_or_else(|| {
                let sign = c.layout_sign(r.station.d);
                let p = c.place(r.station.d, (r.x + r.side * r.line.train.width / 2.) * sign, r.rise);
                [p.x, p.y, p.z]
            });
            (point, m.left.max(m.right))
        };
        self.roads.iter().filter(|r| r.shown.updated && r.shown.motion.standing).map(open).collect()
    }
}
impl Road {
    fn near(&self, d: f64) -> bool {
        (self.station.d - d).abs() < NEAR || self.branch.as_ref().is_some_and(|b| b.near(d))
    }
    /// Timetable identity for the train on this road, including its actual destination.
    pub fn current(&self) -> Option<&Run> {
        let (day, i) = self.current?;
        Some(&self.visits[day][i].run)
    }
    /// The train `s` metres past its place.
    fn pose(&mut self, c: &Course, s: f64, v: f64, stands: Option<[f64; 2]>) {
        let st = &self.station;
        let t = &self.line.train;
        let sign = c.layout_sign(st.d);
        let point = |d: f64| c.place(d, self.x * sign, self.rise);
        let middle = st.d + self.way * s;
        for car in 0..t.count as usize {
            let at = middle + self.way * (t.count / 2. - 0.5 - car as f64) * t.length;
            // The opaque cap clips the coach as it enters the tunnel. Keep
            // its centre another half-car past tail clearance, on both the
            // approach and departure, including between successive updates.
            if (at - st.d).abs() > st.half + STUB + t.length {
                continue;
            }
            let (p, front, back) = (point(at), point(at + self.way * 4.), point(at - self.way * 4.));
            let yaw = js::atan2(back.x - front.x, back.z - front.z);
            self.shown.cars.push(CarPose { car, wire: t.wire, position: [p.x, p.y, p.z], rotation: [self.way * p.pitch, yaw, 0.] });
        }
        if self.shown.cars.is_empty() {
            return;
        }
        let door = stands.map_or(0., |[since, left]| clamp((since - 1.).min(left - 3.) / 1.9, 0., 1.));
        // 문 쪽이 +1이면 열차의 오른쪽이다(`Simulation::right`).
        let left = self.way * self.side * sign < 0.;
        self.shown.updated = true;
        self.shown.motion = Motion {
            speed: v * 3.6,
            left: if left { door } else { 0. },
            right: if left { 0. } else { door },
            station: st.index,
            standing: stands.is_some(),
            limit: SPEED * 3.6,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_ends_of_each_guest_tunnel_keep_partial_coaches_on_their_own_level() {
        use crate::seoul::network::{Database, departure, seoul_network};
        let read = |name: &str| crate::seoul::city::read(&format!("data/{name}")).ok();
        let db = Database::read(&read("seoul.json").unwrap()).unwrap();
        let net = seoul_network(&db);
        let index = db.route("K9").stops.iter().position(|s| s.code == "902").unwrap();
        for dir in [1., -1.] {
            let (plan, tracks) = departure(&db, "K9", index, dir, None, None);
            let c = Course::new(&plan.line, dir, &tracks);
            let mut across = Across::open(&c, &net, read).unwrap();
            assert_eq!(across.roads.len(), 3);
            for road in &mut across.roads {
                let (count, length) = (road.line.train.count, road.line.train.length);
                let (d, cap) = (road.station.d, road.station.half + STUB);
                for sign in [-1., 1.] {
                    for car in 0..count as usize {
                        for past in [-0.45, 0., 0.45, 1.5] {
                            let at = sign * (cap + past * length);
                            let s = at - (count / 2. - 0.5 - car as f64) * length;
                            road.shown = Shown::default();
                            road.pose(&c, s, SPEED, None);
                            let pose = road.shown.cars.iter().find(|p| p.car == car);
                            if past > 1. {
                                assert!(pose.is_none());
                            } else {
                                let p = c.place(d + road.way * at, road.x * c.layout_sign(d), road.rise);
                                let [x, y, z] = pose.unwrap().position;
                                assert!((x - p.x).hypot(y - p.y).hypot(z - p.z) < 0.001);
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn gimpo_directs_keep_their_pass_and_number() {
        use crate::seoul::network::{Database, departure, seoul_network};
        let read = |name: &str| crate::seoul::city::read(&format!("data/{name}")).ok();
        let db = Database::read(&read("seoul.json").unwrap()).unwrap();
        let net = seoul_network(&db);
        let index = db.route("K9").stops.iter().position(|s| s.code == "902").unwrap();
        for dir in [1., -1.] {
            let (plan, tracks) = departure(&db, "K9", index, dir, None, None);
            let c = Course::new(&plan.line, dir, &tracks);
            let mut a = Across::open(&c, &net, read).unwrap();
            let st = c.stations.iter().find(|s| s.stop.code == "902").unwrap();
            let p = c.frame(st.d);
            let eye = Vector3 { x: p.x, y: p.y, z: p.z };
            for day in [0, 1] {
                let airport = &a.roads[0];
                assert_eq!(airport.line.code, "Ke");
                let through: Vec<_> = airport.visits[day].iter().filter_map(|v| {
                    let Visit::Pass(time) = v.visit else { return None };
                    Some((v.run.number.clone(), time))
                }).collect();
                assert_eq!(through.len(), 26);
                for (number, time) in through {
                    a.update(&c, st.d, day, time, eye);
                    let road = &a.roads[0];
                    assert_eq!(road.current().unwrap().number, number);
                    assert!(road.shown.updated && !road.shown.motion.standing && road.shown.open() == 0.);
                    assert!(a.roads[1..].iter().all(|r| r.current().is_none()));
                }
            }
        }
    }

    #[test]
    fn a_train_comes_stands_and_leaves() {
        let visit = Visit::Stop([1000., 1030.]);
        let (s, v, stands) = visit.at(960.);
        assert!(s < -400. && v == SPEED && stands.is_none());
        let mut last = s;
        for i in 0..=1100 {
            let (s, v, stands) = visit.at(960. + f64::from(i) / 10.);
            assert!(s >= last - 1e-9 && s - last <= SPEED * 0.1 + 1e-6, "no jump at {i}");
            assert_eq!(stands.is_some(), v == 0.);
            last = s;
        }
        assert!(last > 400.);
        assert_eq!(visit.at(1010.).2, Some([10., 20.]));
        assert!(Visit::Pass(1000.).at(1000.).2.is_none());
    }
}
