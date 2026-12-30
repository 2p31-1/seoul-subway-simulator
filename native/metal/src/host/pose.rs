//! One pose (an entry of scripts/parity/poses.json): the simulation and the
//! scene, drawn off screen.
//!
//! ```sh
//! seoul-metal --headless --mute --scene pose.json --native --capture out.png [--frames N] [--size WxH]
//! ```
//!
//! `--act door|run` then works the doors or the power handle for `--seconds`
//! in steps of 1/`--fps`, and keeps `--marks` pictures as out.png.1.png and so
//! on.
use seoul_render::{
    frame::Frame,
    grade::Grade,
    scene::{Renderer, Stats},
    tool::save,
};
use seoul_port::course::Course;
use seoul_port::lines::{Line, Stop};
use seoul_port::session::Pick;
use seoul_port::geom::v3;
use seoul_port::model::SceneSink;
use seoul_port::scene::flight::Stand;
use seoul_port::scene::world::{RailWorld, floor_plane::floor_in_view, lighting::probe_position, view::{Mode, buffer_size}};
use seoul_port::seoul::city::set_source_dir;
use seoul_port::seoul::environment::{Preferences, Quality, Weather, environmental_start};
use seoul_port::seoul::network::{Database, boardable, departure, seoul_network};
use seoul_port::seoul::service::{Booking, Runs, corridor, departures, read_runs, runs_file};
use seoul_port::simulation::{Cause, self, Phase, Reverser, Simulation};
use serde::Deserialize;
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

#[derive(Clone, Debug, Deserialize)]
#[serde(default)]
pub struct Pose {
    route: String,
    station: String,
    dir: f64,
    offset: f64,
    view: String,
    /// Degrees to the right and up.
    yaw: f64,
    pitch: f64,
    fov: Option<f64>,
    orbit: Option<Orbit>,
    /// Eye and target in world coordinates.
    world: Option<[f64; 6]>,
    /// The car of a passenger, counted from the front, and whether they sit.
    car: usize,
    seated: bool,
    /// Along the track from the train, to the right and up.
    spot: Option<[f64; 3]>,
    time: String,
    date: Option<String>,
    weather: String,
    /// How hard it rains or snows, 0 to 100.
    fall: f64,
    /// Trains ahead and behind on the same road, for a trip of the timetable.
    trains: bool,
    /// An intercity train stands this many metres before the train, where it
    /// shares the road. Needs `trains`.
    intercity: Option<f64>,
    /// km/h
    speed: f64,
    notch: i32,
    doors: bool,
    headlight: bool,
    foglight: bool,
    /// The switch of the lamp in the cab. Left out, it is off while the train runs.
    cab_lamp: Option<bool>,
    elapsed: f64,
    vehicle: String,
    /// The first train of the timetable from `HH:MM`, on a weekday unless
    /// `holiday` is set.
    service: Option<String>,
    /// The train of the timetable with this number, at the time it is here:
    /// `elapsed` seconds after it arrived, or came past.
    train: Option<String>,
    holiday: bool,
    /// Boarded at this station of Line 2 and come round to it: "before" at the
    /// end of the lap, "after" at the start of the next one.
    lap: Option<String>,
    prefs: Choices,
    /// Settings changed after the scene has been drawn.
    pub then: Option<Change>,
    /// The train leaves the rails here.
    pub derail: Option<Accident>,
}
/// `t`: seconds since then, `after`: seconds since the end of the slide.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Accident {
    cause: Option<String>,
    car: usize,
    side: Option<f64>,
    t: f64,
    pub after: f64,
}
/// The ones left out stay as they are.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Change {
    quality: Option<String>,
    terrain: Option<bool>,
    roads: Option<bool>,
    cars: Option<bool>,
    passengers: Option<bool>,
    time: Option<String>,
    weather: Option<String>,
    fall: Option<f64>,
}
/// Settings other than those of the game, under their names there.
#[derive(Clone, Debug, Deserialize)]
#[serde(default)]
struct Choices {
    quality: String,
    terrain: bool,
    roads: bool,
    cars: bool,
    /// `Preferences::shade`와 `soft_shadows`. 없으면 화질을 따른다.
    shade: Option<bool>,
    soft: Option<bool>,
    /// 살갗의 빛 번짐.
    skin: bool,
    /// `Preferences::floor_mirror`.
    mirror: bool,
    /// 화면의 흰색보다 밝은 곳을 붉게 칠한 그림을 남긴다.
    hdr: bool,
    /// 전조등의 빛줄기.
    shafts: bool,
    /// 움직임 흐림. `--frames`를 2 이상 준다.
    blur: bool,
    /// 화소마다 앞 장에서 움직인 쪽과 빠르기를 색으로 칠한 그림을 남긴다. `--frames`를 2 이상 준다.
    motion: bool,
    /// 앱의 촬영에서만 듣는다.
    #[allow(dead_code)]
    upscale: Option<String>,
    /// 구석의 그늘에 광선을 더한다. 하드웨어가 없으면 `--soft-rays`도 준다.
    rays: bool,
    passengers: bool,
    wipers: bool,
}
impl Default for Choices {
    fn default() -> Self {
        Self { quality: "high".into(), terrain: true, roads: true, cars: true, passengers: true, wipers: true, shade: None, soft: None, skin: false, mirror: false, hdr: false, shafts: false, blur: false, motion: false, upscale: None, rays: false }
    }
}
#[derive(Clone, Copy, Debug, Default, Deserialize)]
#[serde(default)]
struct Orbit {
    radius: Option<f64>,
    height: Option<f64>,
}
impl Default for Pose {
    fn default() -> Self {
        Self {
            route: String::new(),
            station: String::new(),
            dir: 1.,
            offset: 0.,
            view: "cab".into(),
            yaw: 0.,
            pitch: 0.,
            fov: None,
            orbit: None,
            world: None,
            car: 0,
            seated: false,
            spot: None,
            time: "12:00".into(),
            date: None,
            weather: "clear".into(),
            fall: seoul_port::drive::fall::USUAL,
            trains: false,
            intercity: None,
            speed: 0.,
            notch: 0,
            doors: false,
            headlight: true,
            foglight: false,
            cab_lamp: None,
            elapsed: 3.,
            vehicle: "312025".into(),
            service: None,
            train: None,
            holiday: false,
            lap: None,
            prefs: Choices::default(),
            then: None,
            derail: None,
        }
    }
}

