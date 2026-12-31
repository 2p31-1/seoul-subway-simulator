//! src/simulation.ts
use crate::course::{Course, Platform};
use crate::drive::adhesion::Adhesion;
use crate::drive::effort::{Ahead, Effort, response};
use crate::drive::fall::Fall;
use crate::drive::radio::Radio;
use crate::drive::signals::{Hold, Signals};
use crate::drive::timing::CLOSING;
use crate::js;
use crate::lines::{Dir, Journey, Vehicle, clamp, dest_index, mix, progress_at};
use crate::scene::buffer_stop::buffer_stop;
pub use crate::scene::derailment::Cause;
use crate::scene::derailment::{Impact, Incident};
use crate::scene::turnout::{Road, crossing_turnouts, turnouts};
use crate::seoul::brake_blend::BrakeBlend;
use crate::seoul::changeover::{ChangeoverState, Notice, Signal, changeover_sections};
use crate::seoul::drive_state::{DriveState, TerminalSignal, derail_limit_at};
use crate::seoul::dynamics;
use crate::seoul::map::l1::{at_seoul_bay, bay_end};
use crate::seoul::service::book;
use crate::seoul::terminal::terminal_system;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

mod load;
pub mod saved;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    Open,
    Closing,
    Closed,
    Driving,
    Stopped,
    Opening,
    Missed,
    Derailed,
    End,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Ride,
    Drive,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventName {
    Close,
    Buzzer,
    Lock,
    Unlock,
    Opened,
    Depart,
    Arrival,
    Brake,
    Miss,
    Approach,
    Change,
    Derail,
}
/// One-shot text for the game. Not a departure, arrival or audio event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Overrun {
    Back,
    Next(usize),
    Hold,
}
/// km/h up to which the couplers take the blow of a train that is run into.
/// An estimate.
const COUPLING: f64 = 8.;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reverser {
    Reverse = -1,
    Neutral = 0,
    Forward = 1,
}
impl Reverser {
    /// One detent up or down, if there is one.
    fn next(self, up: bool) -> Option<Self> {
        match (self, up) {
            (Self::Reverse, true) | (Self::Forward, false) => Some(Self::Neutral),
            (Self::Neutral, true) => Some(Self::Forward),
            (Self::Neutral, false) => Some(Self::Reverse),
            _ => None,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Derailment {
    pub cause: Cause,
    /// km/h
    pub speed: f64,
    pub limit: f64,
    pub position: f64,
    pub side: Dir,
    pub elapsed: f64,
    pub duration: f64,
    pub car: usize,
    /// `Simulation::elapsed` when it began.
    pub began: f64,
    /// Blows to the train in the order they fall, from the scene.
    pub impacts: Blows,
}
/// As many as are heard.
pub type Blows = [Option<Impact>; crate::scene::world::disaster::HEARD];
impl Derailment {
    /// What moves the coaches off the rail.
    pub fn incident(&self) -> Incident {
        Incident {
            cause: self.cause,
            speed: self.speed,
            position: self.position,
            side: self.side,
            car: self.car,
        }
    }
}
/// How a stop went.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Arrival {
    pub name: String,
    /// Metres past the marker.
    pub error: f64,
    pub corrected: bool,
    pub time: f64,
    pub max_speed: f64,
    pub score: f64,
    pub automatic: bool,
}
pub fn notch_label(n: i32) -> String {
    match n {
        -9 => "非常".into(),
        ..0 => format!("B{}", -n),
        0 => "N".into(),
        _ => format!("P{n}"),
    }
}
pub fn smooth(t: f64) -> f64 {
    0.5 - 0.5 * js::cos(clamp(t, 0., 1.) * js::PI)
}
/// The doors of the platform shut after those of the train (0.7 to 2.5 s later
/// in recordings) and must be shut before it is locked: when they start, after
/// the order to close, and how long they take.
pub const SCREEN_DOORS: [f64; 2] = [2.18, 1.4];
pub const ARRIVAL_WINDOW: f64 = 1.25;
/// Urban rail rules require a reduced speed when backing up (도시철도운전규칙
/// 제49조) without a number. Operators' rules give 25 km/h on ATS lines.
pub const REVERSE_SPEED: f64 = 25. / 3.6;

/// Towards the other terminus from here there is no further station.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AtTerminal;
impl std::fmt::Display for AtTerminal {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("Choose the other direction at the terminal")
    }
}
impl std::error::Error for AtTerminal {}

/// All integration is in SI units. Longitudinal position is the middle of
/// the formation. Stations are positions in `course.stations`. A copy holds
/// the whole state, to come back to.
#[derive(Clone)]
pub struct Simulation {
    pub course: Arc<Course>,
    pub plan: Arc<Journey>,
    pub mode: Mode,
    pub phase: Phase,
    pub position: f64,
    pub speed: f64,
    pub accel: f64,
    pub notch: i32,
    pub reverser: Reverser,
    pub headlight: bool,
    pub foglight: bool,
    /// The lamp of the cab, once somebody has used its switch.
    pub cab_switch: Option<bool>,
    pub auto_doors: bool,
    pub buzzer: f64,
    pub doors: f64,
    pub dwell: f64,
    /// Wall clock at the start in ms. The owner sets it.
    pub environment_start: f64,
    pub elapsed: f64,
    /// `elapsed` when the trip came onto this line from another branch.
    pub begun: f64,
    /// Seconds in the current phase.
    pub stage: f64,
    pub current: usize,
    pub target: usize,
    pub calls: Vec<usize>,
    pub last: usize,
    pub results: Vec<Arrival>,
    /// What happened and `elapsed` at that moment, until the owner takes it.
    pub events: Vec<(EventName, f64)>,
    pub overrun: Option<Overrun>,
    /// A single-station command in the driving cab. Ride mode continues to
    /// handle the entire journey, including dispatch and dwell.
    pub ato: bool,
    pub changeover: Option<ChangeoverState>,
    pub brakes: Option<BrakeBlend>,
    pub derailment: Option<Derailment>,
    pub derail_risk: f64,
    pub driver_assist: bool,
    pub auto_braking: bool,
    pub over_limit: bool,
    pub distance_travelled: f64,
    pub last_error: f64,
    pub following: bool,
    pub follow_enabled: bool,
    pub reference_age: f64,
    buffer: Option<f64>,
    /// Signals of the terminus, when this trip ends there.
    terminal: Option<Signal>,
    schedule_loss: Option<Vec<f64>>,
    announcer: bool,
    leg_time: f64,
    maximum: f64,
    sped: f64,
    corrected: bool,
    manual: bool,
    follow_error: f64,
    reference_hold: bool,
    towing: bool,
    reverse_boundary: f64,
    terminal_brake: bool,
    /// Derived from the formation and last departure, including on resume.
    load: load::Load,
    /// Only while rain or snow falls.
    pub adhesion: Option<Adhesion>,
    /// What the motors and brakes give, some time after they are told to.
    pub effort: Effort,
    /// Detents the handle has passed by hand on this trip.
    pub detents: u32,
    /// Metres which locked wheels were dragged on this trip.
    pub flats: f64,
    /// The trains ahead and behind, in timetable operation.
    pub signals: Option<Signals>,
    /// Orders from the control room.
    pub radio: Option<Radio>,
    /// When the couplers last met those of the train ahead, and at how many
    /// km/h.
    pub bumped: Option<(f64, f64)>,
}

/// Seconds lost to curves and lower line speeds, plus re-acceleration, by
/// every 10 m. This keeps long non-stop runs from coasting early and
/// arriving late after a series of slow approaches.
fn schedule_loss(course: &Course) -> Vec<f64> {
    let mut times = vec![0.; (course.length / 10.).ceil() as usize + 1];
    let (train, cruise) = (&course.line.drive, course.line.max / 3.6);
    let mut speed = cruise;
    for i in 1..times.len() {
        let gain = if course.line.max > FAST { 14.4 * train.traction(speed) } else { 12. * js::min(1., 11. / speed) };
        speed = js::min(course.suggested((i * 10) as f64) / 3.6, (speed * speed + gain).sqrt());
        times[i] = times[i - 1] + 10. / speed - 10. / cruise;
    }
    times
}
/// Outside the route there is no figure, and the schedule does not apply.
fn loss_at(times: &[f64], d: f64) -> f64 {
    let i = (d / 10.).floor();
    if i >= 0. { times.get(i as usize).copied().unwrap_or(f64::NAN) } else { f64::NAN }
}

/// km/h. Lines faster than this need a minute or two to get up to speed.
pub(crate) const FAST: f64 = 130.;
/// Seconds by which automatic driving looks further ahead along the advisory
/// speeds, for it follows a falling speed with a delay.
const EARLY: f64 = 0.6;
/// Seconds before its time at which a coasting train means to stand.
const EARLY_IN: f64 = 5.;

/// The stops of a trip as positions in `Course::stations`, and the last one.
fn calls(course: &Course, plan: &Journey) -> Result<(Vec<usize>, usize), AtTerminal> {
    let stations = &course.stations;
    let start = course.travel_index(plan.start);
    let end = course.travel_index(dest_index(plan));
    let last = if end > start && end < stations.len() { end } else { stations.len() - 1 };
    if start >= last {
        return Err(AtTerminal);
    }
    let stops = match (&plan.train, &plan.stop_indices) {
        (Some(train), _) => &train.stop_indices[..],
        (None, Some(stops)) => stops,
        _ => &[],
    };
    let calls = (start..=last).filter(|&i| i == start || i == last || stops.is_empty() || stops.contains(&stations[i].i));
    Ok((calls.collect(), last))
}

impl Simulation {
    pub fn new(course: Arc<Course>, plan: Arc<Journey>, mode: Mode) -> Result<Self, AtTerminal> {
        let stations = &course.stations;
        let train = plan.train.as_ref();
        let (calls, last) = calls(&course, &plan)?;
        let start = calls[0];
        let position = stations[start].berth;
        let seoul = plan.line.code.starts_with('K');
        let ends_there = last == stations.len() - 1;
        let mut sim = Self {
            mode,
            phase: Phase::Open,
            position,
            speed: 0.,
            accel: 0.,
            notch: if mode == Mode::Ride { -4 } else { 0 },
            reverser: Reverser::Forward,
            headlight: true,
            foglight: false,
            cab_switch: None,
            auto_doors: false,
            buzzer: 0.,
            doors: 1.,
            dwell: 5.,
            environment_start: 0.,
            elapsed: 0.,
            begun: 0.,
            stage: 0.,
            current: start,
            target: calls[1],
            calls,
            last,
            results: vec![],
            events: vec![],
            overrun: None,
            ato: false,
            changeover: None,
            brakes: None,
            derailment: None,
            derail_risk: 0.,
            driver_assist: false,
            auto_braking: false,
            over_limit: false,
            distance_travelled: 0.,
            last_error: 0.,
            following: false,
            follow_enabled: true,
            reference_age: 0.,
            // 서울 급행이 끝나는 서울역은 노선의 마지막 역이 아니지만 선로는 거기서 끝난다.
            buffer: if seoul && ends_there {
                buffer_stop(&course)
            } else {
                bay_end(&course).filter(|[_, out]| *out > 0. && at_seoul_bay(&course, &stations[last])).map(|[face, _]| face - course.half_train)
            },
            terminal: if ends_there { terminal_system(&course) } else { None },
            schedule_loss: plan.service.is_some().then(|| schedule_loss(&course)),
            announcer: false,
            leg_time: 0.,
            maximum: 0.,
            sped: 0.,
            corrected: false,
            manual: mode == Mode::Drive,
            follow_error: 0.,
            reference_hold: false,
            towing: false,
            reverse_boundary: position,
            terminal_brake: false,
            load: load::Load::default(),
            adhesion: None,
            effort: Effort::new(response(&plan.line.code), 0.),
            detents: 0,
            flats: 0.,
            signals: None,
            radio: None,
            bumped: None,
            course: course.clone(),
            plan: plan.clone(),
        };
        if plan.service.is_some() {
            sim.dwell = js::max(5., sim.departure_time().unwrap_or(0.) - sim.service_time() - CLOSING);
        }
        if let Some((train, to)) = train.and_then(|t| Some((t, t.to?)))
            && let Some(next) = stations.get(course.travel_index(to))
            && next.berth > sim.position
        {
            sim.position = mix(sim.position, next.berth, clamp(train.progress, 0., 0.985));
            sim.speed = [
                sim.line_speed() / 3.6 * 0.85,
                (1.1 * sim.remaining()).sqrt(),
                (1.3 * (sim.position - position)).sqrt(),
            ]
            .into_iter()
            .fold(16., js::min);
            sim.doors = 0.;
            sim.phase = Phase::Driving;
            sim.notch = 0;
        }
        if matches!(plan.line.code.as_str(), "K1" | "K1S" | "K1D" | "K4") {
            let end = stations[last].berth;
            sim.changeover = Some(ChangeoverState::new(&course, sim.position, end, mode == Mode::Ride));
        }
        if seoul {
            sim.brakes = Some(BrakeBlend::new(&plan.line.train));
            sim.settle();
        }
        Ok(sim)
    }

