//! src/scene/intercity.ts
//!
//! Which intercity trains are near, and where their cars stand. The models
//! belong to the renderer, which keeps one per `Train::id`.
use super::gwangmyeong::gwangmyeong_layout;
use super::gwangmyeong_yard;
use super::wide_yards::suwon_main;
use super::han::han_layout;
use super::yongsan_north_yard::yongsan_north_pairs;
use crate::seoul::map::l1::{open_roads, seen};
use super::way::{far_siding_at, gap_at, siding_at};
use super::yeongdeungpo::yeongdeungpo_axis;
use super::yongsan_traffic::{YongsanTraffic, yongsan_cars, yongsan_traffic};
use crate::course::{Course, Frame};
use crate::js;
use crate::lines::Dir;
use crate::seoul::drive_state::DriveState;
pub use crate::seoul::intercity_schedule::*;
use crate::seoul::track_spacing::JUNGNANG_FORK;

fn gwangmyeong(c: &Course) -> Option<f64> {
    let station = c.stations.iter().find(|s| s.stop.name == "광명").filter(|_| c.line.code == "K1G")?;
    Some(gwangmyeong_layout(station.d, c.dir).center)
}

/// The Jungang and Gyeongchun routes overlap through Jungnang. Beyond the
/// Mangwoo-line crossover (OSM 404546101), a KTX cannot follow the Kf player
/// north to the Gyeongchun platforms. Distances increase towards Mangwoo.
#[derive(Clone, Copy, Debug)]
struct Corridor {
    west: f64,
    east: f64,
}
fn jungang(c: &Course) -> Option<Corridor> {
    let gyeongchun = c.line.code == "Kf";
    if !gyeongchun && c.line.code != "Kc" {
        return None;
    }
    let at = |code: &str| Some(c.stations.iter().find(|s| s.stop.code == code)?.d * c.dir);
    // Trains share the mains from Cheongnyangni. They come and go halfway,
    // out of sight of both platforms, not beside the one at Hoegi.
    Some(Corridor { west: (at("K117")? + at("K118")?) / 2., east: if gyeongchun { at("K119")? + JUNGNANG_FORK } else { at("K121")? } })
}

/// The lateral positions of the roads intercity trains run on.
#[derive(Clone, Copy, Debug)]
pub struct Roads {
    jungang: Option<Corridor>,
}
impl Roads {
    pub fn new(c: &Course) -> Self {
        Self { jungang: jungang(c) }
    }
    /// `intercityAxis`: `None` where no separate road is modelled.
    pub fn axis(&self, c: &Course, path: &Path, d: f64) -> Option<f64> {
        let down = path.forward * c.dir > 0.;
        let one = c.line.code.starts_with("K1");
        let clear = |x: f64, distance: f64| (distance >= 3.6).then_some(x);
        if let Some(han) = han_layout(c, d) {
            // A Gyeongbu express player may already be on the main pair.
            if han.pair == 4 {
                return None;
            }
            // North of the hall the rails lie as surveyed (yongsan_north_yard.rs).
            let north = |c: &Course, d: f64| yongsan_north_pairs(c, d).map(|pairs| pairs[1]);
            let mains = seen(c, d, &north).or_else(|| north(c, d)).unwrap_or([han.positions[4], han.positions[5]]);
            let x = mains[usize::from(!down)];
            return clear(x, x.abs().min((x - han.gap).abs()).min((mains[0] - mains[1]).abs()));
        }
        let station = c.nearest(d);
        let code = station.stop.code.as_str();
        if code == "139" && one && (d - station.d).abs() < 475. {
            let x = yeongdeungpo_axis(c, station, d, down);
            return clear(x, x.abs().min((x - gap_at(c, d)).abs()));
        }
        if c.line.code == "K1G" && station.stop.name == "광명" {
            if !path.via_gm {
                return None;
            }
            let road = match (path.stop_gm, down) {
                (true, true) => 2,
                (true, false) => 5,
                (false, true) => 3,
                (false, false) => 4,
            };
            // Through the hall and on along the same roads into the tunnels, as
            // far as the shuttle takes over the rails.
            return gwangmyeong_yard::offset(c, road, d).filter(|x| js::min(x.abs(), (x - gap_at(c, d)).abs()) > 3.6);
        }
        if c.tunnel(d) {
            return None;
        }
        let siding = station.siding.as_deref();
        if let Some(road) = self.jungang {
            let at = d * c.dir;
            if at > road.east && c.line.code == "Kf" {
                return None;
            }
            if at >= road.west && at <= road.east {
                // The two through roads continue across the points. Running out
                // of siding is not the end of the physical route.
                let refuge = matches!(siding, Some("through" | "outer"));
                return Some(match (path.forward > 0., refuge) {
                    (true, true) => siding_at(c, d),
                    (true, false) => 0.,
                    (false, true) => far_siding_at(c, d),
                    (false, false) => gap_at(c, d),
                });
            }
        }
        if code == "P155" && one {
            return suwon_main(c, station, d, down);
        }
        // Beside the local roads the trunk draws the mains themselves.
        if let Some(mains) = open_roads(c, d).filter(|_| one && c.line.shared) {
            let south = code.strip_prefix('P').and_then(|n| n.parse::<u32>().ok()).is_some_and(|n| n > 144);
            let x = mains[if down { 2 } else { 3 }][0];
            return clear(x, js::min(x.abs(), (x - gap_at(c, d)).abs())).filter(|_| !(path.via_gm && south));
        }
        siding?;
        if one {
            // Never continue a southbound train onto the Incheon or Seodongtan spur.
            let number = code.strip_prefix('P').filter(|n| n.len() == 3).and_then(|n| n.parse::<u32>().ok());
            let number = number.filter(|n| (142..=179).contains(n))?;
            if path.via_gm && number > 144 {
                return None;
            }
            // The Gunpo outer road and Dangjeong inner road switch sides at the
            // midpoint. No continuous third track is modelled through this throat.
            let next = if d > station.d { Some(station.index + 1) } else { station.index.checked_sub(1) };
            if let Some(next) = next.and_then(|i| c.stations.get(i))
                && next.parallel
                && (siding == Some("flank") || next.siding.as_deref() == Some("flank"))
                && (d - (station.d + next.d) / 2.).abs() < 220.
            {
                return None;
            }
        }
        // The inner road of the trains back is not always the mirror image of the one out.
        let (x, far, gap) = (siding_at(c, d), far_siding_at(c, d), gap_at(c, d));
        let (own, other) = if path.forward > 0. { (x, far) } else { (far, x) };
        (js::min_of([own.abs(), (gap - own).abs(), (own - other).abs()]) >= 3.6).then_some(own)
    }

