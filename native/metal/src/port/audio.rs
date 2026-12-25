//! What the mixer and the station PA hear of a ride (src/audio.ts).
pub use crate::scene::derailment::Cause;
use crate::js;
use crate::scene::world::view::Mode as Camera;
use crate::seoul::brake_blend::compressor_car;
use crate::seoul::turnouts::{Turnout, turnouts_between};
use crate::seoul::announcement::{Order, Progress, StationPa, Voice, spoken_seconds};
use crate::seoul::transfer_music::Tune;
use crate::seoul::announcement_scripts::{Occasion, bulletin};
use crate::simulation::{Derailment, EventName, Mode, Phase, Simulation};

/// Where the listener is. Aerial views hear the train from outside.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Listener {
    #[default]
    Cab,
    Passenger,
    Window,
    Exterior,
    Front,
}
impl Listener {
    pub fn at(view: Camera) -> Self {
        match view {
            Camera::Cab => Self::Cab,
            Camera::Passenger => Self::Passenger,
            Camera::Window => Self::Window,
            Camera::Front => Self::Front,
            _ => Self::Exterior,
        }
    }
}
/// How much of the radio in the cab the player hears, from 0 to 1. A driver
/// goes on hearing it while looking at the train from elsewhere, as the orders
/// are for them. For a passenger little goes through the wall of the cab.
/// The subtitles are shown where this is not 0 (`desk::orders`).
pub fn radio_reach(mode: Mode, listener: Listener) -> f64 {
    match (mode, listener) {
        (_, Listener::Cab) => 1.,
        (Mode::Ride, _) => 0.,
        _ => 0.75,
    }
}

/// What the simulation does not know.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hearing {
    pub listener: Listener,
    pub paused: bool,
    /// 0 to 1.
    pub volume: f64,
    /// Speed of the game.
    pub rate: f64,
    /// The selected coach.
    pub car: usize,
    /// Distance to the middle of an opposing train, or infinity.
    pub passing: f64,
    /// Seconds since a derailed train came to rest, and whether the sounds of
    /// a derailment are to be softened.
    pub after: f64,
    pub quiet: bool,
}

/// The train as heard at the listener's car.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub at: f64,
    pub speed: f64,
    /// Middle of the listener's car along the route.
    pub position: f64,
    pub camera: Listener,
    /// Half the formation length.
    pub half: f64,
    /// Listener ahead of the middle of the formation.
    pub ear_offset: f64,
    /// Distance to the middle of an opposing train, or infinity.
    pub passing: f64,
    pub rate: f64,
    pub paused: bool,
    pub volume: f64,
    pub station: f64,
    pub tunnel: bool,
    pub curve: f64,
    pub power: f64,
    pub regen: f64,
    pub air: f64,
    pub cut_out: bool,
    /// The air compressors run.
    pub pump: bool,
    /// The nearest of them ahead of the listener, in metres.
    pub pump_at: f64,
    /// As far as the axles heard at this car can get before the next frame.
    pub turnouts: [Option<Turnout>; 6],
    pub car: usize,
    pub motor: bool,
    pub cylinder: f64,
    pub side: f64,
    pub doors: f64,
    pub drive: bool,
    pub notch: i32,
    pub derailment: Option<Derailment>,
    /// Seconds since the derailed train came to rest, and whether its sounds
    /// are to be softened.
    pub after: f64,
    pub quiet: bool,
}
impl Default for Frame {
    fn default() -> Self {
        Self {
            at: 0.,
            speed: 0.,
            position: 0.,
            camera: Listener::Cab,
            half: 100.,
            ear_offset: 0.,
            passing: f64::INFINITY,
            rate: 1.,
            paused: false,
            volume: 0.,
            station: 0.,
            tunnel: false,
            curve: 0.,
            power: 0.,
            regen: 0.,
            air: 0.,
            cut_out: false,
            pump: false,
            pump_at: f64::INFINITY,
            turnouts: [None; 6],
            car: 0,
            motor: true,
            cylinder: 0.,
            side: 1.,
            doors: 0.,
            drive: true,
            notch: 0,
            derailment: None,
            after: 0.,
            quiet: false,
        }
    }
}