    /// The owner tells of the weather, at the start and when it changes. In
    /// dry weather nothing here touches the movement of the train.
    pub fn set_fall(&mut self, fall: Fall) {
        if let Some(rails) = self.adhesion.as_mut().filter(|r| r.fall().weather == fall.weather && fall.rate() > 0.) {
            rails.set_amount(fall.amount);
            return;
        }
        // Leaves fall on the lines of Seoul from late October into December.
        let day = crate::seoul::environment::month_day(self.environment_start + self.elapsed * 1000.);
        let leaves = ((10, 25)..=(12, 5)).contains(&day);
        self.adhesion = Adhesion::new(&self.course, fall, self.position, self.elapsed > 0., leaves);
        self.weigh_wheels();
    }
    /// Trains ahead and behind with their signals. Only with a timetable.
    pub fn set_signals(&mut self, on: bool) {
        if !on {
            self.signals = None;
        } else if self.signals.is_none() {
            self.signals = Signals::new(&self.course, &self.plan, self.last, [self.position, self.speed], self.service_time(), self.environment_start / 1000. + 32400.);
        }
    }
    /// Braking to count on from here to a place ahead.
    fn grip_to(&self, ahead: f64) -> f64 {
        self.adhesion.as_ref().map_or(f64::INFINITY, |r| r.braking(&self.course, self.position, ahead, self.speed))
    }
    /// m/s. The speedometer counts the turns of the wheels.
    pub fn rim_speed(&self) -> f64 {
        self.adhesion.as_ref().map_or(self.speed, |r| r.rim_speed(self.speed))
    }
    /// What the rail gives of the acceleration that was asked for.
    fn on_rail(&mut self, rolling: f64, dt: f64) {
        let Some(rails) = &mut self.adhesion else { return };
        let effort = self.accel - rolling;
        let service = self.course.line.drive.service();
        let [held, dragged] = rails.hold(&self.course, self.position, self.speed, effort, service, self.effort.rapid(), dt);
        self.accel = held + rolling;
        self.flats += dragged;
    }

    pub fn state(&self) -> DriveState<'_> {
        DriveState {
            course: &self.course,
            plan: &self.plan,
            calls: &self.calls,
            current: self.current,
            target: self.target,
            last: self.last,
            position: self.position,
            speed: self.speed,
            elapsed: self.elapsed,
            environment_start: self.environment_start,
            stopped: self.stopped(),
            driving: self.phase == Phase::Driving,
            ato: self.ato,
            derail_risk: self.derail_risk,
            terminal_signal: self.terminal_signal(),
        }
    }
    pub fn current_platform(&self) -> &Platform {
        &self.course.stations[self.current]
    }
    pub fn target_platform(&self) -> &Platform {
        &self.course.stations[self.target]
    }