    /// How far the mains lie above the player's rails, as beside the ramps of the local roads.
    pub fn level(&self, c: &Course, d: f64) -> f64 {
        let mains = open_roads(c, d).filter(|_| c.line.shared && c.line.code.starts_with("K1"));
        mains.map_or(0., |r| r[2][1])
    }

    /// Reserve the whole formation before adding any cars. Through trains can
    /// pass a local on its platform road but cannot occupy the same track after
    /// the merge. Test the visible opposing train too, including free-run traffic.
    fn clear_formation(&self, c: &Course, path: &Path, at: f64, half: f64, position: f64, opposing: &[[f64; 2]]) -> bool {
        let count = (2. * half / 4.).ceil() as usize;
        let mut previous: Option<f64> = None;
        for i in 0..=count {
            let d = at - half + 2. * half * i as f64 / count as f64;
            let Some(x) = self.axis(c, path, d) else { return false };
            if previous.is_some_and(|p| (x - p).abs() > 1.5) {
                return false;
            }
            previous = Some(x);
            if x.abs() < 3.6 && (d - position).abs() < c.half_train + 6. {
                return false;
            }
            if !opposing.is_empty() && (x - gap_at(c, d)).abs() < 3.6 {
                let p = c.place(d, x * c.layout_sign(d), 0.);
                let near = |car: &[f64; 2]| js::hypot(&[p.x - car[0], p.z - car[1]]) < c.length_of_car / 2. + 6.;
                if opposing.iter().any(near) {
                    return false;
                }
            }
        }
        true
    }
}

/// Identifies one timetabled train for as long as the traffic lives.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TrainId {
    Road(usize),
    /// On the single-track flyover at Yongsan.
    Flyover(usize),
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CarPose {
    /// Place in the formation, from the leading end.
    pub car: usize,
    pub position: [f64; 3],
    /// Radians about x, y and z, applied in the order YXZ.
    pub rotation: [f64; 3],
}
#[derive(Clone, Debug)]
pub struct Train {
    pub id: TrainId,
    pub kind: IntercityKind,
    /// The visible cars only.
    pub cars: Vec<CarPose>,
}
fn pose(car: usize, p: &Frame, q: &Frame, forward: Dir) -> CarPose {
    CarPose {
        car,
        position: [(p.x + q.x) / 2., (p.y + q.y) / 2., (p.z + q.z) / 2.],
        rotation: [
            js::atan2(q.y - p.y, js::hypot(&[q.x - p.x, q.z - p.z])),
            js::atan2(p.x - q.x, p.z - q.z),
            forward * (p.roll + q.roll) / 2.,
        ],
    }
}
struct Occupied {
    center: f64,
    half: f64,
    forward: f64,
}

