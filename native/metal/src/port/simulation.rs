//! src/simulation.ts
use crate::course::{Course, Platform};
use crate::drive::adhesion::Adhesion;
use crate::drive::fall::Fall;
use crate::drive::radio::Radio;
use crate::drive::signals::{Hold, Signals};
use crate::drive::timing::CLOSING;
use crate::js;
use crate::lines::{Dir, Journey, Vehicle, clamp, dest_index, mix, progress_at};
use crate::scene::buffer_stop::buffer_stop;
pub use crate::scene::derailment::Cause;
use crate::scene::derailment::{Impact, Incident};
use crate::seoul::brake_blend::BrakeBlend;
use crate::seoul::changeover::{ChangeoverState, Notice, Signal, changeover_sections};
use crate::seoul::drive_state::{DriveState, TerminalSignal, derail_limit_at};
use crate::seoul::dynamics;
use crate::seoul::terminal::terminal_system;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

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
    pub auto_doors: bool,
    pub buzzer: f64,
    pub doors: f64,
    pub dwell: f64,
    /// Wall clock at the start in ms. The owner sets it.
    pub environment_start: f64,
    pub elapsed: f64,
    /// Seconds in the current phase.
    pub stage: f64,
    pub current: usize,
    pub target: usize,
    pub calls: Vec<usize>,
    pub last: usize,
    pub results: Vec<Arrival>,
    /// What happened and `elapsed` at that moment, until the owner takes it.
    pub events: Vec<(EventName, f64)>,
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
    /// Only while rain or snow falls.
    pub adhesion: Option<Adhesion>,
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
fn schedule_loss(course: &Course, max: f64) -> Vec<f64> {
    let mut times = vec![0.; (course.length / 10.).ceil() as usize + 1];
    let cruise = max / 3.6;
    let mut speed = cruise;
    for i in 1..times.len() {
        speed = js::min(
            course.suggested((i * 10) as f64) / 3.6,
            (speed * speed + 12. * js::min(1., 11. / speed)).sqrt(),
        );
        times[i] = times[i - 1] + 10. / speed - 10. / cruise;
    }
    times
}
/// Outside the route there is no figure, and the schedule does not apply.
fn loss_at(times: &[f64], d: f64) -> f64 {
    let i = (d / 10.).floor();
    if i >= 0. { times.get(i as usize).copied().unwrap_or(f64::NAN) } else { f64::NAN }
}