    /// Seconds until the doors close by themselves, while they are open.
    pub fn closes_in(&self) -> Option<f64> {
        let auto = self.mode == Mode::Ride || self.ato || self.auto_doors;
        let held = if self.reference_hold { 41. - self.stage } else { 0. };
        (auto && self.phase == Phase::Open).then(|| js::max(self.dwell, held))
    }
    pub fn service_time(&self) -> f64 {
        self.plan.service.as_ref().map_or(0., |s| s.start) + self.elapsed
    }
    /// A train of the timetable that is here later than it should be.
    pub fn start_at(&mut self, time: f64) {
        let mut plan = (*self.plan).clone();
        plan.set_start(time);
        self.plan = plan.into();
        self.dwell = js::max(5., self.departure_time().unwrap_or(0.) - self.service_time() - CLOSING);
    }
    pub fn departure_time(&self) -> Option<f64> {
        Some(self.plan.service.as_ref()?.times.get(&self.current_platform().i)?.dep)
    }
    pub fn arrival_time(&self) -> Option<f64> {
        Some(self.plan.service.as_ref()?.times.get(&self.target_platform().i)?.arr)
    }
    /// km/h
    pub fn velocity(&self) -> f64 {
        self.speed * 3.6
    }
    pub fn line_speed(&self) -> f64 {
        let limit = self.course.limit(self.position);
        self.radio.as_ref().map_or(limit, |r| js::min(limit, r.limit(self.position)))
    }
    pub fn terminal_signal(&self) -> Option<TerminalSignal> {
        let system = self.terminal.filter(|_| self.target == self.last)?;
        let remaining = self.remaining();
        if remaining > 1100. {
            return None;
        }
        let limit = if remaining <= ARRIVAL_WINDOW {
            0.
        } else {
            let grip = js::min(1.6, 2. * self.grip_to(self.target_platform().berth));
            js::min(self.derail_limit(), ((grip * remaining).sqrt() * 3.6).ceil())
        };
        Some(TerminalSignal { system, limit, braking: self.terminal_brake })
    }
    pub fn derail_limit(&self) -> f64 {
        derail_limit_at(&self.course, self.position)
    }
    pub fn remaining(&self) -> f64 {
        self.target_platform().berth - self.position
    }
    /// Whether the lamp of the cab is on. Left alone it burns before the first
    /// departure and after the last arrival.
    pub fn cab_lamp(&self) -> bool {
        self.cab_switch.unwrap_or_else(|| self.phase == Phase::End || self.stopped() && self.distance_travelled < 1.)
    }
    pub fn stopped(&self) -> bool {
        !matches!(self.phase, Phase::Driving | Phase::Missed | Phase::Derailed)
    }
    pub fn score(&self) -> f64 {
        let sum = self.results.iter().fold(0., |sum, r| sum + r.score);
        js::round(sum / self.results.len().max(1) as f64)
    }
    pub fn destination(&self) -> &str {
        &self.course.stations[self.last].stop.name
    }
    /// On Line 2 the end of a lap is a stop like the others.
    pub fn goes_round(&self) -> bool {
        self.last == self.course.stations.len() - 1 && self.plan.goes_round()
    }
    /// What a train is called that has no end where its course ends: one on
    /// Line 2, and one from Sinnae, which goes back after the loop at Eungam.
    pub fn circuit(&self) -> Option<&'static str> {
        let (c, around) = (&self.course, self.last == self.course.stations.len() - 1);
        match (&*c.line.code, c.dir > 0.) {
            ("K6", false) if around => Some("응암순환"),
            (_, true) if self.goes_round() => Some("내선순환"),
            (_, false) if self.goes_round() => Some("외선순환"),
            _ => None,
        }
    }
    /// At the end of a lap of Line 2 begin the next one. The course starts and
    /// ends on the same ground, so the train only counts its metres and stations
    /// anew. The clock runs on. docs/line-2-circle.md
    fn go_round(&mut self) {
        let course = self.course.clone();
        let mut plan = (*self.plan).clone();
        if let Some((next, start)) = self.plan.service.as_ref().and_then(|s| Some((s.next.clone()?, s.start))) {
            let station = next.run.calls[next.at].station as usize;
            book(&mut plan, &course.track, &next, station);
            plan.set_start(start);
        } else {
            // Without a timetable the usual times count from here.
            self.begun = self.elapsed;
        }
        self.plan = plan.into();
        self.position -= course.length;
        self.reverse_boundary -= course.length;
        (self.calls, self.last) = calls(&course, &self.plan).expect("a lap has stations");
        self.current = self.calls[0];
        self.target = self.next_stop();
        if let Some(old) = self.signals.take() {
            self.set_signals(true);
            if let Some(new) = &mut self.signals {
                (new.cab.passed, new.cab.stops) = (old.cab.passed, old.cab.stops);
            }
        }
        if let Some(radio) = &mut self.radio {
            radio.go_round(course.length);
        }
        self.call_by_number();
    }
    /// Whether the train gets another number at this station.
    pub(crate) fn renames(&self, at: usize) -> bool {
        self.plan.service.as_ref().and_then(|s| s.renamed.as_ref()).is_some_and(|r| r.0 == self.course.stations[at].i)
    }
    fn call_by_number(&mut self) {
        if let (Some(radio), Some(train)) = (&mut self.radio, &self.plan.train) {
            radio.rename(&train.number);
        }
    }
    /// Where one run of the timetable ends and the train takes over another it
    /// gets the number of that.
    fn change_number(&mut self) {
        let Some((_, number)) = self.plan.service.as_ref().and_then(|s| s.renamed.clone()).filter(|_| self.renames(self.current)) else { return };
        self.give_number(number);
    }
    fn give_number(&mut self, number: String) {
        let mut plan = (*self.plan).clone();
        if let Some(train) = &mut plan.train {
            train.number = number;
        }
        self.plan = plan.into();
        self.call_by_number();
    }
    pub fn progress(&self) -> f64 {
        let from = self.current_platform().berth;
        clamp((self.position - from) / js::or(self.target_platform().berth - from, 1.), 0., 1.)
    }
    pub fn braking_distance(&self) -> f64 {
        let brake = js::min(self.course.line.drive.service(), self.grip_to(self.target_platform().berth));
        self.speed * self.speed / (2. * brake) + self.speed * self.effort.kind.late(brake)
    }
    /// km/h
    pub fn reference(&self) -> f64 {
        self.reference_after(0.)
    }
    /// The same so many metres on.
    fn reference_after(&self, way: f64) -> f64 {
        js::min(
            self.course.suggested(self.position + way),
            (js::min(1.32, 2. * self.grip_to(self.target_platform().berth)) * js::max(0., self.remaining() - way)).sqrt() * 3.6,
        )
    }
    /// Seconds to the stop `dist` metres ahead without power from now on.
    fn coasts_in(&self, dist: f64) -> f64 {
        let (course, train) = (&self.course, &self.course.line.drive);
        let (mut v, mut x, mut t) = (self.speed, 0., 0.);
        while v * v / 1.33 < dist - x {
            let at = self.position + x;
            v = js::min(v + train.rolling(v, self.load.on(course, at, false)), course.suggested(at) / 3.6);
            if v < 8. {
                return f64::INFINITY;
            }
            (x, t) = (x + v, t + 1.);
        }
        t + v / 0.665
    }
    /// How far the screen doors of the platform are open.
    pub fn screen_doors(&self) -> f64 {
        let [from, way] = SCREEN_DOORS;
        if self.phase == Phase::Closing { 1. - smooth((self.stage - from) / way) } else { self.doors }
    }
    /// How far the doors are open on each side.
    pub fn left(&self) -> f64 {
        self.doors_at(-1.)
    }
    pub fn right(&self) -> f64 {
        self.doors_at(1.)
    }
    fn doors_at(&self, side: Dir) -> f64 {
        if self.course.door_side(self.current_platform()) == side { self.doors } else { 0. }
    }
    pub fn ato_available(&self) -> bool {
        let code = self.plan.line.code.as_bytes();
        code.first() == Some(&b'K') && code.get(1).is_some_and(|c| b"256789abegjklmnp".contains(c))
    }
    /// The share of the tractive effort which the motors give just now.
    pub fn powering(&self) -> f64 {
        clamp(self.effort.force() / self.load.ratings(self.course.line.drive).traction(self.speed), 0., 1.)
    }
    pub fn traction_ready(&self) -> bool {
        if self.phase == Phase::Closed && self.notch > 0 {
            return false;
        }
        self.doors == 0. && self.buzzer == 0. && matches!(self.phase, Phase::Closed | Phase::Driving | Phase::Missed)
    }
    pub fn can_dispatch(&self) -> bool {
        self.mode == Mode::Drive
            && self.reverser == Reverser::Forward
            && self.ato_available()
            && self.phase == Phase::Closed
            && self.traction_ready()
            && self.notch == 0
            && self.speed == 0.
            && self.current < self.last
    }
    pub fn at_reverse_boundary(&self) -> bool {
        self.reverser == Reverser::Reverse && self.position <= self.reverse_boundary
    }
    fn traction_blocked(&self) -> bool {
        self.changeover.as_ref().is_some_and(|c| c.traction_blocked)
    }

    fn emit(&mut self, name: EventName) {
        self.events.push((name, self.elapsed));
    }
    fn set_stage(&mut self, phase: Phase) {
        self.phase = phase;
        self.stage = 0.;
    }
    fn update_changeover(&mut self, automatic: bool) {
        if let Some(change) = &mut self.changeover {
            change.update(self.position, automatic);
        }
    }
    pub fn update_brakes(&mut self, dt: f64) {
        // The gauges show what has come of the handle, not where it stands.
        let emergency = self.effort.rapid();
        let (force, service) = (js::max(0., -self.effort.force()), self.course.line.drive.service());
        // Beyond the service brake up to 440 kPa instead of 360.
        let beyond = clamp((force - service) / (self.course.line.drive.rapid() - service), 0., 1.) * 80. / 360.;
        let demand = js::min(1., force / service) + beyond;
        let (velocity, supplied) = (self.velocity(), !self.traction_blocked());
        if let Some(brakes) = &mut self.brakes {
            brakes.update(dt, demand, velocity, emergency, supplied);
        }
    }

    /// What holds the train at a platform, or in other phases without driving.
    fn hold_still(&mut self, dt: f64) {
        let service = self.course.line.drive.service();
        let emergency = self.notch == -9;
        let force = if emergency { self.course.line.drive.rapid() } else { service * clamp(js::max(0.28, -self.notch as f64 / 8.), 0., 1.) };
        let power = self.course.line.drive.traction(0.);
        self.effort.ask(-force, power, emergency);
        self.effort.step(power, dt);
    }
    /// As if the handle had been where it is for a while, as in a picture.
    pub fn settle(&mut self) {
        self.weigh();
        let line = &self.course.line;
        let power = self.load.ratings(line.drive).traction(self.speed);
        let service = line.drive.service();
        let force = match self.notch {
            _ if self.stopped() => -service * clamp(js::max(0.28, -self.notch as f64 / 8.), 0., 1.),
            -9 => -line.drive.rapid(),
            n if n > 0 => power * n as f64 / 5.,
            n => service * n as f64 / 8.,
        };
        self.effort.set(force, power);
        self.update_brakes(0.);
    }
    pub fn toggle_regen(&mut self) {
        if self.derailment.is_some() || self.mode != Mode::Drive {
            return;
        }
        if let Some(brakes) = &mut self.brakes {
            brakes.cut_out = !brakes.cut_out;
            self.update_brakes(0.);
        }
    }
    pub fn switch_power(&mut self) {
        self.switch(ChangeoverState::can_switch_power, |c| c.power = c.required_power());
    }
    pub fn switch_signal(&mut self) {
        self.switch(ChangeoverState::can_switch_signal, |c| c.signal = c.required_signal());
    }
    fn switch(&mut self, ready: fn(&ChangeoverState) -> bool, act: fn(&mut ChangeoverState)) {
        if self.derailment.is_some() {
            return;
        }
        if let Some(change) = self.changeover.as_mut().filter(|c| ready(c)) {
            act(change);
            change.update(self.position, false);
            self.update_brakes(0.);
        }
    }
    /// One detent towards forward or reverse. False when it is locked.
    pub fn move_reverser(&mut self, forward: bool) -> bool {
        self.reverser.next(forward).is_some_and(|next| self.select_reverser(next))
    }
    /// The reverser can be moved now. Its buttons ask this as well.
    pub fn reverser_free(&self) -> bool {
        self.brakes.is_some()
            && self.mode == Mode::Drive
            && !self.ato
            && self.derailment.is_none()
            && self.phase != Phase::End
            && self.speed == 0.
            // A held brake keeps a stopped train in place while the direction
            // changes. Only a power notch locks the reverser.
            && self.notch <= 0
            && !self.towing
    }
    pub fn select_reverser(&mut self, next: Reverser) -> bool {
        if !self.reverser_free() {
            return false;
        }
        self.reverser = next;
        if next == Reverser::Reverse {
            // The previous departure and completed changeovers bound this leg.
            // Passing the target in reverse must not stop the train on the marker.
            if self.phase == Phase::Closed {
                self.reverse_boundary = self.position;
            }
            self.limit_reverse();
        }
        true
    }
    fn limit_reverse(&mut self) {
        if self.changeover.is_some() {
            for section in changeover_sections(&self.course) {
                if section.end <= self.position {
                    self.reverse_boundary = js::max(self.reverse_boundary, section.end);
                }
            }
        }
    }
    pub fn operate_ato(&mut self) {
        if self.ato {
            self.set_notch(0);
        } else if self.can_dispatch() {
            self.ato = true;
        }
    }

    /// Adapt cruise and dwell only. No received observation may move the
    /// train by itself, override a player's controls or advance to a
    /// different stop. Times are in ms.
    pub fn observe(&mut self, vehicle: Option<&Vehicle>, source_time: f64, now: f64, rate: f64) {
        self.following = false;
        self.reference_hold = false;
        self.follow_error = 0.;
        let c = &self.course;
        let Some(vehicle) = vehicle.filter(|v| {
            self.follow_enabled
                && self.mode == Mode::Ride
                && rate == 1.
                && v.basis == "live"
                && self.plan.train.as_ref().is_some_and(|t| t.id == v.id)
                && v.dir == c.dir
                && v.line == c.line.code
                && now - v.updated_at <= 120000.
                && now - source_time <= 40000.
        }) else {
            return;
        };
        let at = |i: usize| c.stations.get(c.travel_index(i));
        let (Some(a), Some(b)) = (at(vehicle.from), at(vehicle.to.unwrap_or(vehicle.from))) else { return };
        if b.index < a.index {
            return;
        }
        let pos = mix(a.berth, b.berth, progress_at(vehicle, (now - source_time) * 0.001));
        let error = pos - self.position;
        if error.abs() > 380. {
            return;
        }
        let shorten = self.phase == Phase::Open && b.index > self.current && self.stage > 3.;
        self.reference_hold = vehicle.to.is_none() && a.index == self.current || pos < self.position - 40.;
        self.following = true;
        self.reference_age = js::max(0., js::round((now - vehicle.updated_at) / 1000.));
        self.follow_error = error;
        if shorten {
            self.dwell = js::min(self.dwell, 1.1);
        }
    }

    fn next_stop(&self) -> usize {
        self.calls.iter().copied().find(|&s| s > self.current).unwrap_or(self.last)
    }
    fn depart(&mut self) {
        if self.current >= self.last {
            return;
        }
        self.target = self.next_stop();
        self.set_stage(Phase::Driving);
        self.emit(EventName::Depart);
        self.corrected = false;
        self.sped = 0.;
        self.maximum = 0.;
        self.announcer = false;
        self.leg_time = self.elapsed;
        self.manual = self.mode == Mode::Drive && !self.ato;
    }
    /// The derailment cut the announcement of the next stop short.
    pub fn announce_again(&mut self) {
        if self.phase == Phase::Driving {
            self.announcer = false;
        }
    }
    pub fn switch_mode(&mut self) {
        let drive = self.mode == Mode::Drive;
        let backing = self.reverser == Reverser::Reverse && self.speed > 0.;
        let handing_back = self.phase == Phase::Driving && self.reverser == Reverser::Reverse && self.remaining() < -ARRIVAL_WINDOW;
        // A player may hand over a correction under way, not an arbitrary
        // backwards move on the open line. Never turn a moving train around.
        if self.derailment.is_some() || backing && (self.brakes.is_none() || self.remaining() > ARRIVAL_WINDOW) {
            return;
        }
        if !backing {
            self.reverser = Reverser::Forward;
        }
        self.ato = false;
        self.auto_braking = false;
        self.derail_risk = 0.;
        self.terminal_brake = false;
        self.mode = if drive { Mode::Ride } else { Mode::Drive };
        self.update_changeover(drive);
        self.notch = if backing { -8 } else { 0 };
        if self.brakes.is_some() && (backing || handing_back || self.phase == Phase::Missed) {
            self.corrected = false;
            self.manual = !drive;
            if backing {
                self.effort.lose_power();
            } else {
                // Allow the full warning interval even after a long manual stop.
                self.set_stage(Phase::Missed);
            }
        }
        if drive {
            self.manual = false;
            if self.phase == Phase::Open {
                self.dwell = js::max(2.7, self.departure_time().unwrap_or(0.) - self.service_time() - CLOSING);
            }
        }
        self.update_brakes(0.);
        self.emit(EventName::Change);
    }
    pub fn set_notch(&mut self, n: i32) {
        let seoul = self.brakes.is_some();
        let missed = self.phase == Phase::Missed && seoul;
        if self.mode == Mode::Ride || self.derailment.is_some() || self.phase == Phase::End {
            return;
        }
        if !seoul && !matches!(self.phase, Phase::Closed | Phase::Driving) {
            return;
        }
        if seoul && n > 0 && !self.traction_ready() {
            // A protected stop may leave the handle in power. Reducing it
            // toward coast must never dispatch the train or queue a restart.
            self.notch = self.notch.min(n);
            return;
        }
        if self.ato {
            self.ato = false;
            self.auto_braking = false;
            if self.phase == Phase::Missed || self.reverser == Reverser::Reverse {
                self.corrected = false;
                self.manual = true;
            }
        }
        if n <= 0 {
            self.towing = false;
        } else {
            if self.reverser == Reverser::Neutral
                || missed && self.reverser != Reverser::Reverse
                || self.at_reverse_boundary()
            {
                return;
            }
            if let Some(change) = self.changeover.as_ref().filter(|c| c.traction_blocked) {
                if self.reverser == Reverser::Forward
                    && change.neutral
                    && !change.can_switch_power()
                    && self.speed < 0.04
                {
                    self.towing = true;
                    self.notch = 0;
                }
                return;
            }
        }
        self.detents += n.clamp(-9, 5).abs_diff(self.notch);
        self.notch = n.clamp(-9, 5);
        if self.phase == Phase::Closed && self.notch > 0 {
            self.depart();
        }
        if missed && self.notch > 0 {
            self.corrected = false;
            self.set_stage(Phase::Driving);
        }
        self.update_brakes(0.);
        if self.notch == -9 {
            self.emit(EventName::Brake);
        }
    }
    /// Take over the place and the controls of a train which stands here.
    pub fn continue_at_station(&mut self, previous: &Simulation) {
        if self.brakes.is_none() {
            return;
        }
        self.position = self.current_platform().berth + (previous.position - previous.current_platform().berth);
        self.reverse_boundary = self.position;
        self.auto_doors = previous.auto_doors;
        if self.mode == Mode::Drive {
            self.notch = previous.notch;
            self.reverser = previous.reverser;
            self.update_brakes(0.);
        }
    }
    pub fn toggle_auto_doors(&mut self) {
        if self.brakes.is_none()
            || self.mode != Mode::Drive
            || self.derailment.is_some()
            || self.phase == Phase::End
        {
            return;
        }
        self.auto_doors = !self.auto_doors;
        if self.auto_doors && self.phase == Phase::Open {
            self.dwell = js::max(3., self.dwell);
        }
    }
    pub fn use_door(&mut self) {
        self.move_doors(false);
    }
    fn move_doors(&mut self, automatic: bool) {
        if self.derailment.is_some() || self.speed > 0.01 {
            return;
        }
        match self.phase {
            Phase::Open => {
                if self.brakes.is_none() || self.mode == Mode::Ride {
                    self.notch = 0;
                }
                self.set_stage(Phase::Closing);
                self.emit(EventName::Close);
            }
            Phase::Closed | Phase::Stopped => {
                self.ato = false;
                if !automatic {
                    self.auto_doors = false;
                }
                self.buzzer = 0.;
                self.set_stage(Phase::Opening);
                self.emit(EventName::Unlock);
            }
            _ => (),
        }
    }
    /// Put a train of the Tokyo edition back on its marker.
    pub fn recover(&mut self) {
        if self.brakes.is_some() {
            return;
        }
        if self.phase == Phase::Missed
            || self.phase == Phase::Driving && self.speed < 0.025 && self.remaining().abs() < 20.
        {
            self.corrected = true;
            self.arrive();
        }
    }
    /// A cautious limit for the game, using the same overrun distance as the
    /// other edition. Never override the departure or a change of equipment.
    fn overrun_limit(&self) -> f64 {
        js::min(120., self.course.half_train + 20.)
    }
    fn rear_blocked(&self) -> bool {
        self.traction_blocked()
            || self.towing
            || self.radio.as_ref().is_some_and(|r| r.no_power(self.elapsed) || r.stay(self.elapsed))
            || self.signals.as_ref().is_some_and(|s| s.followed() || s.cab.hold != Hold::None)
    }
    fn can_back_to(&self, marker: f64) -> bool {
        if marker < self.reverse_boundary || self.position > marker + self.overrun_limit() || self.rear_blocked() {
            return false;
        }
        // There is no reverse route setting in the game. Do not presume a
        // route over points, or take either end back across a signal.
        let half = self.course.half_train;
        let signal = |d: f64| [d - half, d + half].into_iter().any(|x| x > marker && x <= self.position);
        if self.signals.as_ref().is_some_and(|s| s.heads().any(signal)) {
            return false;
        }
        !turnouts(&self.course).iter().chain(crossing_turnouts(&self.course)).any(|t| {
            (t.main == Road::Own || t.branch == Road::Own)
                && t.start.max(t.end) >= marker - half
                && t.start.min(t.end) <= self.position + half
        })
    }
    /// Entered at rest and with interlocked doors. The existing saved phase,
    /// direction, correction flag, target and effort suffice to resume it.
    fn take_over_miss(&mut self) {
        self.notch = 0;
        self.reverser = Reverser::Forward;
        self.corrected = true;
        self.manual = false;
        let marker = self.target_platform().berth;
        if self.remaining().abs() <= ARRIVAL_WINDOW {
            return self.arrive();
        }
        if self.position < marker {
            return self.set_stage(Phase::Driving);
        }
        self.limit_reverse();
        if self.can_back_to(marker) {
            self.overrun = Some(Overrun::Back);
            self.reverser = Reverser::Reverse;
            self.set_stage(Phase::Driving);
            return;
        }
        // Keep the last real stop and its departure. Advance the target only
        // to a scheduled call, without fabricating a stop or a door cycle.
        let next = self.calls.iter().copied().find(|&i| i > self.target && self.course.stations[i].berth > self.position);
        if let Some(i) = next {
            self.target = i;
        } else if self.goes_round() {
            self.go_round();
        } else {
            // No station ahead. Remain interlocked in Missed, not a successful
            // terminal arrival. A new handover may check again.
            self.ato = false;
            self.notch = -8;
            self.overrun = Some(Overrun::Hold);
            return;
        }
        self.reverse_boundary = self.position;
        self.corrected = false;
        self.announcer = false;
        self.overrun = Some(Overrun::Next(self.target));
        self.set_stage(Phase::Driving);
    }
    fn arrive(&mut self) {
        let ride = self.mode == Mode::Ride;
        if self.brakes.is_none() || ride || self.ato {
            self.notch = 0;
        }
        self.derail_risk = 0.;
        // After an ATO correction, release the one-stop command at door
        // opening. Ordinary ATO arrivals still leave the doors to the player.
        self.ato = self.ato && self.brakes.is_some() && self.corrected;
        self.terminal_brake = false;
        let marker = self.target_platform();
        let (d, name) = (marker.berth, marker.stop.name.clone());
        self.last_error = self.position - d;
        let penalty = 100. - 35. * self.last_error.abs() - js::min(40., self.sped * 2.);
        self.results.push(Arrival {
            name,
            error: self.last_error,
            corrected: self.corrected,
            time: self.elapsed - self.leg_time,
            max_speed: self.maximum,
            automatic: !self.manual,
            score: if self.corrected { 0. } else { js::max(0., js::round(penalty)) },
        });
        self.speed = 0.;
        self.accel = 0.;
        if self.brakes.is_none() {
            self.position = d;
        }
        self.update_changeover(ride);
        self.current = self.target;
        self.target = self.next_stop();
        self.reverse_boundary = self.position;
        self.auto_braking = false;
        self.over_limit = false;
        self.change_number();
        if self.current == self.last && self.goes_round() {
            self.go_round();
        }
        self.set_stage(Phase::Stopped);
        self.emit(EventName::Arrival);
    }

    /// Gameplay thresholds only. Brief excesses are scored as before. A
    /// sustained large excess builds risk, with quicker onset in tight curves.
    fn check_speed(&mut self, dt: f64) {
        let limit = self.derail_limit();
        let excess = self.velocity() - limit;
        let threshold = js::max(14., limit * 0.2);
        if excess < threshold || self.speed < 2. {
            self.derail_risk = js::max(0., self.derail_risk - dt * 0.75);
            return;
        }
        let bend = self.course.curvature(self.position);
        let severity = clamp((excess - threshold) / 32., 0., 1.);
        let rate = (0.12 + 0.22 * severity) * (1. + js::min(0.45, bend.abs() * 100.));
        // Give the player time to respond to a speed drop. Holding a brake
        // key alone does not help until the train actually slows down.
        let slowing = clamp((-self.accel - 0.25) / 0.9, 0., 1.);
        self.derail_risk += dt * rate * (1. - 0.83 * slowing);
        if self.derail_risk >= 1. {
            self.derail(Cause::Overspeed, 0, if bend < 0. { -1. } else { 1. });
        }
    }
    pub fn derail(&mut self, cause: Cause, car: usize, side: Dir) {
        if self.derailment.is_some()
            || self.phase != Phase::Driving
            || self.mode != Mode::Drive
            || self.ato
            || self.brakes.is_none()
        {
            return;
        }
        self.derailment = Some(Derailment {
            cause,
            speed: self.velocity(),
            limit: if cause == Cause::Overspeed { self.derail_limit() } else { self.line_speed() },
            position: self.position,
            side,
            elapsed: 0.,
            duration: 3.6,
            car,
            began: self.elapsed,
            impacts: Default::default(),
        });
        self.set_stage(Phase::Derailed);
        self.derail_risk = 0.;
        self.over_limit = false;
        self.auto_braking = false;
        self.notch = -9;
        self.towing = false;
        self.emit(EventName::Derail);
    }
    /// The front meets the rear of a train that goes at `ahead` m/s.
    fn run_into(&mut self, ahead: f64) {
        let closing = (self.speed - ahead) * 3.6;
        // The speed has no sign. Backing away is not closing in.
        if closing <= 0. || self.reverser == Reverser::Reverse {
            return;
        }
        if closing >= COUPLING {
            self.derail(Cause::Collision, 0, 1.);
        }
        if self.derailment.is_none() {
            // The couplers take the blow.
            if closing > 0.5 {
                self.bumped = Some((self.elapsed, closing));
            }
            (self.speed, self.accel) = (ahead, 0.);
            self.effort.lose_power();
            self.notch = self.notch.min(0);
        }
    }
    /// Integrate the ease-out analytically. Impact stops the front at the
    /// contact point. The remaining movement is a local deformation of cars.
    fn slide(&mut self, dt: f64, incident: Derailment) {
        let elapsed = js::min(incident.duration, incident.elapsed + dt);
        let start = incident.speed / 3.6;
        let rest = 1. - elapsed / incident.duration;
        let overspeed = incident.cause == Cause::Overspeed;
        let travel =
            if overspeed { start * incident.duration * (1. - js::pow(rest, 4.)) / 4. } else { 0. };
        let next = js::min(incident.position + travel, self.buffer.unwrap_or(f64::INFINITY));
        let sliding = overspeed && Some(next) != self.buffer;
        self.distance_travelled += next - self.position;
        self.position = next;
        self.speed = if sliding { start * js::pow(rest, 3.) } else { 0. };
        self.accel = if sliding { -3. * start * js::pow(rest, 2.) / incident.duration } else { 0. };
        self.derailment = Some(Derailment { elapsed, ..incident });
        if elapsed >= incident.duration {
            self.set_stage(Phase::End);
        }
    }
    /// Keep speed, brake blending and odometry unsigned. Only the direction
    /// of motion and the gradient change when backing up on the same track.
    fn reverse_step(&mut self, dt: f64, a: f64, rolling: f64, power: f64) {
        let v = self.speed;
        let auto = self.mode == Mode::Ride || self.ato;
        let mut room = js::max(0., self.position - self.reverse_boundary);
        let mut limit = js::min(REVERSE_SPEED, (1.6 * room).sqrt());
        let mut force = a - rolling;
        if auto {
            // Stop an inherited manual move before making a new decision.
            // Do the same if a following train has entered during the move.
            let left = -self.remaining();
            if !self.corrected || self.notch == -9 || left < 0. || !self.can_back_to(self.target_platform().berth) {
                self.notch = if self.corrected { -9 } else { -8 };
                self.effort.lose_power();
                force = if self.corrected { -self.course.line.drive.rapid() } else { -self.course.line.drive.service() };
            } else {
                // Creep under the existing reverse limit. At the marker the
                // braking envelope tends to zero, travel is still integrated.
                room = js::min(room, left);
                limit = limit.min(1.8).min((0.8 * room).sqrt());
                let demand = if room <= 0.01 || v > 0. && v * v >= 0.8 * room {
                    -0.4
                } else {
                    clamp((limit - v) * 1.4, -0.4, 0.45)
                };
                force = clamp(demand - rolling, -self.course.line.drive.service(), power);
                self.notch = if demand < 0. { -4 } else { 2 };
            }
        }
        self.effort.ask(force, power, self.notch == -9);
        self.accel = self.effort.step(power, dt) + rolling;
        self.on_rail(rolling, dt);
        self.speed = dynamics::velocity(v, self.accel, dt, limit);
        if v < 0.005 && self.notch <= 0 {
            self.speed = 0.;
        }
        self.accel = (self.speed - v) / dt;
        self.auto_braking = self.speed == limit && self.accel < 0.;
        self.over_limit = false;
        self.terminal_brake = false;
        self.derail_risk = js::max(0., self.derail_risk - dt * 0.75);
        let dx = js::min(room, dynamics::travel(v, self.speed, dt));
        self.position -= dx;
        self.distance_travelled += dx;
        self.update_changeover(auto);
        self.maximum = js::max(self.maximum, self.velocity());
        if self.at_reverse_boundary() || auto && dx >= room {
            self.speed = 0.;
            self.accel = 0.;
            self.auto_braking = false;
        }
        if self.speed == 0. && (self.notch <= 0 || auto && dx >= room) {
            let remaining = self.remaining();
            if auto {
                self.reverser = Reverser::Forward;
                self.notch = 0;
                self.effort.lose_power();
                self.corrected = true;
            }
            if remaining.abs() <= ARRIVAL_WINDOW {
                self.arrive();
            } else if remaining < -ARRIVAL_WINDOW {
                self.corrected = false;
                self.set_stage(Phase::Missed);
            }
        }
    }
    /// Pass fixed or variable dt in seconds. Substeps avoid frame-rate
    /// dependent braking.
    pub fn step(&mut self, dt: f64) {
        if !dt.is_finite() || dt <= 0. {
            return;
        }
        let n = (dt * 60.).ceil();
        for _ in 0..n as usize {
            if self.phase == Phase::End {
                break;
            }
            let running = self.derailment.is_none();
            self.integrate(dt / n);
            if self.brakes.is_some() {
                self.update_brakes(dt / n);
            }
            // Do not consume a fast-forward frame as part of the incident.
            if running && self.derailment.is_some() {
                break;
            }
        }
    }
    fn integrate(&mut self, dt: f64) {
        if let Some(incident) = self.derailment {
            let delta = js::min(dt, incident.duration - incident.elapsed);
            self.elapsed += delta;
            self.stage += delta;
            self.slide(delta, incident);
            return;
        }
        self.elapsed += dt;
        self.stage += dt;
        if let Some(rails) = &mut self.adhesion {
            rails.pass(dt);
            if self.phase != Phase::Driving {
                rails.rest();
            }
        }
        if self.phase != Phase::Driving {
            self.hold_still(dt);
        }
        let time = self.service_time();
        if let Some(signals) = &mut self.signals {
            signals.step(&self.course, time, self.position, self.speed);
        }
        if let Some(ahead) = self.signals.as_ref().and_then(Signals::touched) {
            self.run_into(ahead);
        }
        self.step_radio(dt);
        let stay = self.radio.as_ref().is_some_and(|r| r.stay(self.elapsed));
        let auto = self.mode == Mode::Ride || self.ato;
        let t = self.stage;
        match self.phase {
            Phase::Driving => self.drive(dt, auto),
            Phase::Open => {
                if auto || self.auto_doors {
                    self.dwell -= dt;
                    if self.dwell <= 0. && !stay && (!self.reference_hold || t >= 41.) {
                        self.move_doors(true);
                    }
                }
            }
            Phase::Closing => {
                self.doors = 1. - smooth((t - 1.48) / 1.9);
                if t >= 3.6 {
                    self.set_stage(Phase::Closed);
                    if self.brakes.is_some() {
                        self.buzzer = 0.8;
                    }
                    self.emit(EventName::Lock);
                    if self.buzzer != 0. {
                        self.emit(EventName::Buzzer);
                    }
                }
            }
            Phase::Closed => {
                self.buzzer = if self.buzzer <= dt + 1e-9 { 0. } else { self.buzzer - dt };
                if auto
                    && self.buzzer == 0.
                    && t > 0.9
                    && self.service_time() >= self.departure_time().unwrap_or(0.)
                    && !stay
                    && !self.signals.as_ref().is_some_and(Signals::held)
                {
                    self.depart();
                }
            }
            Phase::Opening => {
                self.doors = smooth((t - 0.15) / 1.82);
                if t >= 2.1 {
                    self.dwell = match self.departure_time() {
                        Some(at) if at != 0. => js::max(3., at - self.service_time() - CLOSING),
                        _ => 8.5,
                    };
                    self.set_stage(if self.current == self.last { Phase::End } else { Phase::Open });
                    self.emit(EventName::Opened);
                    if self.phase == Phase::End {
                        self.step_radio(0.);
                    }
                }
            }
            Phase::Stopped => {
                if (auto || self.auto_doors) && t > 0.65 {
                    self.move_doors(true);
                }
            }
            Phase::Missed => {
                if auto && t > 1.2 {
                    if self.brakes.is_none() {
                        self.recover();
                    } else if !self.corrected && self.speed == 0. && self.traction_ready() && !stay
                        && !self.radio.as_ref().is_some_and(|r| r.no_power(self.elapsed))
                    {
                        self.take_over_miss();
                    }
                }
            }
            Phase::Derailed | Phase::End => (),
        }
    }
    fn drive(&mut self, dt: f64, auto: bool) {
        self.weigh();
        let course = self.course.clone();
        let line = &course.line;
        let train = self.load.ratings(line.drive);
        let seoul = self.brakes.is_some();
        let v = self.speed;
        let reversing = self.reverser == Reverser::Reverse;
        let signed_grade = self.load.on(&course, self.position, reversing);
        let mut a = train.acceleration(v, signed_grade, self.notch);
        let power = train.traction(v);
        let rolling = train.rolling(v, signed_grade);
        if reversing {
            return self.reverse_step(dt, a, rolling, power);
        }
        let service = train.service();
        let drag = train.resistance(v);
        let target_stop = &course.stations[self.target];
        let dist = target_stop.berth - self.position;
        let grip = self.grip_to(target_stop.berth);
        // An order given now works only after a while. Whatever drives by
        // itself looks at where the train will be then.
        let helped = auto || self.driver_assist || self.terminal_brake || self.terminal.is_some();
        let soon = if helped { self.effort.ahead(v, signed_grade, &train) } else { Ahead { speed: v, way: 0., force: self.effort.force() } };
        let settled = self.effort.settles(&soon, signed_grade, &train);
        // The brake reaches a usual rate only on the way.
        let build = |rate: f64| soon.speed * self.effort.build(soon.force, js::min(soon.force, -rate)) / 2.;
        let far = dist - soon.way - build(js::min(0.6, grip));
        let mut maximum = js::min(self.reference(), self.reference_after(soon.way + build(0.4) + soon.speed * EARLY)) / 3.6;
        if auto && grip < 0.59 {
            // The advisory speeds count on this braking. Follow them earlier.
            let early = v * v / 2. * (1. / grip - 1. / 0.59);
            for i in 1..=4 {
                maximum = js::min(maximum, course.suggested(self.position + early * f64::from(i) / 4.) / 3.6);
            }
        }
        if let Some(signals) = self.signals.as_ref().filter(|_| auto || self.driver_assist) {
            maximum = js::min(maximum, signals.advice(soon.speed, grip, soon.way + build(js::min(0.5, grip))));
        }
        if let Some(radio) = &self.radio {
            maximum = js::min(maximum, radio.advice(self.position + soon.way + build(js::min(0.5, grip)), grip) / 3.6);
        }
        // Reserve time for the final service brake, without exceeding the
        // curve or speed limit when the train is late.
        let seconds = if auto {
            let loss = self
                .schedule_loss
                .as_ref()
                .map_or(0., |times| loss_at(times, target_stop.berth) - loss_at(times, self.position));
            self.arrival_time().unwrap_or(0.) - self.service_time() - v / 1.33 - loss
        } else {
            0.
        };
        // The fast lines run up at full power and coast when that is enough.
        let coasting = auto && line.max > FAST && {
            let left = self.arrival_time().unwrap_or(0.) - self.service_time() - EARLY_IN;
            let idle = self.effort.asked(power) <= 0.;
            left > 0. && self.coasts_in(dist) <= left + if idle { 4. } else { 0. }
        };
        let target = if seconds > 0. && line.max <= FAST {
            js::min(maximum, js::max(3.5, dist / seconds))
        } else if self.following && auto && dist > v * v / 1.24 + 30. {
            clamp(maximum + self.follow_error / 17., js::min(4.4, maximum), maximum)
        } else {
            maximum
        };
        let u = soon.speed;
        // Once it brakes for the stop it goes on, unless there is far less to do.
        let usual = js::min(0.665, grip);
        let begun = self.effort.asked(power) + rolling < -0.9 * usual;
        let usual = if begun { 0.85 * usual } else { usual };
        let approach = far < js::max(1.3, (u * u) / (2. * usual) + u * 0.14);
        // The last metres are left to the exact curve.
        let last = approach && dist < 12.;
        self.auto_braking = false;
        self.over_limit = v * 3.6 > self.line_speed() + 1.;
        if auto || self.driver_assist {
            // Keep braking down to the common stop threshold, even in the
            // final centimetres.
            let demand = if last { (v * v) / (2. * js::max(0.001, dist)) } else { (u * u) / (2. * js::max(0.001, far)) };
            let brake = approach && v > 0.07 || dist < 0.6;
            // At walking speed the distance curve tends to zero asymptotically.
            // Finish braking with a small finite demand, without moving the marker.
            let finish = seoul && !auto && dist <= 0.1 && v < 0.1;
            let mut command = if brake {
                -js::max(demand, if finish { 0.15 } else { 0. })
            } else {
                clamp((target - settled) * 1.28, -service, power - drag)
            };
            if maximum <= 0. && v < 0.3 && self.signals.is_some() {
                // Come to a stand before the signal.
                command = if v > 0. { -0.4 } else { 0. };
            }
            if !brake && settled < target - 0.35 {
                command = js::max(0.09, command);
            }
            if let Some(rails) = self.adhesion.as_ref().filter(|_| auto && command > 0.) {
                command = js::min(command, rails.power(v) - drag);
            }
            if !brake && maximum > 0. {
                // Its own orders on the way change what it expects. It does
                // not answer that at once, nor every trifle.
                let was = self.effort.asked(power) + rolling;
                let change = command - was;
                command = if change.abs() < 0.05 { was } else { was + change * js::min(1., dt / 0.5) };
            }
            if coasting && !brake {
                command = js::min(command, rolling);
            }
            if auto || a > command && (brake || settled >= target - 0.12) {
                // The controller asks for net acceleration. On a rising
                // grade or a bend full power leaves less for acceleration.
                let ceiling = if seoul { power.min(power + rolling) } else { power };
                a = clamp(command, -1.29, ceiling);
                self.auto_braking = a < -0.05;
                if auto {
                    // The step next to what is asked for. The handle itself
                    // rests, so that no detents are counted.
                    let force = a - rolling;
                    let steps = if force < 0. { force / service * 8. } else { force / power * 5. };
                    if self.notch < -8 || (steps - f64::from(self.notch)).abs() >= 0.7 {
                        self.notch = clamp(js::round(steps), -8., 5.) as i32;
                    }
                }
            }
        }
        // Game protection for the three inbound terminal platforms. Use a
        // separate stop envelope, independent of optional driver assistance.
        // Continue to respect a stronger brake command and never add power.
        let stopping = u * u >= js::min(1.6, 2. * grip) * js::max(0., far) || dist <= ARRIVAL_WINDOW;
        let terminal = if auto { None } else { self.terminal_signal() };
        let held = self.terminal_brake;
        if terminal.is_some_and(|s| {
            v > 0. && (stopping || v * 3.6 > s.limit || held && v * 3.6 >= s.limit - 2.)
        }) {
            if !held {
                self.emit(EventName::Brake);
            }
            self.terminal_brake = true;
            let required = if dist < 12. { v * v / (2. * js::max(0.01, dist)) } else { u * u / (2. * js::max(0.01, far)) };
            a = js::min(a, if stopping { -clamp(required, 0.5, 1.36) } else { -1.05 });
            self.auto_braking = true;
        } else {
            self.terminal_brake = false;
        }
        if self.radio.as_ref().is_some_and(|r| r.no_power(self.elapsed)) {
            a = js::min(a, rolling);
        }
        let ice = js::min(line.drive.forced, grip);
        let hold = self.signals.as_mut().map_or(Hold::None, |s| s.guard(dt, self.notch, ice, auto, &self.effort.kind));
        match hold {
            Hold::None => (),
            Hold::Service => {
                a = js::min(a, -0.9 * service);
                self.auto_braking = true;
            }
            Hold::Emergency => {
                a = js::min(a, -line.drive.forced);
                self.auto_braking = true;
            }
        }
        // Emergency braking for a missed stop, followed by an explicit re-spot.
        if dist < -ARRIVAL_WINDOW {
            a = -line.drive.forced;
            if seoul && !auto {
                self.auto_braking = true;
            } else {
                self.notch = -9;
            }
        }
        if self.over_limit {
            self.sped += dt;
        }
        if !self.announcer && v > 0.5 {
            // Leave time for the interchange motif, both languages and door side.
            let stop = &target_stop.stop;
            let interchange = stop.transfers.as_ref().is_some_and(|t| !t.is_empty())
                || matches!(stop.name.as_str(), "강동" | "성수");
            let lead = match (seoul, interchange) {
                (false, _) => 14.,
                (_, true) => 30.,
                _ => 21.,
            };
            if dist < js::max(95., v * lead) {
                self.announcer = true;
                self.emit(EventName::Approach);
            }
        }
        if let Some(change) = self.changeover.as_ref().filter(|c| c.traction_blocked) {
            // Keep rolling resistance, gradient and manual braking during the gap.
            a = js::min(a, rolling);
            self.notch = self.notch.min(0);
            // Simulated outside assistance for a train stranded inside the gap.
            if auto && change.neutral && v < 0.04 {
                self.towing = true;
            }
            if self.towing {
                a = clamp(1.5 - v, -0.3, 0.3);
            } else {
                self.effort.lose_power();
            }
        }
        let emergency = self.notch == -9 || hold == Hold::Emergency || dist < -ARRIVAL_WINDOW;
        // From the brake on it follows the curve to the marker without a lag,
        // which it has allowed for before.
        let braked = self.effort.force() < -0.2 && !emergency;
        if self.towing || braked && (last && (auto || self.driver_assist && self.auto_braking) || self.terminal_brake && dist < 12.) {
            self.effort.set(a - rolling, power);
        } else {
            self.effort.ask(a - rolling, power, emergency);
            self.effort.step(power, dt);
        }
        self.accel = self.effort.force() + rolling;
        self.on_rail(rolling, dt);
        let coasting = !auto && self.notch <= 0 && v < 0.005;
        if coasting && self.accel < 0. {
            self.accel = 0.;
        }
        self.speed = dynamics::velocity(v, self.accel, dt, (line.max + 5.) / 3.6);
        if coasting && !self.towing {
            self.speed = 0.;
        }
        let dx = dynamics::travel(v, self.speed, dt);
        self.position = course.shift(self.position, dx);
        self.distance_travelled += dx;
        self.update_changeover(auto);
        match &mut self.changeover {
            Some(change) if change.neutral => {
                if self.towing {
                    change.notice = Notice::Rescue;
                } else if self.speed < 0.04 && !change.can_switch_power() {
                    change.notice = Notice::Stranded;
                }
            }
            _ => self.towing = false,
        }
        if self.traction_blocked() {
            self.notch = self.notch.min(0);
        }
        self.maximum = js::max(self.maximum, self.velocity());
        if seoul && !auto {
            if let Some(buffer) = self.buffer.filter(|b| self.position >= *b) {
                self.distance_travelled -= self.position - buffer;
                self.position = buffer;
                self.derail(Cause::Buffer, 0, 1.);
                return;
            }
            self.check_speed(dt);
            if self.derailment.is_some() {
                return;
            }
        }
        let remaining = target_stop.berth - self.position;
        if remaining < -ARRIVAL_WINDOW {
            let legacy_stop = !seoul && (self.speed <= 0.02 || remaining < -self.overrun_limit());
            if self.speed == 0. || legacy_stop {
                self.speed = 0.;
                self.accel = 0.;
                if !seoul {
                    self.ato = false;
                }
                self.corrected = false;
                self.auto_braking = false;
                self.derail_risk = 0.;
                self.set_stage(Phase::Missed);
                self.emit(EventName::Miss);
            }
        } else if (if seoul && !auto { self.speed == 0. } else { self.speed < 0.04 }) && remaining <= ARRIVAL_WINDOW {
            self.arrive();
        }
    }
}