impl Pose {
    pub fn read(file: &str) -> Result<Self, String> {
        let text = std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
        serde_json::from_str(&text).map_err(|e| format!("{file}: {e}"))
    }
    pub fn fall(&self) -> f64 {
        self.fall
    }
    pub fn camera(&self) -> Result<Mode, String> {
        Ok(match self.view.as_str() {
            "cab" => Mode::Cab,
            "front" => Mode::Front,
            "passenger" => Mode::Passenger,
            "window" => Mode::Window,
            "exterior" => Mode::Exterior,
            "drone" => Mode::Drone,
            "free" => Mode::Free,
            "glide" => Mode::Glide,
            "side" => Mode::Side,
            "top" => Mode::Top,
            "scene" => Mode::Scene,
            other => return Err(format!("시점 {other}")),
        })
    }
    /// The station of the pose among the stops of its line.
    fn at(&self, line: &Line) -> Result<usize, String> {
        let named = |s: &Stop| s.name == self.station || s.code == self.station;
        let at = line.stops.iter().position(|s| named(s) && boardable(&self.route, &s.name));
        at.ok_or_else(|| format!("역 없음 {} {}", self.route, self.station))
    }
    /// The trip that leads to the pose.
    pub fn pick(&self, network: &[Arc<Line>]) -> Result<Pick, String> {
        let line = network.iter().find(|l| l.code == self.route).ok_or_else(|| format!("계통 없음 {}", self.route))?;
        let at = self.at(line)?;
        if let Some(number) = &self.train {
            let booking = self.numbered(number, at)?;
            let index = booking.run.calls[booking.at].station as usize - usize::from(self.route == "K9X");
            return Ok(Pick { key: self.route.clone(), index, dir: self.dir, booking: Some(booking), vehicle: self.vehicle.clone() });
        }
        let from = Posed::origin(self, line.stops.len(), at, |i| boardable(&self.route, &line.stops[i].name));
        let index = from.ok_or("출발역 없음")?;
        let booking = self.service.as_ref().map(|time| self.booking(time, index)).transpose()?;
        Ok(Pick { key: self.route.clone(), index, dir: self.dir, booking, vehicle: self.vehicle.clone() })
    }
    fn runs(&self) -> Result<(f64, Runs), String> {
        let day = f64::from(u8::from(self.holiday));
        let file = seoul_port::seoul::city::read(&format!("data/{}", runs_file(&self.route, day)))?;
        Ok((day, read_runs(&file, &self.route).map_err(|e| format!("시간표: {e}"))?))
    }
    /// A train boarded at its last stop before stop `at`, or there.
    fn numbered(&self, number: &str, at: usize) -> Result<Booking, String> {
        let (day, runs) = self.runs()?;
        let shift = usize::from(self.route == "K9X");
        let key = corridor(&self.route);
        let run = runs.iter().find(|r| r.number == number && r.key == key && r.dir == self.dir).ok_or_else(|| format!("시간표에 없음 {number}"))?.clone();
        let here = run.calls.iter().position(|c| c.station as usize == at + shift).ok_or_else(|| format!("{number}의 길에 없음 {}", self.station))?;
        let open = |j: &usize| {
            let c = &run.calls[*j];
            (*j == 0 || c.arr > 0.) && c.dep > 0. && c.station as usize >= shift
        };
        let to = if self.offset >= -1.25 { here + 1 } else { here };
        let at = (0..to).rev().find(open).ok_or("출발역 없음")?;
        Ok(Booking { run, day, at, runs })
    }
    /// The first departure from `time` on.
    fn booking(&self, time: &str, from: usize) -> Result<Booking, String> {
        let (h, m) = time.split_once(':').and_then(|(h, m)| Some((h.parse::<f64>().ok()?, m.parse::<f64>().ok()?))).ok_or("service HH:MM")?;
        let (day, runs) = self.runs()?;
        let all = departures(&runs, &self.route, from, self.dir, day);
        let found = all.into_iter().find(|b| b.run.calls[b.at].dep >= h * 3600. + m * 60.);
        found.ok_or_else(|| format!("시간표에 없음 {} {time}", self.route))
    }
    /// The station as it was written, a name or a number.
    pub fn station(&self) -> &str {
        &self.station
    }
}

