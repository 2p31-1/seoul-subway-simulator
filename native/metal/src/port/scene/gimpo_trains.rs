//! Trains at Gimpo Airport on the roads that are not the player's: the airport
//! railroad across the island from Line 9 or the other way round, and both
//! lines on the other basement. They come, stand and leave by the timetables
//! of their own lines (`data/service`). How they brake is an estimate.
use super::gimpo_banks::LEVEL;
use super::gimpo_transfer::{GimpoLayout, STUB, gimpo_layout};
use super::traffic::{CarPose, Motion, Shown};
use crate::course::{Course, Platform};
use crate::geom::Vector3;
use crate::js;
use crate::lines::{Line, Network, clamp};
use crate::seoul::service::{Run, read_runs, runs_file};
use std::sync::Arc;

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
    visits: [Vec<Visit>; 2],
    pub shown: Shown,
}
pub struct Across {
    station: Platform,
    pub roads: Vec<Road>,
}
impl Across {
    /// None where the line does not call at the interchange. `read` gives a
    /// file of the data folder.
    pub fn open(c: &Course, net: &Network, read: impl Fn(&str) -> Option<Vec<u8>>) -> Option<Self> {
        let st = c.stations.iter().find(|s| s.layout.as_deref() == Some("stacked") && matches!(&*s.stop.code, "902" | "A05"))?;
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
                let visits = runs.each_ref().map(|runs| {
                    let mine = runs.iter().flat_map(|r| r.iter()).filter(|r| r.dir == dir);
                    mine.filter_map(|r| Visit::of(r, *station)).collect()
                });
                roads.push(Self::road(line, &layout, nine, dir, same, visits));
            }
        }
        Some(Self { station: st.clone(), roads })
    }
    fn road(line: &Arc<Line>, layout: &GimpoLayout, nine: bool, dir: f64, same: bool, visits: [Vec<Visit>; 2]) -> Road {
        let u = if nine { 0. } else { layout.airport_track - layout.nine_track };
        let x = if nine { layout.nine_track } else { layout.airport_track };
        let rise = if same { 0. } else if layout.upper { LEVEL } else { -LEVEL };
        let side = if nine { js::sign(layout.airport_track - x) } else { -js::sign(u) };
        // Both lines run to the east on B3 and to the west on B4.
        Road { line: line.clone(), way: if same { 1. } else { -1. }, dir, x, rise, side, visits, shown: Shown::default() }
    }
    pub fn near(&self, d: f64) -> bool {
        (self.station.d - d).abs() < NEAR
    }
    /// `d` is the player's place, `time` that of the service day `day`. The
    /// other basement is only seen by somebody at `eye` who has left the train.
    pub fn update(&mut self, c: &Course, d: f64, day: usize, time: f64, eye: Vector3) {
        let (near, st) = (self.near(d), &self.station);
        let p = c.frame(st.d);
        let out = ((eye.z - p.z) * p.dx - (eye.x - p.x) * p.dz).abs() > 1.7;
        for road in &mut self.roads {
            road.shown.cars.clear();
            road.shown.updated = false;
            if !near || road.rise != 0. && !out {
                continue;
            }
            let all = road.visits[day.min(1)].iter().map(|v| v.at(time));
            let Some((s, v, stands)) = all.min_by(|a, b| a.0.abs().total_cmp(&b.0.abs())) else { continue };
            road.pose(c, st, s, v, stands);
        }
    }
    /// Where the doors of these trains are open: a point beside each train at
    /// the height of the rails, and how far.
    pub fn doors(&self, c: &Course) -> Vec<([f64; 3], f64)> {
        let sign = c.layout_sign(self.station.d);
        let open = |r: &Road| {
            let m = &r.shown.motion;
            let p = c.place(self.station.d, (r.x + r.side * r.line.train.width / 2.) * sign, r.rise);
            ([p.x, p.y, p.z], m.left.max(m.right))
        };
        self.roads.iter().filter(|r| r.shown.updated && r.shown.motion.standing).map(open).collect()
    }
}
impl Road {
    /// The train `s` metres past its place.
    fn pose(&mut self, c: &Course, st: &Platform, s: f64, v: f64, stands: Option<[f64; 2]>) {
        let t = &self.line.train;
        let sign = c.layout_sign(st.d);
        let point = |d: f64| c.place(d, self.x * sign, self.rise);
        let middle = st.d + self.way * s;
        for car in 0..t.count as usize {
            let at = middle + self.way * (t.count / 2. - 0.5 - car as f64) * t.length;
            // Behind the dark end of the tunnel nothing is seen of it.
            if (at - st.d).abs() > st.half + STUB - t.length / 2. {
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