impl Simulation {
    pub fn new(course: Arc<Course>, plan: Arc<Journey>, mode: Mode) -> Result<Self, AtTerminal> {
        let stations = &course.stations;
        let train = plan.train.as_ref();
        let start = course.travel_index(plan.start);
        let end = course.travel_index(dest_index(&plan));
        let last = if end > start && end < stations.len() { end } else { stations.len() - 1 };
        if start >= last {
            return Err(AtTerminal);
        }
        let stops = match (train, &plan.stop_indices) {
            (Some(train), _) => &train.stop_indices[..],
            (None, Some(stops)) => stops,
            _ => &[],
        };
        let calls: Vec<usize> = (start..=last)
            .filter(|&i| i == start || i == last || stops.is_empty() || stops.contains(&stations[i].i))
            .collect();
        let position = stations[start].d;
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
            auto_doors: false,
            buzzer: 0.,
            doors: 1.,
            dwell: 5.,
            environment_start: 0.,
            elapsed: 0.,
            stage: 0.,
            current: start,
            target: calls[1],
            calls,
            last,
            results: vec![],
            events: vec![],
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
            buffer: if seoul && ends_there { buffer_stop(&course) } else { None },
            terminal: if ends_there { terminal_system(&course) } else { None },
            schedule_loss: plan.service.is_some().then(|| schedule_loss(&course, plan.line.max)),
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
            adhesion: None,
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
            && next.d > sim.position
        {
            sim.position = mix(sim.position, next.d, clamp(train.progress, 0., 0.985));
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
            let end = stations[last].d;
            sim.changeover = Some(ChangeoverState::new(&course, sim.position, end, mode == Mode::Ride));
        }
        if seoul {
            sim.brakes = Some(BrakeBlend::new(&plan.line.train));
            sim.update_brakes(0.);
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
        let mut rails = Adhesion::new(&self.course, fall, self.position, self.elapsed > 0., leaves);
        if let Some(rails) = &mut rails {
            rails.asked = self.accel;
        }
        self.adhesion = rails;
    }
    /// Trains ahead and behind with their signals. Only with a timetable.
    pub fn set_signals(&mut self, on: bool) {
        if !on {
            self.signals = None;
        } else if self.signals.is_none() {
            self.signals = Signals::new(&self.course, &self.plan, self.last, self.position, self.service_time(), self.environment_start / 1000. + 32400.);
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
        rails.asked = self.accel;
        let effort = self.accel - rolling;
        let service = self.course.line.brake / 3.6;
        let [held, dragged] = rails.hold(&self.course, self.position, self.speed, effort, service, self.notch == -9, dt);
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
            let grip = js::min(1.6, 2. * self.grip_to(self.target_platform().d));
            js::min(self.derail_limit(), ((grip * remaining).sqrt() * 3.6).ceil())
        };
        Some(TerminalSignal { system, limit, braking: self.terminal_brake })
    }
    pub fn derail_limit(&self) -> f64 {
        derail_limit_at(&self.course, self.position)
    }
    pub fn remaining(&self) -> f64 {
        self.target_platform().d - self.position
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
    pub fn progress(&self) -> f64 {
        let from = self.current_platform().d;
        clamp((self.position - from) / js::or(self.target_platform().d - from, 1.), 0., 1.)
    }
    pub fn braking_distance(&self) -> f64 {
        let brake = js::min(self.course.line.brake / 3.6, self.grip_to(self.target_platform().d));
        self.speed * self.speed / (2. * brake) + self.speed * 0.45
    }
    /// km/h
    pub fn reference(&self) -> f64 {
        js::min(
            self.course.suggested(self.position),
            (js::min(1.32, 2. * self.grip_to(self.target_platform().d)) * js::max(0., self.remaining())).sqrt() * 3.6,
        )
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
        let emergency = self.notch == -9;
        let manual = clamp(-self.notch as f64 / 8., 0., 1.);
        let assist =
            if self.auto_braking { clamp(-self.accel * 3.6 / self.course.line.brake, 0., 1.) } else { 0. };
        let demand = if emergency {
            1.
        } else if self.stopped() {
            js::max(0.28, manual)
        } else {
            js::max(assist, manual)
        };
        let (velocity, supplied) = (self.velocity(), !self.traction_blocked());
        if let Some(brakes) = &mut self.brakes {
            brakes.update(dt, demand, velocity, emergency, supplied);
        }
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
            if self.changeover.is_some() {
                for section in changeover_sections(&self.course) {
                    if section.end <= self.position {
                        self.reverse_boundary = js::max(self.reverse_boundary, section.end);
                    }
                }
            }
        }
        true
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
        let pos = mix(a.d, b.d, progress_at(vehicle, (now - source_time) * 0.001));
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
    pub fn switch_mode(&mut self) {
        let drive = self.mode == Mode::Drive;
        if self.derailment.is_some()
            || self.reverser == Reverser::Reverse && self.speed > 0.
            || self.brakes.is_some() && drive && self.phase == Phase::Missed
        {
            return;
        }
        self.reverser = Reverser::Forward;
        self.ato = false;
        self.auto_braking = false;
        self.derail_risk = 0.;
        self.terminal_brake = false;
        self.mode = if drive { Mode::Ride } else { Mode::Drive };
        self.update_changeover(drive);
        self.notch = 0;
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
        self.notch = n.clamp(-9, 5);
        if self.phase == Phase::Closed && self.notch > 0 {
            self.depart();
        }
        if missed && self.notch > 0 {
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
        self.position = self.current_platform().d + (previous.position - previous.current_platform().d);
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
    fn arrive(&mut self) {
        let ride = self.mode == Mode::Ride;
        if self.brakes.is_none() || ride || self.ato {
            self.notch = 0;
        }
        self.derail_risk = 0.;
        self.ato = false;
        self.terminal_brake = false;
        let marker = self.target_platform();
        let (d, name) = (marker.d, marker.stop.name.clone());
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
        if closing <= 0. {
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
    fn reverse_step(&mut self, dt: f64, a: f64, rolling: f64) {
        let v = self.speed;
        let room = js::max(0., self.position - self.reverse_boundary);
        let jerk = if self.notch == -9 { 6. } else { 2.9 };
        self.accel = dynamics::slew(self.accel, a, dt, jerk);
        self.on_rail(rolling, dt);
        let limit = js::min(REVERSE_SPEED, (1.6 * room).sqrt());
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
        self.update_changeover(false);
        self.maximum = js::max(self.maximum, self.velocity());
        if self.at_reverse_boundary() {
            self.speed = 0.;
            self.accel = 0.;
            self.auto_braking = false;
        }
        if self.speed == 0. && self.notch <= 0 {
            let remaining = self.remaining();
            if remaining.abs() <= ARRIVAL_WINDOW {
                self.arrive();
            } else if remaining < -ARRIVAL_WINDOW {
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
                if self.brakes.is_none() && auto && t > 1.2 {
                    self.recover();
                }
            }
            Phase::Derailed | Phase::End => (),
        }
    }
    fn drive(&mut self, dt: f64, auto: bool) {
        let course = self.course.clone();
        let line = &course.line;
        let seoul = self.brakes.is_some();
        let v = self.speed;
        let grade = course.grade(self.position);
        let reversing = self.reverser == Reverser::Reverse;
        let signed_grade = if reversing { -grade } else { grade };
        let mut a = dynamics::acceleration(v, signed_grade, line.accel, line.brake, self.notch);
        if let Some(rails) = &self.adhesion {
            // The controls go on from what they asked for, not from what came of it.
            self.accel = rails.asked;
        }
        if reversing {
            return self.reverse_step(dt, a, dynamics::rolling(v, signed_grade));
        }
        let power = dynamics::traction(v, line.accel);
        let service = line.brake / 3.6;
        let drag = dynamics::resistance(v);
        let rolling = dynamics::rolling(v, signed_grade);
        let target_stop = &course.stations[self.target];
        let mut maximum = self.reference() / 3.6;
        let dist = target_stop.d - self.position;
        let grip = self.grip_to(target_stop.d);
        if auto && grip < 0.59 {
            // The advisory speeds count on this braking. Follow them earlier.
            let early = v * v / 2. * (1. / grip - 1. / 0.59);
            for i in 1..=4 {
                maximum = js::min(maximum, course.suggested(self.position + early * f64::from(i) / 4.) / 3.6);
            }
        }
        if let Some(signals) = self.signals.as_ref().filter(|_| auto || self.driver_assist) {
            maximum = js::min(maximum, signals.advice(v, grip));
        }
        if let Some(radio) = &self.radio {
            maximum = js::min(maximum, radio.advice(self.position, grip) / 3.6);
        }
        // Reserve time for the final service brake, without exceeding the
        // curve or speed limit when the train is late.
        let seconds = if auto {
            let loss = self
                .schedule_loss
                .as_ref()
                .map_or(0., |times| loss_at(times, target_stop.d) - loss_at(times, self.position));
            self.arrival_time().unwrap_or(0.) - self.service_time() - v / 1.33 - loss
        } else {
            0.
        };
        let target = if seconds > 0. {
            js::min(maximum, js::max(3.5, dist / seconds))
        } else if self.following && auto && dist > v * v / 1.24 + 30. {
            clamp(maximum + self.follow_error / 17., js::min(4.4, maximum), maximum)
        } else {
            maximum
        };
        let approach = dist < js::max(1.3, (v * v) / (2. * js::min(0.665, grip)) + v * 0.14);
        self.auto_braking = false;
        self.over_limit = v * 3.6 > self.line_speed() + 1.;
        if auto || self.driver_assist {
            // Keep braking down to the common stop threshold, even in the
            // final centimetres.
            let demand = (v * v) / (2. * js::max(0.001, dist));
            let brake = approach && v > 0.07 || dist < 0.6;
            // At walking speed the distance curve tends to zero asymptotically.
            // Finish braking with a small finite demand, without moving the marker.
            let finish = seoul && !auto && dist <= 0.1 && v < 0.1;
            let mut command = if brake {
                -js::max(demand, if finish { 0.15 } else { 0. })
            } else {
                clamp((target - v) * 1.28, -service, power - drag)
            };
            if maximum <= 0. && v < 0.3 && self.signals.is_some() {
                // Come to a stand before the signal.
                command = if v > 0. { -0.4 } else { 0. };
            }
            if !brake && v < target - 0.35 {
                command = js::max(0.09, command);
            }
            if let Some(rails) = self.adhesion.as_ref().filter(|_| auto && command > 0.) {
                command = js::min(command, rails.power(v) - drag);
            }
            if auto || a > command && (brake || v >= target - 0.12) {
                a = clamp(command, -1.29, power);
                self.auto_braking = a < -0.05;
                if auto {
                    self.notch = if a < -0.04 {
                        -clamp(js::round(-a / service * 8.), 1., 8.) as i32
                    } else if a > 0.028 {
                        clamp(js::round(a / power * 5.), 1., 5.) as i32
                    } else {
                        0
                    };
                }
            }
        }
        // Game protection for the three inbound terminal platforms. Use a
        // separate stop envelope, independent of optional driver assistance.
        // Continue to respect a stronger brake command and never add power.
        let stopping = v * v >= js::min(1.6, 2. * grip) * dist || dist <= ARRIVAL_WINDOW;
        let terminal = if auto { None } else { self.terminal_signal() };
        let held = self.terminal_brake;
        if terminal.is_some_and(|s| {
            v > 0. && (stopping || v * 3.6 > s.limit || held && v * 3.6 >= s.limit - 2.)
        }) {
            if !held {
                self.emit(EventName::Brake);
            }
            self.terminal_brake = true;
            let required = v * v / (2. * js::max(0.01, dist));
            a = js::min(a, if stopping { -clamp(required, 0.5, 1.36) } else { -1.05 });
            self.auto_braking = true;
        } else {
            self.terminal_brake = false;
        }
        if self.radio.as_ref().is_some_and(|r| r.no_power(self.elapsed)) {
            a = js::min(a, rolling);
        }
        let ice = js::min(1.36, grip);
        let hold = self.signals.as_mut().map_or(Hold::None, |s| s.guard(dt, self.notch, ice, auto));
        match hold {
            Hold::None => (),
            Hold::Service => {
                a = js::min(a, -0.9 * service);
                self.auto_braking = true;
            }
            Hold::Emergency => {
                a = js::min(a, -1.36);
                self.auto_braking = true;
            }
        }
        // Emergency braking for a missed stop, followed by an explicit re-spot.
        if dist < -ARRIVAL_WINDOW {
            a = -1.36;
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
                self.accel = js::min(self.accel, rolling);
            }
        }
        let jerk = if auto {
            2.3
        } else if self.notch == -9 || hold == Hold::Emergency {
            6.
        } else {
            2.9
        };
        self.accel = if self.terminal_brake || (auto || self.driver_assist) && approach && dist < 12. {
            a
        } else {
            dynamics::slew(self.accel, a, dt, jerk)
        };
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
        let remaining = target_stop.d - self.position;
        if remaining < -ARRIVAL_WINDOW {
            let legacy_stop =
                !seoul && (self.speed <= 0.02 || remaining < -js::min(120., course.half_train + 20.));
            if self.speed == 0. || legacy_stop {
                self.speed = 0.;
                self.accel = 0.;
                self.ato = false;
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

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::oracle::{Value, check, course};
    use crate::seoul::changeover::Power;
    use crate::seoul::tests::{service, truth};

    fn vehicle(v: &Value) -> Vehicle {
        Vehicle {
            id: v["id"].text().into(),
            line: v["line"].text().into(),
            from: v["from"].num() as usize,
            to: v["to"].some().map(|t| t.num() as usize),
            dir: v["dir"].num(),
            destination_index: v["destinationIndex"].num() as usize,
            updated_at: v["updatedAt"].num(),
            progress: v["progress"].num(),
            segment_seconds: v["segmentSeconds"].num(),
            basis: v["basis"].text().into(),
            stop_indices: v["stopIndices"].nums().into_iter().map(|i| i as usize).collect(),
            ..Default::default()
        }
    }
    /// What `written` in the case file put down.
    pub fn journey(input: &Value) -> (Arc<Course>, Arc<Journey>) {
        let course = course(input);
        let plan = &input["plan"];
        let plan = Journey {
            service: plan["service"].some().map(|s| service(s).into()),
            line: course.line.clone(),
            start: plan["start"].num() as usize,
            dir: plan["dir"].num(),
            stop_indices: plan["stopIndices"].some().map(|v| v.nums().into_iter().map(|i| i as usize).collect()),
            train: plan["train"].some().map(vehicle),
        };
        (course, plan.into())
    }
    pub fn mode(v: &Value) -> Mode {
        if v.text() == "ride" { Mode::Ride } else { Mode::Drive }
    }
    fn reverser(v: &Value) -> Reverser {
        [Reverser::Reverse, Reverser::Neutral, Reverser::Forward][(v.num() + 1.) as usize]
    }
    /// The name of an event, as the web spells it.
    pub fn name(e: EventName) -> String {
        format!("{e:?}").to_lowercase()
    }
    pub fn row(s: &Simulation) -> [f64; 64] {
        let (c, t, b, d) = (s.changeover.as_ref(), s.terminal_signal(), s.brakes.as_ref(), s.derailment);
        let state = |pick: fn(&ChangeoverState) -> bool| c.map_or(-1., |c| truth(pick(c)));
        [
            s.position,
            s.speed,
            s.accel,
            s.notch as f64,
            s.phase as u8 as f64,
            truth(s.mode == Mode::Drive),
            s.stage,
            s.elapsed,
            s.doors,
            s.dwell,
            s.buzzer,
            s.reverser as i32 as f64,
            s.current as f64,
            s.target as f64,
            truth(s.ato),
            truth(s.auto_doors),
            truth(s.auto_braking),
            truth(s.over_limit),
            s.distance_travelled,
            s.last_error,
            truth(s.following),
            s.reference_age,
            s.derail_risk,
            s.velocity(),
            s.line_speed(),
            s.derail_limit(),
            s.remaining(),
            truth(s.stopped()),
            s.score(),
            s.progress(),
            s.braking_distance(),
            s.reference(),
            s.left(),
            s.right(),
            s.service_time(),
            s.departure_time().unwrap_or(-1.),
            s.arrival_time().unwrap_or(-1.),
            truth(s.ato_available()),
            truth(s.traction_ready()),
            truth(s.can_dispatch()),
            truth(s.at_reverse_boundary()),
            s.maximum,
            s.sped,
            truth(s.corrected),
            truth(s.manual),
            s.leg_time,
            s.follow_error,
            truth(s.reference_hold),
            truth(s.towing),
            s.reverse_boundary,
            truth(s.announcer),
            t.map_or(-1., |t| t.limit),
            truth(t.is_some_and(|t| t.braking)),
            truth(t.is_some_and(|t| t.system == Signal::Ats)),
            state(|c| c.power == Power::Dc),
            state(|c| c.signal == Signal::Atc),
            state(|c| c.neutral),
            state(|c| c.traction_blocked),
            c.map_or(-1., |c| c.distance),
            b.map_or(-1., |b| b.regen),
            b.map_or(-1., |b| b.air),
            b.map_or(-1., |b| b.cars[0].mr),
            d.map_or(-1., |d| d.elapsed),
            d.map_or(-1., |d| d.position),
        ]
    }
    pub fn control(sim: &mut Simulation, name: &str, args: &[Value]) {
        match name {
            "setNotch" => sim.set_notch(args[0].num() as i32),
            "useDoor" => sim.use_door(),
            "toggleAutoDoors" => sim.toggle_auto_doors(),
            "operateATO" => sim.operate_ato(),
            "switchMode" => sim.switch_mode(),
            "moveReverser" => _ = sim.move_reverser(args[0].num() > 0.),
            "selectReverser" => _ = sim.select_reverser(reverser(&args[0])),
            "switchPower" => sim.switch_power(),
            "switchSignal" => sim.switch_signal(),
            "toggleRegen" => sim.toggle_regen(),
            "recover" => sim.recover(),
            "driverAssist" => sim.driver_assist = args[0].bool(),
            "followEnabled" => sim.follow_enabled = args[0].bool(),
            "derail" => sim.derail(Cause::Collision, args[1].num() as usize, args[2].num()),
            "observe" => {
                let seen = args[0].some().map(vehicle);
                sim.observe(seen.as_ref(), args[1].num(), args[2].num(), args[3].num());
            }
            "continue" => {
                if sim.current < sim.last {
                    let plan = Journey { start: sim.current_platform().i, train: None, ..(*sim.plan).clone() };
                    let mut next = Simulation::new(sim.course.clone(), plan.into(), mode(&args[0])).unwrap();
                    next.results = std::mem::take(&mut sim.results);
                    next.distance_travelled = sim.distance_travelled;
                    next.elapsed = sim.elapsed;
                    // The web has told its listener already.
                    next.events = std::mem::take(&mut sim.events);
                    next.continue_at_station(sim);
                    *sim = next;
                }
            }
            _ => panic!("{name}"),
        }
    }

    #[test]
    fn same_as_web() {
        check("simulation", |_, input| {
            let (course, plan) = journey(input);
            let mut sim = Simulation::new(course, plan, mode(&input["mode"])).unwrap();
            let (mut rows, mut events, mut notices) = (vec![], vec![], vec![]);
            let mut said = String::new();
            let mut controls = input["controls"].list().iter().peekable();
            let mut act = |sim: &mut Simulation, tick: f64| {
                while let Some(c) = controls.next_if(|c| c[0].num() <= tick) {
                    control(sim, c[1].text(), &c.list()[2..]);
                }
            };
            act(&mut sim, -1.);
            for (tick, dt) in input["dts"].nums().into_iter().enumerate() {
                act(&mut sim, tick as f64);
                sim.step(dt);
                rows.extend(row(&sim));
                events.extend(sim.events.drain(..).map(|(e, at)| Value::List(vec![tick.into(), name(e).into(), at.into()])));
                let now = sim.changeover.as_ref().map_or(String::new(), |c| c.notice.to_string());
                if now != said || tick == 0 {
                    notices.push(Value::List(vec![tick.into(), (&now).into()]));
                    said = now;
                }
            }
            let result = |r: &Arrival| {
                let numbers = [r.time, r.max_speed, r.score].map(Value::from);
                let head = vec![(&r.name).into(), r.error.into(), r.corrected.into()];
                Value::List([head, numbers.to_vec(), vec![r.automatic.into()]].concat())
            };
            let incident = |d: Derailment| {
                let cause = format!("{:?}", d.cause).to_lowercase();
                Value::List(vec![cause.into(), d.speed.into(), d.limit.into(), d.side.into(), d.car.into()])
            };
            Value::object([
                ("calls", sim.calls.clone().into()),
                ("destination", sim.destination().into()),
                ("rows", Value::F64(rows)),
                ("events", Value::List(events)),
                ("results", Value::List(sim.results.iter().map(result).collect())),
                ("notices", Value::List(notices)),
                ("label", notch_label(sim.notch).into()),
                ("derailment", sim.derailment.map(incident).into()),
            ])
        });
    }
}