/// Noon in Seoul on an ISO date, in milliseconds.
pub fn noon(date: &str) -> Option<f64> {
    let mut parts = date.split('-').map(|v| v.parse::<i64>().ok());
    let (y, m, d) = (parts.next()??, parts.next()??, parts.next()??);
    let (y, m) = if m <= 2 { (y - 1, m + 9) } else { (y, m - 3) };
    let days = y * 365 + y / 4 - y / 100 + y / 400 + (m * 153 + 2) / 5 + d - 1 - 719468;
    Some(((days * 24 + 3) * 3600000) as f64)
}

fn quality(name: &str) -> Result<Quality, String> {
    match name {
        "high" => Ok(Quality::High),
        "medium" => Ok(Quality::Medium),
        "low" => Ok(Quality::Low),
        other => Err(format!("화질 {other}")),
    }
}
fn weather(name: &str) -> Result<Weather, String> {
    Weather::parse(name).ok_or_else(|| format!("날씨 {name}"))
}

/// A trip standing at a pose.
pub struct Posed {
    pub sim: Simulation,
    pub world: RailWorld,
    pub prefs: Preferences,
    /// Milliseconds of the clock that paces mirrors and monitors.
    now: f64,
    /// The day of the pose, in milliseconds since 1970.
    wall: f64,
    /// Number and name of the station of the pose.
    station: [String; 2],
    /// Seconds since a derailed train has come to rest.
    after: f64,
}