pub struct IntercityTraffic {
    paths: Vec<Path>,
    crossing: Option<YongsanTraffic>,
    roads: Roads,
    /// In the order they appeared.
    trains: Vec<Train>,
    active: Vec<TrainId>,
    occupied: Vec<Occupied>,
    poses: Vec<CarPose>,
}
impl IntercityTraffic {
    /// `None` on lines that share no corridor with intercity trains.
    pub fn new(c: &Course) -> Option<Self> {
        supported(&c.line.code).then(|| Self {
            paths: intercity_paths(c, &ROWS, gwangmyeong(c)),
            crossing: yongsan_traffic(c, &ROWS),
            roads: Roads::new(c),
            trains: vec![],
            active: vec![],
            occupied: vec![],
            poses: vec![],
        })
    }
    /// The kinds of train that can turn up here.
    pub fn kinds(&self) -> impl Iterator<Item = IntercityKind> {
        let bridge = self.crossing.as_ref().map(|_| IntercityKind::Eum);
        self.paths.iter().map(|p| p.kind).chain(bridge)
    }
    pub fn trains(&self) -> &[Train] {
        &self.trains
    }
    pub fn paths(&self) -> &[Path] {
        &self.paths
    }
    /// Takes the poses gathered for a train.
    fn place(&mut self, id: TrainId, kind: IntercityKind) {
        self.active.push(id);
        let i = self.trains.iter().position(|t| t.id == id).unwrap_or_else(|| {
            self.trains.push(Train { id, kind, cars: Vec::with_capacity(kind.lengths().len()) });
            self.trains.len() - 1
        });
        std::mem::swap(&mut self.trains[i].cars, &mut self.poses);
    }
    /// `opposing` holds x and z of every visible car of the opposing subway train.
    pub fn update(&mut self, sim: &DriveState, opposing: &[[f64; 2]]) {
        let c = sim.course;
        let clock = intercity_clock(sim);
        let position = sim.position;
        self.active.clear();
        self.occupied.clear();
        for index in 0..self.paths.len() {
            let path = &self.paths[index];
            let Some(at) = position_on_day(&path.calls, path.forward, path.days, clock) else { continue };
            // The station at Gwangmyeong is looked through from one tunnel to the
            // other. Its trains leave the scene only deep in the dark.
            let yard = c.line.code == "K1G" && path.via_gm;
            if at < position - if yard { 1000. } else { 440. } || at > position + if yard { 1000. } else { 850. } {
                continue;
            }
            let (kind, forward) = (path.kind, path.forward);
            let lengths = kind.lengths();
            let half = lengths.iter().fold(0., |a, b| a + b) / 2.;
            // Coupled services can appear under two numbers in the published
            // timetable. Also prevent interpolated trains on one road overlapping.
            if self.occupied.iter().any(|p| p.forward == forward && (p.center - at).abs() < p.half + half + 20.) {
                continue;
            }
            let whole = self.roads.jungang.is_some_and(|road| at * c.dir + half >= road.west && at * c.dir - half <= road.east);
            if whole
                && (at < position - c.half_train - 90.
                    || at > position + c.half_train + 600.
                    || !self.roads.clear_formation(c, path, at, half, position, opposing))
            {
                continue;
            }
            self.poses.clear();
            let mut remaining = half;
            for (i, length) in lengths.iter().enumerate() {
                let center = at + forward * (remaining - length / 2.);
                remaining -= length;
                if !whole {
                    let behind = if yard { 800. } else { 90. };
                    let ahead = if yard { 800. } else if c.tunnel(center) { 310. } else { 600. };
                    if center < position - c.half_train - behind || center > position + c.half_train + ahead {
                        continue;
                    }
                }
                let span = length * 0.35 * forward;
                let Some(a) = self.roads.axis(c, path, center - span) else { continue };
                let Some(b) = self.roads.axis(c, path, center + span) else { continue };
                if (a - b).abs() > 3.5 {
                    continue;
                }
                if forward > 0. {
                    // Leave the road free for an express overtaking the player here.
                    let pass = c.track.service.as_ref().and_then(|s| s.times.get(&c.nearest(center).i));
                    let overtake = pass.and_then(|p| p.pass_at.filter(|t| *t != 0.).zip(p.leave.filter(|t| *t != 0.)));
                    let now = sim.service_time();
                    if overtake.is_some_and(|(from, to)| now >= from - 26. && now <= to + 26.) {
                        continue;
                    }
                }
                let p = c.place(center - span, a * c.layout_sign(center - span), self.roads.level(c, center - span));
                let q = c.place(center + span, b * c.layout_sign(center + span), self.roads.level(c, center + span));
                self.poses.push(pose(i, &p, &q, forward));
            }
            if self.poses.is_empty() || whole && self.poses.len() != lengths.len() {
                continue;
            }
            self.place(TrainId::Road(index), kind);
            self.occupied.push(Occupied { center: at, half, forward });
        }
        if let Some(id) = self.flyover(sim, clock) {
            self.place(id, IntercityKind::Eum);
        }
        let active = &self.active;
        self.trains.retain(|t| active.contains(&t.id));
    }
    /// Gathers the poses of the train on the flyover, if any.
    fn flyover(&mut self, sim: &DriveState, clock: IntercityClock) -> Option<TrainId> {
        let YongsanTraffic { rail, paths } = self.crossing.as_ref()?;
        let (c, position) = (sim.course, sim.position);
        if position < rail.from || position > rail.to {
            return None;
        }
        let lengths = IntercityKind::Eum.lengths();
        let half = lengths.iter().fold(0., |a, b| a + b) / 2.;
        for (index, path) in paths.iter().enumerate() {
            let calls = path.calls.each_ref().map(|q| Call { at: q.at, time: q.time, pass: false });
            let Some(at) = position_on_day(&calls, path.forward, path.days, clock) else { continue };
            if at < rail.track.start || at > rail.track.end {
                continue;
            }
            // The bridge is streamed in the same sections as the player's rails.
            // Do not let an entire train appear beyond the last loaded deck.
            let center = rail.yongsan + c.dir * at;
            let back = rail.from.max(position - c.half_train - 105.);
            let front = rail.to.min(position + c.half_train + if c.tunnel(position) { 330. } else { 620. });
            if center - half < back || center + half > front {
                continue;
            }
            let Some(cars) = yongsan_cars(rail, path, at, lengths) else { continue };
            self.poses.clear();
            let pose = |(i, [p, q]): (usize, &[_; 2])| pose(i, &Frame::from(*p), &Frame::from(*q), path.forward);
            self.poses.extend(cars.iter().enumerate().map(pose));
            // Both directions share the single physical alignment.
            return Some(TrainId::Flyover(index));
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::course::Track;
    use crate::oracle::{Value, check, line, track};
    use crate::seoul::intercity_schedule::tests::{kind_name, plan, state};
    use crate::seoul::service::{Call as Timed, Service};
    use std::cell::Cell;
    use std::sync::Arc;

    fn train(t: &Train) -> Value {
        let (road, index) = match t.id {
            TrainId::Road(i) => ("road", i),
            TrainId::Flyover(i) => ("flyover", i),
        };
        let car = |p: &CarPose| {
            let ([x, y, z], [a, b, c]) = (p.position, p.rotation);
            Value::from([p.car as f64, x, y, z, a, b, c])
        };
        Value::List(vec![road.into(), index.into(), kind_name(t.kind).into(), Value::List(t.cars.iter().map(car).collect())])
    }
    #[test]
    fn same_as_web() {
        let (road, flyover) = (Cell::new(0), Cell::new(0));
        check("scene/intercity", |_, input| {
            let line = Arc::new(line(&input["line"]));
            let run = |run: &Value| {
                let s = &run["service"];
                let row = |e: &Value| {
                    let t = &e[1];
                    let call = Timed {
                        station: t[0].num(),
                        arr: t[1].num(),
                        dep: t[2].num(),
                        pass_at: Some(t[3].num()),
                        other: Some(t[4].text().into()),
                        leave: Some(t[5].num()),
                    };
                    (e[0].text().parse().unwrap(), call)
                };
                let service = Arc::new(Service {
                    start: s["start"].num(),
                    day: Some(s["day"].num()),
                    times: s["times"].list().iter().map(row).collect(),
                    ..Service::default()
                });
                let track = Arc::new(Track { service: Some(service.clone()), ..track(&input["track"]) });
                let c = Course::new(&line, input["dir"].num(), &[(line.code.clone(), [track.clone(), track])].into());
                let plan = plan(&c, Some(service));
                let mut traffic = IntercityTraffic::new(&c);
                let tick = |t: &Value| {
                    let Some(traffic) = &mut traffic else { return Value::List(vec![]) };
                    let opposing: Vec<[f64; 2]> = t[2].list().iter().map(|p| [p[0].num(), p[1].num()]).collect();
                    traffic.update(&state(&c, &plan, t[0].num(), t[1].num()), &opposing);
                    for t in traffic.trains() {
                        let seen = if matches!(t.id, TrainId::Road(_)) { &road } else { &flyover };
                        seen.set(seen.get() + t.cars.len());
                    }
                    Value::List(traffic.trains().iter().map(train).collect())
                };
                Value::List(run["ticks"].list().iter().map(tick).collect())
            };
            Value::List(input["runs"].list().iter().map(run).collect())
        });
        println!("cars on the main roads {}, on the flyover {}", road.get(), flyover.get());
        assert!(road.get() > 10000 && flyover.get() > 100);
    }
}