/// The simulation tracks the centre of the whole formation. Position
/// acoustic changes at the selected car, particularly when passing a tunnel
/// portal.
pub fn acoustic_frame(sim: &Simulation, hearing: &Hearing) -> Frame {
    let course = &*sim.course;
    let Hearing { listener, paused, volume, rate, car, passing, after, quiet } = *hearing;
    let train = &course.line.train;
    let car = car.min((train.count as usize).max(1) - 1);
    let centre = course.car(sim.position, car as f64);
    let ear = centre
        + match listener {
            Listener::Cab | Listener::Front => course.length_of_car * 0.4,
            Listener::Window => -train.doors.last().copied().unwrap_or(0.),
            _ => 0.,
        };
    let nearest = course.nearest(ear);
    let clearance = (ear - nearest.d).abs() - nearest.half;
    let curve = (course.curvature(centre - 5.) + 2. * course.curvature(centre) + course.curvature(centre + 5.)) * 0.25;
    // Gravity can accelerate a coasting train. Use the actual power command
    // and brake blend, including ATO and neutral sections.
    let powered = sim.phase == Phase::Driving
        && !sim.auto_braking
        && !sim.changeover.as_ref().is_some_and(|c| c.traction_blocked);
    let blend = sim.brakes.as_ref();
    // The nearest car with an air compressor, seen from the listener.
    let mut pump_at = f64::INFINITY;
    let count = train.count as usize;
    for i in (0..count).filter(|i| blend.is_some() && compressor_car(count, *i)) {
        let at = sim.position + course.half_train - course.length_of_car * (i as f64 + 0.5) - ear;
        if at.abs() < pump_at.abs() {
            pump_at = at;
        }
    }
    let mut near = turnouts_between(course, centre - 40., centre + 50.).into_iter();
    let coach = blend.and_then(|b| b.cars.get(car));
    Frame {
        at: sim.elapsed,
        speed: sim.speed,
        position: centre,
        camera: listener,
        half: course.half_train,
        ear_offset: ear - sim.position,
        passing,
        rate,
        paused,
        volume,
        station: js::max(0., js::min(1., (25. - clearance) / 36.)),
        tunnel: course.tunnel(ear),
        curve,
        power: if powered { js::max(0., sim.notch as f64 / 5.) } else { 0. },
        regen: blend.map_or(0., |b| b.regen),
        air: blend.map_or(0., |b| b.air),
        cut_out: blend.is_some_and(|b| b.cut_out),
        pump: blend.is_some_and(|b| b.compressor),
        pump_at,
        turnouts: std::array::from_fn(|_| near.next()),
        car,
        motor: coach.is_some_and(|c| c.motor),
        cylinder: coach.map_or(0., |c| c.bc),
        side: course.door_side(nearest),
        doors: sim.doors,
        drive: sim.phase == Phase::Driving && sim.mode == Mode::Drive,
        notch: sim.notch,
        derailment: sim.derailment,
        after,
        quiet,
    }
}

/// For the mixer, in order.
#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    Frame(Frame),
    /// At this time of the simulation, with the platform on this side.
    Event { name: EventName, at: f64, side: f64 },
    /// The chime before the voice that announces the doors.
    Chime(f64),
    /// The train is back on the rails, at this earlier time.
    Rewind(f64),
    Announce(Order),
}

/// The sound of one ride. `now` is a clock in seconds which runs with the
/// display, not with the simulation.
#[derive(Default)]
pub struct RailAudio {
    pa: StationPa,
    latest: Option<Frame>,
    commands: Vec<Command>,
    /// The doors are announced before they close and not while they do.
    early: bool,
    /// When that has been done at this stop, in the time of the simulation.
    announced: Option<f64>,
}

/// The leaves start to move so long after the doors are told to close.
const LEAVES: f64 = 1.48;
/// Length of the chime until the voice, on trains which have one.
const CHIME: f64 = 2.5;
/// Trains which play a chime before that voice. Recorded on Line 9 only.
pub fn has_door_chime(code: &str) -> bool {
    !matches!(code.as_bytes().get(1), Some(b'1'..=b'8' | b'c' | b'd' | b'f' | b'h' | b'i'))
}