impl Posed {
    /// The trip in the cab at its first station. `arrange` then moves it, the
    /// same steps as `open` and `arrange` of js/host/index.js. The web draws
    /// in between, and takes the reflections of the station from there.
    pub fn open(pose: &Pose, aspect: f64, sink: &mut dyn SceneSink) -> Result<Self, String> {
        let database = seoul_port::seoul::city::read("data/seoul.json")?;
        let database = Database::read(&database).map_err(|e| format!("seoul.json: {e}"))?;
        let network = Arc::new(seoul_network(&database));
        let line = network.iter().find(|l| l.code == pose.route).ok_or_else(|| format!("계통 없음 {}", pose.route))?;
        let at = line.stops[pose.at(line)?].clone();
        let pick = pose.pick(&network)?;
        let (plan, tracks) = departure(&database, &pose.route, pick.index, pose.dir, pick.booking.as_ref(), Some(&pose.vehicle));
        let start = plan.service.as_ref().map(|s| s.start);
        let course = Arc::new(Course::new(&plan.line, plan.dir, &tracks));
        let made = Simulation::new(course.clone(), Arc::new(plan), simulation::Mode::Drive);
        let mut sim = made.map_err(|_| "종점에서 출발할 수 없음")?;
        let quality = quality(&pose.prefs.quality)?;
        let prefs = Preferences {
            quality,
            ballast_3d: quality.near_detail(),
            detailed_trains: quality.near_detail(),
            shade: pose.prefs.shade,
            soft_shadows: pose.prefs.soft,
            floor_mirror: pose.prefs.mirror,
            terrain: pose.prefs.terrain,
            roads: pose.prefs.roads,
            cars: pose.prefs.cars,
            passengers: pose.prefs.passengers,
            wipers: pose.prefs.wipers,
            time: pose.time.clone(),
            weather: weather(&pose.weather)?,
            fall: pose.fall,
            shake: false,
            ..Preferences::default()
        };
        let today = || std::time::SystemTime::UNIX_EPOCH.elapsed().map_or(0., |t| t.as_secs_f64() * 1e3);
        let wall = match &pose.date {
            Some(date) => noon(date).ok_or_else(|| format!("날짜 {date}"))?,
            None => today(),
        };
        sim.environment_start = environmental_start(&prefs, 0., wall, start);
        let mut world = RailWorld::open(&sim, &network, Mode::Cab, aspect, sink)?;
        // The web draws the first station before the train is moved. The
        // cars on its roads set out then.
        world.render(&sim, &prefs, 1e6, 0., true, sink);
        Ok(Self { sim, world, prefs, now: 1e6, wall, station: [at.code, at.name], after: 0. })
    }

    /// The trip begins at a platform, so a place before one needs an
    /// earlier station. `resolve` of js/host/index.js.
    fn origin(pose: &Pose, stops: usize, at: usize, open: impl Fn(usize) -> bool) -> Option<usize> {
        if pose.lap.is_some() {
            return Some(at);
        }
        let ring = pose.route == "K2";
        let edge = if pose.dir == 1. { stops - 1 } else { 0 };
        if pose.offset >= -1.25 && !ring && at != edge {
            return Some(at);
        }
        let mut from = at as i64;
        loop {
            from -= pose.dir as i64;
            if ring {
                from = from.rem_euclid(stops as i64 - 1);
            }
            let i = usize::try_from(from).ok().filter(|i| *i < stops)?;
            if open(i) {
                return Some(i);
            }
        }
    }

    pub fn arrange(&mut self, p: &Pose, sink: &mut dyn SceneSink) -> Result<(), String> {
        if p.lap.as_deref() == Some("after") {
            // Come from the end of the lap, as the train does.
            let (now, begin) = (self.now, self.sim.environment_start);
            let end = Pose { lap: Some("before".into()), ..p.clone() };
            place(&end, &self.station, &mut self.sim, &mut self.world, sink)?;
            self.refresh(sink);
            (self.now, self.sim.environment_start, self.sim.current) = (now, begin, 0);
        }
        place(p, &self.station, &mut self.sim, &mut self.world, sink)?;
        self.after = p.derail.as_ref().map_or(0., |d| d.after);
        self.refresh(sink);
        Ok(())
    }

    /// `Game::apply_settings` for the settings of `Pose::then`.
    pub fn change(&mut self, to: &Change, sink: &mut dyn SceneSink) -> Result<(), String> {
        let p = &mut self.prefs;
        for (on, to) in [(&mut p.terrain, to.terrain), (&mut p.roads, to.roads), (&mut p.cars, to.cars), (&mut p.passengers, to.passengers)] {
            *on = to.unwrap_or(*on);
        }
        if let Some(to) = &to.quality {
            p.quality = quality(to)?;
            p.ballast_3d = p.quality.near_detail();
            p.detailed_trains = p.quality.near_detail();
        }
        if let Some(to) = &to.weather {
            p.weather = weather(to)?;
        }
        p.fall = to.fall.unwrap_or(p.fall);
        if let Some(to) = &to.time {
            p.time.clone_from(to);
            let booked = self.sim.plan.service.as_ref().map(|s| s.start);
            self.sim.environment_start = environmental_start(p, self.sim.elapsed, self.wall, booked);
        }
        self.world.update_settings();
        self.refresh(sink);
        Ok(())
    }

    /// Run for `dt` seconds and build everything that then comes into view.
    pub fn advance(&mut self, dt: f64, sink: &mut dyn SceneSink) {
        self.sim.step(dt);
        self.now += dt * 1000.;
        self.world.render(&self.sim, &self.prefs, self.now, 0., true, sink);
    }

    /// Let the clock of mirrors and monitors run on while the trip stands still.
    pub fn refresh(&mut self, sink: &mut dyn SceneSink) {
        self.now += 250.;
        self.world.render(&self.sim, &self.prefs, self.now, self.after, true, sink);
    }

    pub fn draw(&self, renderer: &mut Renderer, size: [u32; 2]) -> Stats {
        let (world, course) = (&self.world, &self.world.course);
        let hidden = world.hidden_from_probe();
        let (width, height) = buffer_size(size[0] as f64, size[1] as f64, 1., self.prefs.quality, 1.);
        let frame = Frame {
            eye: &world.view.eye,
            lighting: &world.lighting,
            weather: &world.weather,
            glass: world.drops(),
            seconds: self.sim.elapsed,
            mirror: world.reflection.mirror.as_ref(),
            feed: world.feed.as_ref(),
            probe: probe_position(course, course.nearest(world.view.eye_distance).index),
            settings: world.settings,
            hidden_from_probe: &hidden,
            size: [width, height],
            low: self.prefs.quality == Quality::Low,
            grade: Grade::default().only(self.prefs.effects()),
        };
        renderer.floor = self.prefs.floor_mirror.then(|| floor_in_view(course, &world.view)).flatten();
        renderer.cabin = world.view.cabin(&world.player.body);
        renderer.frame(&frame, size)
    }
}

/// Put a trip and the eye where the pose wants them, without a step of time.
/// `station` is the number and the name of the station of the pose.
pub fn place(p: &Pose, [code, name]: &[String; 2], sim: &mut Simulation, world: &mut RailWorld, sink: &mut dyn SceneSink) -> Result<(), String> {
    let mode = p.camera()?;
    let s = &mut *sim;
    let course = s.course.clone();
    let c = &*course;
    let start = c.stations[s.current].berth - 0.1;
    let start = if p.lap.as_deref() == Some("before") { c.length - 0.1 } else { start };
    let marker = c.stations.iter().find(|v| v.stop.code == *code && v.berth >= start);
    let marker = marker.or_else(|| c.stations.iter().find(|v| v.stop.name == *name)).ok_or("노선에 없는 역")?;
    s.position = (marker.berth + p.offset).max(0.).min(c.length);
    s.elapsed = p.elapsed;
    if p.train.is_some() && let Some(service) = s.plan.service.clone() {
        // A stop of the course has the number of the timetable.
        let i = &marker.i;
        let passed = || service.pass_times.as_ref()?.get(i).copied();
        let there = service.times.get(i).map(|t| if t.arr > 0. { t.arr } else { t.dep }).or_else(passed).ok_or("시간표에 없는 역")?;
        let way = if p.speed > 0. { p.offset / (p.speed / 3.6) } else { 0. };
        s.elapsed = (there + way + p.elapsed - service.start).max(0.);
    }
    s.environment_start -= s.elapsed * 1000.;
    (s.speed, s.accel, s.notch, s.buzzer, s.stage) = (p.speed / 3.6, 0., p.notch, 0., 1.);
    (s.headlight, s.foglight) = (p.headlight, p.foglight);
    // A picture between two stations is one of a trip under way.
    s.cab_switch = p.cab_lamp.or((p.speed > 0.).then_some(false));
    let here = s.calls.iter().rposition(|i| c.stations[*i].berth <= s.position + 1.25).unwrap_or(0);
    s.current = s.calls[here];
    s.target = s.calls.get(here + 1).copied().unwrap_or(s.last);
    let stopped = p.speed == 0. && (c.stations[s.current].berth - s.position).abs() <= 1.25;
    s.phase = match (stopped, p.doors) {
        (false, _) => Phase::Driving,
        (true, true) => Phase::Open,
        (true, false) => Phase::Closed,
    };
    s.doors = f64::from(stopped && p.doors);
    let position = s.position;
    if let Some(changeover) = &mut s.changeover {
        changeover.update(position, true);
    }
    s.settle();
    // Those of the way here belong to another place.
    s.signals = None;
    s.set_signals(p.trains);
    if let Some(ahead) = p.intercity {
        let rear = s.position + s.course.half_train + ahead;
        if !s.signals.as_mut().is_some_and(|signals| signals.park_guest(rear, 1e5)) {
            return Err(format!("간선열차를 세울 수 없는 자리 {ahead}"));
        }
    }
    let time = s.service_time();
    if let Some(signals) = &mut s.signals {
        signals.look(&s.course, time, s.position, s.speed);
    }
    world.switch_to(sim, mode, sink);
    if mode == Mode::Passenger && (p.car > 0 || p.seated) {
        world.passenger_choice(sim, p.car, p.seated, sink);
    }
    let stand = match (p.orbit, p.world, p.spot) {
        _ if mode == Mode::Drone => p.orbit.map(|o| Stand::Orbit { radius: o.radius, height: o.height }),
        (_, Some([x, y, z, a, b, c]), _) => Some(Stand::World { eye: v3(x, y, z), target: v3(a, b, c) }),
        (_, _, Some([along, right, up])) => Some(Stand::Track { along, right, up }),
        _ => None,
    };
    world.stand(sim, stand, p.yaw.to_radians(), p.pitch.to_radians(), p.fov);
    if let Some(d) = &p.derail {
        let cause = match d.cause.as_deref().unwrap_or("overspeed") {
            "overspeed" => Cause::Overspeed,
            "collision" => Cause::Collision,
            "buffer" => Cause::Buffer,
            other => return Err(format!("탈선 원인 {other}")),
        };
        (sim.phase, sim.doors, sim.ato) = (Phase::Driving, 0., false);
        sim.derail(cause, d.car, d.side.unwrap_or(1.));
        world.crash(sim, sink);
        while sim.phase != Phase::End
            && let Some(left) = sim.derailment.map(|now| d.t - now.elapsed).filter(|left| *left > 0.)
        {
            sim.step((1. / 60_f64).min(left + 1e-9));
        }
        // The game would answer these with another view.
        sim.events.clear();
        world.switch_to(sim, mode, sink);
        world.stand(sim, None, p.yaw.to_radians(), p.pitch.to_radians(), p.fov);
    }
    Ok(())
}