impl RailAudio {
    /// Whether doors which close by themselves are announced ahead, as real
    /// crews do and the web game does not.
    pub fn set_early(&mut self, on: bool) {
        self.early = on;
        self.pa.natural = on;
    }
    /// The voice should end just before the leaves move. Faster than 1x there
    /// is no time for it.
    fn announce_doors(&mut self, sim: &Simulation, hearing: &Hearing, now: f64) {
        let Some(left) = sim.closes_in().filter(|left| *left < 14. && self.early && self.announced.is_none()) else {
            return;
        };
        if hearing.paused || hearing.rate > 1. || self.latest.is_none() {
            return;
        }
        let state = sim.state();
        let text = bulletin(Occasion::Close, &state, hearing.rate);
        let voice = spoken_seconds(&text) + 0.35 - LEAVES;
        // A short stop has no time for the chime.
        let chime = has_door_chime(&sim.plan.line.code) && left > voice + 0.6 * CHIME;
        if left <= voice + if chime { CHIME } else { 0. } {
            let lead = if chime { js::max(0., left - voice) } else { 0. };
            self.announced = Some(sim.elapsed);
            self.pa.say_after(lead, Occasion::Close, &state, hearing.volume, hearing.rate, now);
            self.announce();
            if chime {
                self.commands.push(Command::Chime(sim.elapsed));
            }
        }
    }
    /// Earlier classical transfer cues, from the next announcement.
    pub fn set_old_chime(&mut self, on: bool) {
        self.pa.tune = if on { Tune::Classic } else { Tune::Original };
    }
    /// Whether announcements are also written, see `StationPa`.
    pub fn set_captions(&mut self, on: Option<bool>, now: f64) {
        self.pa.set_captions(on, now);
        self.announce();
    }
    pub fn set_voices(&mut self, voices: Vec<Voice>, now: f64) {
        self.pa.set_voices(voices, now);
        self.announce();
    }
    /// How a line of `Order::Speak` goes.
    pub fn spoken(&mut self, id: u64, progress: Progress, now: f64) {
        self.pa.progress(id, progress, now);
        self.pa.advance(now);
        self.announce();
    }
    /// See `StationPa::upcoming`. Nothing while announcements are silent.
    pub fn upcoming(&self, sim: &Simulation) -> Vec<(String, String, f64)> {
        match self.latest {
            Some(f) if f.volume > 0. && f.derailment.is_none() => self.pa.upcoming(&sim.state(), f.rate),
            _ => Vec::new(),
        }
    }
    /// Once for every display frame: what the PA waits for.
    pub fn wait(&mut self, now: f64) {
        self.pa.advance(now);
        self.announce();
    }
    /// What the listener hears now, after the events. The game calls for it
    /// twenty times a second and when something changes.
    pub fn update(&mut self, sim: &Simulation, hearing: &Hearing, now: f64) {
        let silent = hearing.paused || sim.derailment.is_some();
        self.pa.set_volume(if silent { 0. } else { hearing.volume });
        self.pa.advance(now);
        self.announce();
        self.send(acoustic_frame(sim, hearing));
        self.announce_doors(sim, hearing, now);
    }
    /// Forget the derailment. The clock goes back with the train.
    pub fn rewind(&mut self, at: f64) {
        self.latest = None;
        self.announced = None;
        self.commands.push(Command::Rewind(at));
    }
    /// An entry of `Simulation::events`. Pass them on after every call that
    /// can derail the train, not only after a step.
    pub fn event(&mut self, (name, at): (EventName, f64), sim: &Simulation, now: f64) {
        if name == EventName::Derail {
            self.pa.stop();
            self.announce();
            // Deliver the first impact immediately, before rendering the next
            // scene. The simulation returns to 1x at the start of this
            // sequence.
            if let Some(Frame { camera: listener, paused, volume, car, quiet, .. }) = self.latest {
                let hearing = Hearing { listener, paused, volume, rate: 1., car, passing: f64::INFINITY, after: 0., quiet };
                self.update(sim, &hearing, now);
            }
            return;
        }
        if sim.derailment.is_some() {
            return;
        }
        // Someone may have kept the doors open after all.
        let told = self.announced.is_some_and(|then| at - then < 14.);
        if matches!(name, EventName::Close | EventName::Unlock | EventName::Depart) {
            self.announced = None;
        }
        let occasion = match name {
            EventName::Close if told => None,
            EventName::Close => Some(Occasion::Close),
            EventName::Depart => Some(Occasion::Depart),
            EventName::Approach => Some(Occasion::Approach),
            _ => None,
        };
        if let (Some(occasion), Some(heard)) = (occasion, self.latest.filter(|f| !f.paused)) {
            self.pa.say(occasion, &sim.state(), heard.volume, heard.rate, now);
            self.announce();
        }
        let side = sim.course.door_side(sim.current_platform());
        self.commands.push(Command::Event { name, at, side });
    }
    /// Silence the PA, at the end of the ride or before the app stops.
    pub fn stop(&mut self) {
        self.pa.stop();
        self.announce();
    }
    /// What to send to the mixer since the last call.
    pub fn commands(&mut self) -> Vec<Command> {
        std::mem::take(&mut self.commands)
    }
    fn send(&mut self, frame: Frame) {
        self.latest = Some(frame);
        self.commands.push(Command::Frame(frame));
    }
    fn announce(&mut self) {
        self.commands.extend(self.pa.orders().into_iter().map(Command::Announce));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lines::Journey;
    use crate::oracle::{Value, check, course};
    use crate::seoul::announcement::Language;
    use crate::seoul::turnouts::rows;
    use std::sync::Arc;

    fn row(f: &Frame) -> Value {
        let on = |v: bool| v as u8 as f64;
        let d = f.derailment;
        let near: Vec<Turnout> = f.turnouts.iter().flatten().copied().collect();
        Value::F64([vec![
            f.at, f.speed, f.position, f.camera as u8 as f64, f.half, f.ear_offset, f.passing, f.rate, on(f.paused),
            f.volume, f.station, on(f.tunnel), f.curve, f.power, f.regen, f.air, on(f.cut_out), on(f.pump), f.pump_at,
            f.car as f64, on(f.motor), f.cylinder, f.side, f.doors, on(f.drive), f.notch as f64,
            d.map_or(-1., |d| d.cause as u8 as f64), d.map_or(0., |d| d.speed), d.map_or(0., |d| d.side),
            d.map_or(0., |d| d.elapsed), d.map_or(0., |d| d.duration), d.map_or(0., |d| d.car as f64),
        ], rows(&near)].concat())
    }
    fn order(o: &Order) -> Vec<Value> {
        match o {
            Order::Music { cue, volume } => vec!["music".into(), (*volume).into(), cue[0].len().into()],
            Order::MusicVolume { volume, seconds } => vec!["music-volume".into(), (*volume).into(), (*seconds).into()],
            Order::MusicStop { seconds } => vec!["music-stop".into(), (*seconds).into()],
            Order::Speak(l) => vec!["speak".into(), (&l.text).into(), (&l.voice).into(), l.rate.into(), l.volume.into()],
            Order::Silence(_) => vec!["silence".into()],
            Order::Caption(parts) => {
                let part = |(lang, text): &(Language, String)| -> Value {
                    Value::List(vec![lang.tag()[..2].into(), text.into()])
                };
                vec!["caption".into(), Value::List(parts.iter().map(part).collect())]
            }
        }
    }
    fn voices(v: &Value) -> Vec<Voice> {
        let text = |v: &Value| v.text().to_owned();
        let voice = |v: &Value| Voice {
            id: text(&v["voiceURI"]),
            name: text(&v["name"]),
            lang: text(&v["lang"]),
            local: true,
            default: v["default"].some().is_some(),
        };
        v.list().iter().map(voice).collect()
    }
    /// The same ride as scripts/port/cases/audio.mjs.
    fn ride(input: &Value) -> Value {
        let course = course(input);
        let setup = &input["setup"];
        let plan = Journey {
            service: None,
            line: course.line.clone(),
            start: input["start"].num() as usize,
            dir: course.dir,
            stop_indices: input["stops"].some().map(|s| s.nums().iter().map(|i| *i as usize).collect()),
            train: None,
        };
        let derail = setup["derail"].some();
        let mode = if derail.is_some() { Mode::Drive } else { Mode::Ride };
        let mut sim = Simulation::new(course, Arc::new(plan), mode).unwrap();
        let mut audio = RailAudio::default();
        let tick = input["tick"].num();
        let camera = match setup["camera"].text() {
            "passenger" => Listener::Passenger,
            "window" => Listener::Window,
            "exterior" => Listener::Exterior,
            "front" => Listener::Front,
            _ => Listener::Cab,
        };
        let (mut log, mut frames) = (vec![], vec![]);
        let mut spoken = 0;
        // The line in progress, when it comes to its next stage and what then.
        let mut line: Option<(u64, f64, Progress, Option<(f64, Progress)>)> = None;
        for k in 0..input["ended"].num() as usize {
            let now = k as f64 * tick;
            let at = |v: &Value| v.num() as usize;
            if let Some(v) = setup["voices"].list().iter().find(|v| at(&v[0]) == k) {
                audio.set_voices(voices(&v[1]), now);
            }
            let paused = setup["paused"].some().is_some_and(|p| p.list().iter().any(|p| at(&p[0]) <= k && k < at(&p[1])));
            let rate = if sim.derailment.is_some() { 1. } else { setup["rate"].some().map_or(1., Value::num) };
            if let Some(derail) = derail {
                match k {
                    60 => sim.use_door(),
                    400 => sim.set_notch(5),
                    _ if k == at(&derail[0]) => {
                        let cause = match derail[1].text() {
                            "overspeed" => Cause::Overspeed,
                            "collision" => Cause::Collision,
                            _ => Cause::Buffer,
                        };
                        sim.derail(cause, at(&derail[2]), derail[3].num());
                    }
                    _ => {}
                }
            }
            // An impact is heard before the step that follows it.
            for event in std::mem::take(&mut sim.events) {
                audio.event(event, &sim, now);
            }
            if !paused {
                sim.step(tick * rate);
            }
            for event in std::mem::take(&mut sim.events) {
                audio.event(event, &sim, now);
            }
            let volume = setup["volume"].some().and_then(|v| v.list().iter().rfind(|v| at(&v[0]) <= k));
            let hearing = Hearing {
                listener: camera,
                paused,
                volume: volume.map_or(0.74, |v| v[1].num()),
                rate: if sim.derailment.is_some() { 1. } else { rate },
                car: setup["car"].some().map_or(0, at),
                passing: if k % 3 > 0 { f64::INFINITY } else { 500. - k as f64 / 20. },
                after: 0.,
                quiet: false,
            };
            let captions = setup["captions"].some().and_then(|v| v.list().iter().rfind(|v| at(&v[0]) <= k));
            audio.set_captions(captions.and_then(|v| v[1].some()).map(Value::bool), now);
            audio.update(&sim, &hearing, now);
            loop {
                for command in audio.commands() {
                    match command {
                        Command::Rewind(_) => unreachable!("nothing goes back here"),
                        Command::Chime(_) => unreachable!("the web game has none"),
                        Command::Frame(f) => {
                            if k % 25 == 0 || f.derailment.is_some() && k < at(&derail.unwrap()[0]) + 4 {
                                frames.push(Value::List(vec![k.into(), row(&f)]));
                            }
                        }
                        Command::Event { name, at, side } => {
                            let name = format!("{name:?}").to_lowercase();
                            log.push(Value::List(vec![k.into(), "event".into(), name.into(), at.into(), side.into()]));
                        }
                        Command::Announce(o) => {
                            let mut entry = vec![k.into()];
                            entry.extend(order(&o));
                            // Only what remains of the captions of a moment.
                            let caption = |e: &Value| e[0] == entry[0] && e[1].text() == "caption";
                            if entry[1].text() == "caption" && log.last().is_some_and(caption) {
                                log.pop();
                            }
                            log.push(Value::List(entry));
                            match o {
                                Order::Silence(_) => line = None,
                                Order::Speak(l) => {
                                    let plans = setup["speech"].list();
                                    let plan = &plans[spoken % plans.len()];
                                    spoken += 1;
                                    let (start, end) = (plan[0].num(), plan[1].num());
                                    let last = if plan[2].text() == "end" { Progress::End } else { Progress::Error };
                                    let rest = (end - start + 0.5) * tick;
                                    line = match plan[2].text() {
                                        "never" => None,
                                        _ if start > 0. => {
                                            Some((l.id, now + (start + 0.5) * tick, Progress::Start, Some((rest, last))))
                                        }
                                        _ => Some((l.id, now + rest, last, None)),
                                    };
                                }
                                _ => {}
                            }
                        }
                    }
                }
                let Some((id, _, progress, then)) = line.take_if(|l| l.1 <= now) else { break };
                line = then.map(|(rest, last)| (id, now + rest, last, None));
                audio.spoken(id, progress, now);
            }
        }
        Value::object([("log", Value::List(log)), ("frames", Value::List(frames))])
    }

    #[test]
    fn the_driver_hears_the_radio_from_everywhere() {
        use Listener::*;
        for place in [Passenger, Window, Exterior, Front] {
            assert!(radio_reach(Mode::Drive, place) > 0.5 && radio_reach(Mode::Ride, place) == 0.);
        }
        assert_eq!([Mode::Drive, Mode::Ride].map(|mode| radio_reach(mode, Cab)), [1.; 2]);
    }

    #[test]
    fn same_as_web() {
        check("audio", |_, input| ride(input));
    }

    /// The crew speaks before the doors move, and once.
    #[test]
    fn doors_are_announced_before_they_close() {
        use crate::course::Course;
        use crate::seoul::network::{Database, departure};
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let hearing = Hearing {
            listener: Listener::Passenger, paused: false, volume: 0.7, rate: 1., car: 0, passing: f64::INFINITY, after: 0., quiet: false,
        };
        let voice = |lang: &str| Voice { id: lang.into(), name: lang.into(), lang: lang.into(), local: true, default: true };
        // The first stop lasts five seconds, which is too short for a chime.
        for (key, early, stop) in [("K2", true, 5.), ("K5", true, 5.), ("K9", true, 5.), ("K9", true, 9.), ("K2", false, 5.)] {
            let (plan, tracks): (Journey, _) = departure(&db, key, 6, 1., None, None);
            let course = Arc::new(Course::new(&plan.line, 1., &tracks));
            let mut sim = Simulation::new(course, Arc::new(plan), Mode::Ride).unwrap();
            sim.dwell = stop;
            let mut ride = RailAudio::default();
            ride.set_early(early);
            ride.set_voices(vec![voice("ko-KR"), voice("en-US")], 0.);
            let (mut said, mut chimes, mut close) = (Vec::new(), Vec::new(), 0.);
            for tick in 0..60 * 20 {
                let now = f64::from(tick) / 60.;
                sim.step(1. / 60.);
                for event in std::mem::take(&mut sim.events) {
                    if event.0 == EventName::Close {
                        close = now;
                    }
                    if event.0 != EventName::Depart {
                        ride.event(event, &sim, now);
                    }
                }
                ride.update(&sim, &hearing, now);
                for command in ride.commands() {
                    match command {
                        Command::Announce(Order::Speak(line)) if line.language == Language::Korean => {
                            said.push(now);
                            ride.spoken(line.id, Progress::Start, now);
                            ride.spoken(line.id, Progress::End, now);
                        }
                        Command::Chime(_) => chimes.push(now),
                        _ => (),
                    }
                }
            }
            println!("{key} {early}: chime {chimes:.2?}, voice {said:.2?}, doors {close:.2}");
            assert_eq!(said.len(), 1, "{key}");
            let lead = close - said[0];
            assert!(if early { (0.8..4.).contains(&lead) } else { lead.abs() < 0.05 }, "{key} {lead}");
            assert_eq!(chimes.len(), (key == "K9" && stop > 5.) as usize, "{key} {stop}");
            assert!(chimes.iter().all(|at| (1.4..2.6).contains(&(said[0] - at))));
        }
    }
}