/// The command above, when `args` ask for it.
pub fn command(args: &[String], public: &Path) -> Option<Result<(), String>> {
    let native = args.iter().any(|a| a == "--native") && args.iter().any(|a| a == "--scene");
    native.then(|| capture(args, public))
}

fn capture(args: &[String], public: &Path) -> Result<(), String> {
    let value = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1));
    let file = value("--scene").ok_or("--scene 포즈.json")?;
    let pose = Pose::read(file)?;
    let frames: usize = value("--frames").map_or(Ok(1), |n| n.parse()).map_err(|_| "--frames 정수")?;
    let size = match value("--size") {
        None => [1440, 810],
        Some(s) => {
            let pair = s.split_once('x').and_then(|(w, h)| Some([w.parse().ok()?, h.parse().ok()?]));
            pair.filter(|s: &[u32; 2]| s.iter().all(|v| (1..=8192).contains(v))).ok_or("--size WxH")?
        }
    };
    let ms = |t: Instant| t.elapsed().as_secs_f64() * 1e3;
    set_source_dir(public.to_str().ok_or("public 경로")?);
    let start = Instant::now();
    let mut renderer = Renderer::headless(public.to_path_buf())?;
    println!("렌더러 {:.0} ms", ms(start));
    renderer.peak = pose.prefs.hdr.then_some(4.);
    renderer.skin = pose.prefs.skin;
    renderer.shafts = pose.prefs.shafts;
    renderer.blur = pose.prefs.blur;
    renderer.rays = pose.prefs.rays;
    (renderer.motion, renderer.motion_shown) = (pose.prefs.motion, pose.prefs.motion);
    let start = Instant::now();
    let mut posed = Posed::open(&pose, size[0] as f64 / size[1] as f64, &mut renderer)?;
    renderer.settle();
    posed.draw(&mut renderer, size);
    posed.arrange(&pose, &mut renderer)?;
    println!("장면 만들기 {:.0} ms", ms(start));
    let start = Instant::now();
    renderer.settle();
    // The monitors in the cab take turns, one picture a frame.
    let turns = |posed: &mut Posed, renderer: &mut Renderer| {
        for _ in 0..4 {
            posed.draw(renderer, size);
            posed.refresh(renderer);
        }
    };
    turns(&mut posed, &mut renderer);
    if let Some(then) = &pose.then {
        posed.change(then, &mut renderer)?;
        renderer.settle();
        turns(&mut posed, &mut renderer);
    }
    let mut stats = posed.draw(&mut renderer, size);
    renderer.wait();
    println!("첫 화면 {:.0} ms  그리기 {}  삼각형 {}", ms(start), stats.draws, stats.triangles);
    let (mut built, mut recorded, mut total) = (vec![], vec![], vec![]);
    for _ in 1..frames {
        let start = Instant::now();
        posed.advance(1. / 60., &mut renderer);
        built.push(ms(start));
        renderer.settle();
        let start = Instant::now();
        stats = posed.draw(&mut renderer, size);
        recorded.push(ms(start));
        renderer.wait();
        total.push(ms(start));
    }
    for (name, list) in [("장면 갱신", &mut built), ("CPU 기록", &mut recorded), ("GPU 완료까지", &mut total)] {
        if !list.is_empty() {
            list.sort_by(f64::total_cmp);
            println!("{name} 중앙값 {:.2} ms  95% {:.2} ms", list[list.len() / 2], list[list.len() * 95 / 100]);
        }
    }
    for (reason, count) in &stats.skipped {
        println!("빠진 그리기 {count}: {reason}");
    }
    if let Some(path) = value("--capture") {
        save(Path::new(path), size, &if pose.prefs.hdr { renderer.beyond_white() } else { renderer.pixels() })?;
        println!("Saved {path}");
        if let Some(act) = value("--act") {
            let number = |name: &str, usual: usize| value(name).map_or(Ok(usual), |n| n.parse().map_err(|_| format!("{name} 정수")));
            let (seconds, marks, fps) = (number("--seconds", 6)?, number("--marks", 4)?, number("--fps", 15)?);
            let run = Act { door: act == "door", every: seconds * fps / marks.max(1), marks, fps: fps as f64 };
            run.play(&mut posed, &mut renderer, size, path)?;
        }
    }
    Ok(())
}

/// The drive of `--act`.
struct Act {
    door: bool,
    /// Steps between two pictures.
    every: usize,
    marks: usize,
    fps: f64,
}
impl Act {
    fn play(&self, posed: &mut Posed, renderer: &mut Renderer, size: [u32; 2], path: &str) -> Result<(), String> {
        if self.door {
            posed.sim.use_door();
        } else {
            (posed.sim.reverser, posed.sim.notch) = (Reverser::Forward, 5);
        }
        // The game counts the seconds after the last stop and hands them on.
        let mut unloading = 0.;
        for i in 1..=self.every * self.marks {
            posed.sim.step(1. / self.fps);
            if posed.sim.phase == Phase::End {
                unloading += 1. / self.fps;
            }
            posed.now = 1e7 + i as f64 * 1000. / self.fps;
            posed.world.render(&posed.sim, &posed.prefs, posed.now, unloading, true, renderer);
            renderer.settle();
            posed.draw(renderer, size);
            renderer.wait();
            if i % self.every == 0 {
                let (file, s) = (format!("{path}.{}.png", i / self.every), &posed.sim);
                save(Path::new(&file), size, &renderer.pixels())?;
                println!("mark {:?} {} {} {}", s.phase, s.doors, s.speed, s.position);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn poses_start_where_the_web_starts_them() {
        assert_eq!(noon("2026-03-20"), Some(1_773_975_600_000.));
        assert_eq!(noon("2026-03"), None);
        let pose = |route: &str, dir: f64, offset: f64| Pose { route: route.into(), dir, offset, ..Pose::default() };
        let from = |p: &Pose, at| Posed::origin(p, 10, at, |i| i != 4);
        assert_eq!(from(&pose("K3", 1., 0.), 5), Some(5));
        // Before the platform, and past one where nobody boards.
        assert_eq!(from(&pose("K3", 1., -20.), 5), Some(3));
        assert_eq!(from(&pose("K3", 1., 0.), 9), Some(8));
        assert_eq!(from(&pose("K3", 1., -20.), 0), None);
        // The last stop of the ring is the first one again.
        assert_eq!(from(&pose("K2", 1., 0.), 0), Some(8));
        assert_eq!(from(&pose("K2", -1., 0.), 8), Some(0));
        let lap = Pose { lap: Some("before".into()), ..pose("K2", 1., 0.) };
        assert_eq!(from(&lap, 5), Some(5));
    }
}
