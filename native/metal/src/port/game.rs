//! src/game.ts without the page: one trip with its controls, the choice of
//! view and the pause states. The owner passes input and frames in, and
//! takes out what the interface and the sound have to do as `Effect`s.
//!
//! The Tokyo edition's live trains and re-spotting are not ported.
use crate::course::Course;
use crate::drive::wiper::Speed;
use crate::js;
use crate::lines::Journey;
use crate::scene::flight::{FlightKey, FlightMode};
use crate::scene::person::Controls;
use crate::scene::materials::LightMode;
use crate::scene::world::view::{Mode as View, Post};
use crate::seoul::driving_keys::{NotchAction, NotchHold, next_notch};
use crate::seoul::environment::{Preferences, environment_key, environmental_start};
use crate::simulation::saved::{Look, Saved, Unfit};
use crate::simulation::{AtTerminal, EventName, Mode, Overrun, Phase, Reverser, Simulation};
use crate::train::handle_layout::handle_layout;
use std::borrow::Cow;
use std::collections::VecDeque;
use std::sync::Arc;

/// Seconds the doors stay open where a passenger has gone straight to, on a
/// trip without a timetable.
const STAY: f64 = 20.;
/// Presses of a flight which count one by one.
const COUNTED: [FlightKey; 3] = [FlightKey::Up, FlightKey::Forward, FlightKey::Crouch];

/// The world around the train, as far as the controls reach into it.
pub trait Scene {
    /// The last rendered frame. A paused query must not tick the simulation
    /// or refresh the scene. A scene without traffic can leave this out.
    fn paused_trains(&self) -> Option<&crate::scene::world::trains::OtherTrains> {
        None
    }
    fn mode(&self) -> View;
    /// The coach looked at from inside, and whether the passenger sits.
    fn car(&self) -> usize;
    fn sitting(&self) -> bool;
    fn switch_to(&mut self, sim: &Simulation, mode: View);
    fn reset(&mut self, sim: &Simulation);
    fn passenger_choice(&mut self, sim: &Simulation, car: usize, sitting: bool);
    /// Look at the dispatch display. Does nothing without one.
    fn focus_dispatch(&mut self, sim: &Simulation);
    fn move_flight(&mut self, dt: f64, held: Controls);
    /// How many times as fast as usual a person flies.
    fn set_flight(&mut self, _times: f64) {}
    fn move_cab(&mut self, metres: f64);
    fn turn_head(&mut self, left: f64, up: f64);
    fn zoom(&mut self, amount: f64);
    fn walk(&mut self, forward: f64, across: f64);
    /// The viewer is in a saloon with a floor to walk on.
    fn walkable(&self) -> bool {
        false
    }
    /// Walk through the car for `dt` seconds, `forward` and `right` from -1
    /// to 1.
    fn stroll(&mut self, dt: f64, forward: f64, right: f64, _fast: bool) {
        self.walk((0. - forward) * dt * 1.57, right * dt);
    }
    /// The same in the cab. Call it in every frame there.
    fn pace(&mut self, _dt: f64, _forward: f64, _right: f64, _fast: bool) {}
    /// Back onto the seat of the driver.
    fn sit_down(&mut self) {}
    /// The view of the cab as at first. False if that is not the one shown.
    fn sit_anew(&mut self) -> bool {
        false
    }
    /// How the view of the cab is, or was when it was left.
    fn post(&self) -> Post {
        Post::default()
    }
    fn take_post(&mut self, _post: Post) {}
    /// Sit down on a seat nearby or stand up from it. `None` leaves that to
    /// `passenger_choice`, false means there is no empty one.
    fn settle(&mut self) -> Option<bool> {
        None
    }
    /// Where in the car the passenger has walked to, to go on from later.
    fn whereabouts(&self) -> Option<[f64; 2]> {
        None
    }
    fn put(&mut self, _at: [f64; 2]) {}
    /// Set a person down on the platform where the train stands, after
    /// `switch_to` the view of one.
    fn land(&mut self, _sim: &Simulation) {}
    /// The wiper switch, after turning it one position on if `turn`.
    fn wiper(&mut self, _turn: bool) -> Speed {
        Speed::Off
    }
    /// `now` is in ms, `unloading` the seconds since the end of the trip.
    fn render(&mut self, sim: &Simulation, preferences: &Preferences, now: f64, unloading: f64);
    /// Derail the train if it touches another.
    fn check_contact(&mut self, sim: &mut Simulation);
    /// The train has just left the rails. Works out how that goes.
    fn crash(&mut self, sim: &mut Simulation);
    /// Back to the intact train.
    fn restore(&mut self);
    /// The preferences that change the surroundings are others now.
    fn update_settings(&mut self);
}

/// A key by its place on a US keyboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// 'A' to 'Z'
    Letter(u8),
    Digit(u8),
    Numpad(u8),
    Escape,
    Space,
    Up,
    Down,
    Left,
    Right,
    PageUp,
    PageDown,
    Minus,
    Equal,
    Comma,
    Period,
    Slash,
    Semicolon,
    Quote,
    BracketLeft,
    BracketRight,
    Backslash,
    ShiftLeft,
    ShiftRight,
    ControlLeft,
    ControlRight,
    F3,
    Backspace,
    Enter,
}
impl Key {
    /// From a W3C `KeyboardEvent.code`.
    pub fn parse(code: &str) -> Option<Self> {
        let last = || code.as_bytes()[code.len() - 1];
        Some(match code {
            "Escape" => Self::Escape,
            "Space" => Self::Space,
            "ArrowUp" => Self::Up,
            "ArrowDown" => Self::Down,
            "ArrowLeft" => Self::Left,
            "ArrowRight" => Self::Right,
            "PageUp" => Self::PageUp,
            "PageDown" => Self::PageDown,
            "Minus" => Self::Minus,
            "Equal" => Self::Equal,
            "Comma" => Self::Comma,
            "Period" => Self::Period,
            "Slash" => Self::Slash,
            "Semicolon" => Self::Semicolon,
            "Quote" => Self::Quote,
            "BracketLeft" => Self::BracketLeft,
            "BracketRight" => Self::BracketRight,
            "Backslash" => Self::Backslash,
            "ShiftLeft" => Self::ShiftLeft,
            "ShiftRight" => Self::ShiftRight,
            "ControlLeft" => Self::ControlLeft,
            "ControlRight" => Self::ControlRight,
            "F3" => Self::F3,
            "Backspace" => Self::Backspace,
            "Enter" | "NumpadEnter" => Self::Enter,
            _ if code.len() == 4 && code.starts_with("Key") && last().is_ascii_uppercase() => Self::Letter(last()),
            _ if code.len() == 6 && code.starts_with("Digit") && last().is_ascii_digit() => Self::Digit(last() - b'0'),
            _ if code.len() == 7 && code.starts_with("Numpad") && last().is_ascii_digit() => Self::Numpad(last() - b'0'),
            _ => return None,
        })
    }
    /// `flightKey`: what it does in a flight.
    fn flight(self, mode: FlightMode) -> Option<FlightKey> {
        let person = mode.person();
        Some(match self {
            Self::Letter(b'W') => FlightKey::Forward,
            Self::Letter(b'S') => FlightKey::Back,
            Self::Letter(b'A') => FlightKey::Left,
            Self::Letter(b'D') => FlightKey::Right,
            Self::Letter(b'E') => FlightKey::Up,
            Self::Letter(b'Q') => FlightKey::Down,
            Self::Space if person => FlightKey::Up,
            Self::ShiftLeft | Self::ShiftRight => if person { FlightKey::Down } else { FlightKey::Fast },
            Self::ControlLeft | Self::ControlRight if person => FlightKey::Fast,
            _ => return None,
        })
    }
    /// The same place on the number pad, for keyboards without one: held with
    /// Control it walks in the cab.
    fn on_pad(self) -> Option<u8> {
        Some(match self {
            Self::Letter(b'W') => 8,
            Self::Letter(b'S') => 2,
            Self::Letter(b'A') => 4,
            Self::Letter(b'D') => 6,
            Self::Letter(b'E') => 5,
            Self::ShiftLeft | Self::ShiftRight => 0,
            _ => return None,
        })
    }
    /// W pushes the handle and S pulls it: power and brake, or with
    /// `pull_power` the other way round. The keys of the separate handles keep
    /// their meaning. Q above Z brakes already as if it was pushed.
    fn notch(self, pull_power: bool) -> Option<NotchAction> {
        let key = match self {
            Self::Letter(b'W') if pull_power => Self::Letter(b'S'),
            Self::Letter(b'S') if pull_power => Self::Letter(b'W'),
            other => other,
        };
        Some(match key {
            Self::Letter(b'Q') => NotchAction::MasterDown,
            Self::Letter(b'A') => NotchAction::Center,
            Self::Letter(b'Z') => NotchAction::MasterUp,
            Self::Comma => NotchAction::ReleaseBrake,
            Self::Period => NotchAction::ApplyBrake,
            Self::Letter(b'W') => NotchAction::Power,
            Self::Letter(b'S') => NotchAction::Brake,
            _ => return None,
        })
    }
    fn action(self) -> Option<Action> {
        Some(match self {
            Self::Slash | Self::Letter(b'B') => Action::Emergency,
            Self::Space => Action::Door,
            Self::Letter(b'I') => Action::Regen,
            Self::Letter(b'J') => Action::SwitchPower,
            Self::Letter(b'K') => Action::SwitchSignal,
            Self::Letter(b'F') => Action::Ato,
            Self::Letter(b'N') => Action::Coast,
            Self::Letter(b'C') => Action::Swap,
            Self::Letter(b'H') => Action::Hide,
            Self::Letter(b'T') => Action::Speed,
            Self::Letter(b'L') => Action::Line,
            Self::Letter(b'G') => Action::Chart,
            Self::Semicolon => Action::Wiper,
            _ => return None,
        })
    }
}
/// The ways to walk on the number pad.
fn pad_keys(n: u8) -> &'static [FlightKey] {
    use FlightKey::*;
    match n {
        8 => &[Forward],
        2 => &[Back],
        4 => &[Left],
        6 => &[Right],
        7 => &[Forward, Left],
        9 => &[Forward, Right],
        1 => &[Back, Left],
        3 => &[Back, Right],
        0 => &[Fast],
        _ => &[],
    }
}
#[derive(Clone, Copy, Debug)]
pub struct KeyPress {
    pub key: Key,
    pub repeat: bool,
    pub shift: bool,
    pub control: bool,
    /// Command or option.
    pub command: bool,
}

/// What the buttons do, by the names in the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Pause,
    Resume,
    Exit,
    Chart,
    Line,
    RouteClose,
    Restart,
    Turn,
    Settings,
    Help,
    Full,
    Sound,
    Hide,
    PrevCar,
    NextCar,
    Seat,
    Speed,
    Swap,
    Assist,
    Dispatch,
    Ato,
    SwitchPower,
    SwitchSignal,
    Regen,
    Forward,
    DirectionNeutral,
    Reverse,
    DoorAuto,
    Headlight,
    Foglight,
    CabLamp,
    Wiper,
    Coast,
    Emergency,
    Door,
    /// Back to some seconds before the derailment, or on to its end.
    Rewind,
    Skip,
    /// Repeat the order of the control room.
    Answer,
}
impl Action {
    /// From the `data-act` of a button.
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "pause" => Self::Pause,
            "resume" => Self::Resume,
            "exit" => Self::Exit,
            "chart" => Self::Chart,
            "line" => Self::Line,
            "route-close" => Self::RouteClose,
            "restart" => Self::Restart,
            "turn" => Self::Turn,
            "settings" => Self::Settings,
            "help" => Self::Help,
            "full" => Self::Full,
            "sound" => Self::Sound,
            "hide" => Self::Hide,
            "prev-car" => Self::PrevCar,
            "next-car" => Self::NextCar,
            "seat" => Self::Seat,
            "speed" => Self::Speed,
            "swap" => Self::Swap,
            "assist" => Self::Assist,
            "dispatch" => Self::Dispatch,
            "ato" => Self::Ato,
            "switch-power" => Self::SwitchPower,
            "switch-signal" => Self::SwitchSignal,
            "answer" => Self::Answer,
            "regen" => Self::Regen,
            "forward" => Self::Forward,
            "direction-neutral" => Self::DirectionNeutral,
            "reverse" => Self::Reverse,
            "door-auto" => Self::DoorAuto,
            "headlight" => Self::Headlight,
            "foglight" => Self::Foglight,
            "cab-lamp" => Self::CabLamp,
            "wiper" => Self::Wiper,
            "neutral" => Self::Coast,
            "emergency" => Self::Emergency,
            "door" => Self::Door,
            "rewind" => Self::Rewind,
            "skip" => Self::Skip,
            _ => return None,
        })
    }
    /// Still of use after a derailment.
    fn after_derailment(self) -> bool {
        use Action::*;
        matches!(self, Pause | Resume | Restart | Exit | Settings | Sound | Full | Help | Rewind | Skip)
    }
}

/// What the owner does after a call, in this order.
#[derive(Clone, Debug)]
pub enum Effect {
    /// Sound and stop score, with `Simulation::elapsed` at that moment.
    Event(EventName, f64),
    /// Redraw the instruments and buttons.
    Refresh,
    /// Update the continuous sounds.
    Mix,
    View { mode: View, car: usize, sitting: bool },
    /// The view of the dispatch display is on.
    Dispatch,
    /// Riding or driving was chosen.
    Mode,
    Hidden(bool),
    /// Count frames afresh.
    ResetFps,
    Fps,
    /// Cancel a gesture on the touch controller.
    ReleaseTouch,
    /// The handle moved to this notch.
    Haptic(i32),
    Toast(Cow<'static, str>, f64),
    /// `Game::preferences` changed. Store them.
    Save,
    /// The choice of branch lines may have changed.
    Branch,
    /// Show the pause menu, or the results at the end.
    Pause { end: bool },
    Route,
    /// The controls of the replay of a derailment, or none.
    Incident { end: bool },
    /// The sound of the derailment is over, at this time of the simulation.
    Rewind(f64),
    /// Put the menus away.
    Resume,
    /// Show the network map at this distance along the line.
    Chart(f64),
    Restart(Mode, Arc<Journey>),
    /// Keep this moment, or the present one, to go on from it later.
    Keep(Look, Option<Box<Simulation>>),
    /// There is nothing to go on with any more.
    Forget,
    Back,
    Help,
    Settings,
    Full,
    Sound,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Loading,
    On,
    Pause,
    Route,
    Chart,
    Finish,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Grip {
    Key(Key),
    Pointer(u64),
    Lever,
}

/// Own one local copy of a service. Its clock is monotonic and in ms.
pub struct Game {
    pub sim: Simulation,
    pub preferences: Preferences,
    pub stage: Stage,
    /// Simulated seconds per second.
    pub rate: f64,
    pub hidden: bool,
    effects: Vec<Effect>,
    keys: Vec<Key>,
    /// The keys that walk as the number pad does, with their digit there.
    pads: Vec<(Key, u8)>,
    flight_touches: Vec<(u64, Controls)>,
    /// Pressed since the last frame. A quick tap may be over before the next.
    flight_taps: Controls,
    /// How often up, forward and crouch were pressed since the last frame,
    /// and whether that frame held them.
    flight_presses: [u8; 3],
    flight_was: [bool; 3],
    /// The pointer on the direction pad.
    steering: Option<u64>,
    hold: NotchHold<Grip>,
    now: f64,
    /// The frame before, and the last one that refreshed the instruments.
    last: f64,
    last_ui: f64,
    /// Going on since the last frame. `now` is the time of that frame, which
    /// is long ago if the button is the first thing after the app was away.
    fresh: bool,
    unloading: f64,
    /// Earlier moments of the drive, one a second, to go back to.
    past: VecDeque<Simulation>,
    /// Seconds since a derailed train has come to rest.
    pub after: f64,
    settings_key: String,
    time_key: (String, Option<LightMode>),
    /// When this moment was kept last.
    kept: f64,
    /// What a trip that is gone on with looks at first.
    look: Option<Look>,
    /// The view of the cab of a trip that begins anew.
    pub post: Option<Post>,
    /// This trip was gone to from another station, not taken up again.
    moved: bool,
}
fn time_key(p: &Preferences) -> (String, Option<LightMode>) {
    (p.time.clone(), p.light)
}

impl Game {
    /// `wall` is the time of day in ms since 1970.
    pub fn new(
        course: Arc<Course>,
        plan: Arc<Journey>,
        mode: Mode,
        preferences: Preferences,
        wall: f64,
    ) -> Result<Self, AtTerminal> {
        let mut sim = Simulation::new(course, plan, mode)?;
        let booked = sim.plan.service.as_ref().map(|s| s.start);
        sim.environment_start = environmental_start(&preferences, 0., wall, booked);
        sim.driver_assist = preferences.assist;
        sim.set_fall(preferences.falling());
        sim.set_signals(preferences.trains);
        sim.set_radio(preferences.radio, preferences.falling());
        sim.set_incidents(preferences.incidents);
        Ok(Self {
            settings_key: environment_key(&preferences),
            time_key: time_key(&preferences),
            sim,
            preferences,
            stage: Stage::Loading,
            rate: 1.,
            hidden: false,
            effects: vec![],
            keys: vec![],
            pads: vec![],
            flight_touches: vec![],
            flight_taps: Controls::default(),
            flight_presses: [0; 3],
            flight_was: [false; 3],
            steering: None,
            hold: NotchHold::default(),
            now: 0.,
            last: 0.,
            last_ui: 0.,
            fresh: false,
            unloading: 0.,
            past: VecDeque::new(),
            after: 0.,
            kept: 0.,
            look: None,
            post: None,
            moved: false,
        })
    }
    /// Take the place of a trip whose passenger goes straight to the station
    /// where this one begins. `later` is how many seconds later it is here.
    pub fn take_over(&mut self, previous: &Simulation, later: f64, look: Look) {
        self.sim.environment_start = previous.environment_start + (previous.elapsed + later) * 1000.;
        if self.sim.plan.service.is_none() {
            // Time to look about before the doors close.
            self.sim.dwell = STAY;
        }
        if let (Some(rails), Some(old)) = (&mut self.sim.adhesion, &previous.adhesion) {
            rails.fallen = old.fallen;
        }
        // They go by the clock.
        (self.sim.signals, self.sim.radio) = (None, None);
        self.sim.set_signals(self.preferences.trains);
        self.sim.set_radio(self.preferences.radio, self.preferences.falling());
        self.sim.set_incidents(self.preferences.incidents);
        let view = match look.view {
            // A walker, or somebody in the air, comes down on the platform.
            View::Glide => View::Free,
            View::Side | View::Top | View::Scene => View::Passenger,
            view => view,
        };
        (self.look, self.moved) = (Some(Look { view, ..look }), true);
    }
    /// What the player looks at.
    pub fn look(&self, scene: &impl Scene) -> Look {
        let cab = Some(scene.post()).filter(|p| *p != Post::default());
        Look { view: scene.mode(), car: scene.car(), sitting: scene.sitting(), at: scene.whereabouts(), cab }
    }
    /// Begin where the saved trip was cut short, standing still. `clock` tells
    /// which time of day is set, as in the saved trip.
    pub fn resume_from(&mut self, saved: &Saved, clock: &str, wall: f64) -> Result<(), Unfit> {
        self.sim.resume(saved, clock, &self.preferences, wall)?;
        self.sim.set_fall(self.preferences.falling());
        (self.sim.signals, self.sim.radio) = (None, None);
        self.sim.set_signals(self.preferences.trains);
        self.sim.set_radio(self.preferences.radio, self.preferences.falling());
        self.sim.set_incidents(self.preferences.incidents);
        self.look = Some(saved.look);
        Ok(())
    }
    /// The view a trip starts with.
    pub fn first_view(mode: Mode) -> View {
        if mode == Mode::Ride { View::Passenger } else { View::Cab }
    }
    /// Go on from the trip that ended or branched off here.
    pub fn continue_trip(&mut self, previous: &Simulation) {
        self.sim.results = previous.results.clone();
        self.sim.distance_travelled = previous.distance_travelled;
        self.sim.environment_start = previous.environment_start;
        (self.sim.elapsed, self.sim.begun) = (previous.elapsed, previous.elapsed);
        self.sim.continue_at_station(previous);
        // The roofs and the cars are those of the new line.
        if let (Some(rails), Some(old)) = (&mut self.sim.adhesion, &previous.adhesion) {
            rails.fallen = old.fallen;
        }
        self.sim.flats = previous.flats;
        // They were made for a trip that begins now.
        (self.sim.signals, self.sim.radio) = (None, None);
        self.sim.set_signals(self.preferences.trains);
        self.sim.set_radio(self.preferences.radio, self.preferences.falling());
        if let (Some(radio), Some(old)) = (&mut self.sim.radio, &previous.radio) {
            radio.marks = old.marks;
        }
        self.sim.set_incidents(self.preferences.incidents);
    }
    pub fn begin(&mut self, scene: &mut impl Scene, now: f64) {
        self.stage = Stage::On;
        self.last = now;
        self.effects.extend([Effect::ResetFps, Effect::Refresh, Effect::Branch]);
        if let Some(post) = self.look.map_or(self.post, |l| l.cab) {
            scene.take_post(post);
        }
        self.frame(scene, now);
        let Some(look) = self.look else { return self.keep(scene) };
        self.view(scene, look.view);
        if matches!(look.view, View::Passenger | View::Window) {
            scene.passenger_choice(&self.sim, look.car, look.sitting);
            if let Some(at) = look.at {
                scene.put(at);
            }
            self.show_view(scene);
        }
        if self.moved {
            if look.view == View::Free {
                scene.land(&self.sim);
            }
            return self.keep(scene);
        }
        self.pause(scene, false);
        scene.render(&self.sim, &self.preferences, now, 0.);
    }
    /// The app may be gone at any time without a word.
    fn keep(&mut self, scene: &impl Scene) {
        if self.sim.derailment.is_some() || self.sim.phase == Phase::End || matches!(self.stage, Stage::Loading | Stage::Finish) {
            return;
        }
        self.kept = self.last;
        self.effects.push(Effect::Keep(self.look(scene), None));
    }
    /// What to do since the last call.
    pub fn effects(&mut self) -> std::vec::Drain<'_, Effect> {
        self.effects.drain(..)
    }
    /// The map covers the trip.
    pub fn on_map(&self) -> bool {
        self.stage == Stage::Chart
    }

    pub fn frame(&mut self, scene: &mut impl Scene, now: f64) {
        if self.stage == Stage::Loading {
            return;
        }
        self.tick(scene, now);
        let mut dt = js::max(0., (now - self.last) / 1000.);
        self.last = js::max(now, self.last);
        if std::mem::take(&mut self.fresh) && dt > 2. {
            // The time away is not a pause of its own.
            dt = 0.;
        }
        // Keep the platform moving behind the results without changing trip time.
        if self.stage == Stage::Finish
            && self.sim.derailment.is_none()
            && self.preferences.passengers
            && self.unloading < 45.
        {
            self.unloading += js::min(0.2, dt);
            if now - self.last_ui >= 50. {
                scene.render(&self.sim, &self.preferences, now, self.unloading);
                self.last_ui = now;
            }
        }
        // Smoke, beacons and the camera go on behind the report.
        if self.stage == Stage::Finish && self.sim.derailment.is_some() {
            self.after += js::min(0.2, dt);
            if !self.keys.is_empty() {
                self.adjust_view(scene, js::min(0.09, dt), None);
            }
            scene.render(&self.sim, &self.preferences, now, self.after);
            if now - self.last_ui > 40. {
                self.last_ui = now;
                self.effects.push(Effect::Mix);
            }
            return;
        }
        if self.stage != Stage::On {
            return;
        }
        // The integrator already substeps at 60 Hz. Consume the entire visible
        // frame interval, including a loading hitch. A long OS suspension is
        // a real pause, never an unseen drive past a station.
        if dt > 2. {
            return self.auto_pause(scene);
        }
        if !self.keys.is_empty() {
            self.adjust_view(scene, js::min(0.09, dt), None);
        }
        if scene.mode().flight().is_some() {
            self.step_flight(scene, dt);
        } else if scene.mode() == View::Cab {
            let held = self.pad();
            let [forward, right] = [Controls::axis(held.forward, held.back), Controls::axis(held.right, held.left)];
            scene.pace(dt, forward, right, held.fast);
        } else if !self.keys.is_empty() || !self.pads.is_empty() || scene.walkable() && !self.flight_touches.is_empty() {
            let [forward, right] = self.steps(scene);
            self.stroll(scene, dt, forward, right, self.pad().fast);
        }
        let phase = self.sim.phase;
        self.remember();
        self.sim.step(dt * self.rate);
        self.notify(scene);
        if self.sim.phase != phase {
            self.effects.push(Effect::Branch);
        }
        scene.render(&self.sim, &self.preferences, now, 0.);
        if dt > 0. {
            scene.check_contact(&mut self.sim);
            self.notify(scene);
        }
        if now - self.last_ui > 40. || dt == 0. {
            self.last_ui = now;
            self.effects.extend([Effect::Refresh, Effect::Mix]);
        }
        if self.sim.phase == Phase::End {
            self.pause(scene, true);
        } else if now - self.kept >= 5000. {
            self.keep(scene);
        }
    }
    /// Pass on what happened in the simulation.
    fn notify(&mut self, scene: &mut impl Scene) {
        if let Some(what) = self.sim.overrun.take() {
            match what {
                Overrun::Back => self.toast("정차 위치를 지나쳐 잠시 후 후진합니다. 정위치에 멈춘 뒤 문을 엽니다.", 4000.),
                Overrun::Next(i) => {
                    let name = &self.sim.course.stations[i].stop.name;
                    self.toast(format!("후진할 수 없어 이번 역은 통과합니다. 다음 정차역은 {name}입니다."), 4000.);
                }
                Overrun::Hold => self.toast("종착역 정차 위치를 지나쳤습니다. 후진할 수 없어 문을 닫고 대기합니다.", 4000.),
            }
        }
        for i in 0..self.sim.events.len() {
            let (name, at) = self.sim.events[i];
            match name {
                EventName::Derail => {
                    self.rate = 1.;
                    self.clear_input(scene);
                    scene.crash(&mut self.sim);
                    scene.switch_to(&self.sim, View::Exterior);
                    let view = Effect::View { mode: View::Exterior, car: 0, sitting: false };
                    self.effects.extend([view, Effect::Incident { end: false }, Effect::Refresh]);
                    // Do not come back to the wreck.
                    if let Some(to) = self.before(self.sim.elapsed) {
                        let mut to = self.past[to].clone();
                        to.notch = 0;
                        let look = Look { view: View::Cab, car: 0, sitting: false, at: None, cab: self.look(scene).cab };
                        self.effects.push(Effect::Keep(look, Some(to.into())));
                    }
                }
                EventName::Arrival | EventName::Lock | EventName::Miss => {
                    self.hold.release();
                    self.effects.push(Effect::ReleaseTouch);
                }
                _ => (),
            }
            if matches!(name, EventName::Arrival | EventName::Depart) {
                self.kept = f64::NEG_INFINITY;
            }
            self.effects.push(Effect::Event(name, at));
        }
        self.sim.events.clear();
    }

    fn remember(&mut self) {
        let s = &self.sim;
        let driven = s.mode == Mode::Drive && s.derailment.is_none() && matches!(s.phase, Phase::Driving | Phase::Closed);
        if !driven || self.past.back().is_some_and(|last| s.elapsed - last.elapsed < 1.) {
            return;
        }
        if self.past.len() == 16 {
            self.past.pop_front();
        }
        self.past.push_back(s.clone());
    }
    /// Where in `past` to go back to from a derailment that began then.
    fn before(&self, began: f64) -> Option<usize> {
        // Early enough to brake, and before the warning if there was one.
        let to = self.past.iter().rposition(|p| began - p.elapsed >= 9. && p.derail_risk < 0.05).unwrap_or(0);
        (to < self.past.len()).then_some(to)
    }
    /// Take the controls again some seconds before the derailment.
    fn rewind(&mut self, scene: &mut impl Scene) {
        let Some(at) = self.sim.derailment.map(|d| d.began) else { return };
        self.past.truncate(self.before(at).map_or(0, |to| to + 1));
        let Some(to) = self.past.pop_back() else {
            // Nothing to go back to so soon after the departure.
            return self.effects.push(Effect::Restart(self.sim.mode, self.sim.plan.clone()));
        };
        // The settings may have changed since the derailment.
        let start = self.sim.environment_start;
        self.sim = to;
        self.sim.announce_again();
        if self.sim.environment_start != start && self.sim.plan.service.is_none() {
            // The intercity trains go by this clock.
            self.sim.signals = None;
        }
        (self.sim.environment_start, self.sim.driver_assist) = (start, self.preferences.assist);
        self.sim.set_fall(self.preferences.falling());
        self.sim.set_signals(self.preferences.trains);
        self.sim.set_radio(self.preferences.radio, self.preferences.falling());
        self.sim.set_incidents(self.preferences.incidents);
        self.sim.notch = 0;
        (self.after, self.rate) = (0., 1.);
        scene.restore();
        self.effects.extend([Effect::Rewind(self.sim.elapsed), Effect::Resume]);
        self.stage = Stage::On;
        (self.last, self.fresh) = (self.now, true);
        self.view(scene, View::Cab);
        self.effects.extend([Effect::Incident { end: false }, Effect::ResetFps, Effect::Refresh]);
        self.toast("탈선 전으로 돌아왔습니다. 속도를 줄이세요.", 2600.);
    }
    fn skip(&mut self, scene: &mut impl Scene) {
        if let Some(incident) = self.sim.derailment.filter(|_| self.stage == Stage::On) {
            self.sim.step(incident.duration);
            self.notify(scene);
        }
    }

    fn clear_input(&mut self, scene: &mut impl Scene) {
        self.keys.clear();
        self.pads.clear();
        self.hold.release();
        self.effects.push(Effect::ReleaseTouch);
        self.flight_touches.clear();
        self.flight_taps = Controls::default();
        self.flight_presses = [0; 3];
    }
    /// The keys held to look around, walk or fly.
    pub fn held_keys(&self) -> &[Key] {
        &self.keys
    }
    fn held(&self, key: Key) -> f64 {
        if self.keys.contains(&key) { 1. } else { 0. }
    }
    fn stroll(&mut self, scene: &mut impl Scene, dt: f64, forward: f64, right: f64, fast: bool) {
        let before = (scene.mode(), scene.car());
        scene.stroll(dt, forward, right, fast);
        // Through to the next car, or out onto a platform.
        if (scene.mode(), scene.car()) != before {
            if !scene.walkable() {
                // Outside the arrows turn the head. Whoever still holds one
                // walked by it.
                self.keys.retain(|k| !matches!(k, Key::Up | Key::Down));
            }
            self.show_view(scene);
        }
    }
    /// Which way the passenger walks: forward and to the right.
    fn steps(&self, scene: &impl Scene) -> [f64; 2] {
        let n = |letter| self.held(Key::Letter(letter));
        let (mut forward, mut right) = (n(b'W') - n(b'S'), n(b'D') - n(b'A'));
        if self.strolls_by_arrows(scene) {
            forward += self.held(Key::Up) - self.held(Key::Down);
        }
        let held = self.flight_touches.iter().fold(self.pad(), |a, t| a.and(t.1));
        let axis = |a: bool, b: bool| f64::from(u8::from(a)) - f64::from(u8::from(b));
        forward += axis(held.forward, held.back);
        right += axis(held.right, held.left);
        [forward.clamp(-1., 1.), right.clamp(-1., 1.)]
    }
    /// The letters drive the train, so somebody in the saloon walks with the
    /// arrows then.
    fn strolls_by_arrows(&self, scene: &impl Scene) -> bool {
        self.sim.mode == Mode::Drive && scene.walkable()
    }
    /// What the number pad holds.
    fn pad(&self) -> Controls {
        self.pads.iter().flat_map(|p| pad_keys(p.1)).fold(Controls::default(), |all, key| all.and((*key).into()))
    }
    fn flight_controls(&self, scene: &impl Scene) -> Controls {
        let held = self.keys.iter().filter_map(|k| flight_key(scene, *k)).map(Controls::from);
        held.chain(self.flight_touches.iter().map(|t| t.1)).fold(self.flight_taps.and(self.pad()), Controls::and)
    }
    /// People take off and land by themselves, which changes the view.
    fn move_flight(&mut self, scene: &mut impl Scene, dt: f64, held: Controls) {
        let mode = scene.mode();
        scene.set_flight(self.preferences.flight);
        scene.move_flight(dt, held);
        if scene.mode() != mode {
            self.effects.push(Effect::View { mode: scene.mode(), car: scene.car(), sitting: false });
        }
    }
    /// The keys of a frame. Pressed twice before a slow frame counts as twice.
    fn step_flight(&mut self, scene: &mut impl Scene, dt: f64) {
        let mut left = dt;
        let slice = dt * 0.01;
        for (key, counted) in COUNTED.into_iter().enumerate() {
            let presses = self.flight_presses[key].min(3);
            for i in 0..presses {
                if i > 0 || self.flight_was[key] {
                    let without = self.flight_controls(scene).without(counted);
                    self.move_flight(scene, slice, without);
                    left -= slice;
                }
                if i + 1 < presses {
                    let held = self.flight_controls(scene);
                    self.move_flight(scene, slice, held);
                    left -= slice;
                }
            }
        }
        let held = self.flight_controls(scene);
        self.move_flight(scene, left, held);
        // A frame without time moves nobody. The tap waits for the next.
        if dt > 0. {
            let held = self.flight_controls(scene);
            self.flight_was = [held.up, held.forward, held.crouch];
            self.flight_taps = Controls::default();
            self.flight_presses = [0; 3];
        }
    }
    fn press_flight_key(&mut self, key: FlightKey) {
        self.flight_taps.press(key);
        if let Some(n) = COUNTED.into_iter().position(|k| k == key) {
            self.flight_presses[n] = self.flight_presses[n].saturating_add(1);
        }
    }
    /// Turn the head, lean and zoom by the keys held, or by one of them.
    fn adjust_view(&self, scene: &mut impl Scene, dt: f64, only: Option<Key>) {
        let held = |k: Key| only.map_or_else(|| self.held(k), |only| if only == k { 1. } else { 0. });
        let x = held(Key::Left) - held(Key::Right);
        let y = if self.strolls_by_arrows(scene) { 0. } else { held(Key::Up) - held(Key::Down) };
        if x != 0. || y != 0. {
            scene.turn_head(x * 0.91 * dt, y * 0.68 * dt);
        }
        let z = held(Key::PageDown) - held(Key::PageUp);
        if z != 0. {
            scene.move_cab(z * 0.49 * dt);
        }
        let wheel = held(Key::Minus) - held(Key::Equal);
        if wheel != 0. {
            scene.zoom(wheel * 1010. * dt);
        }
    }

    /// Set the time, which the held controller repeats by. Call this before
    /// passing in any input.
    pub fn tick(&mut self, scene: &mut impl Scene, now: f64) {
        self.now = now;
        if let Some(action) = self.hold.due(now) {
            self.step_handle(scene, action);
        }
    }
    fn grip(&mut self, scene: &mut impl Scene, grip: Grip, action: NotchAction) {
        if let Some(action) = self.hold.press(grip, action, self.now) {
            self.step_handle(scene, action);
        }
    }
    /// Hold the touch lever until `release_lever`.
    pub fn press_lever(&mut self, scene: &mut impl Scene, action: NotchAction) {
        self.grip(scene, Grip::Lever, action);
    }
    pub fn release_lever(&mut self) {
        self.hold.release_key(&Grip::Lever);
    }
    /// Hold one of the two large buttons until `pointer_up`.
    pub fn press_notch(&mut self, scene: &mut impl Scene, pointer: u64, action: NotchAction) {
        if self.stage == Stage::On {
            self.grip(scene, Grip::Pointer(pointer), action);
        }
    }
    pub fn step_handle(&mut self, scene: &mut impl Scene, action: NotchAction) {
        let s = &self.sim;
        if self.stage != Stage::On || s.derailment.is_some() || s.mode != Mode::Drive {
            return;
        }
        let line = &s.course.line;
        let from = if s.ato { 0 } else { s.notch };
        let n = next_notch(from, action, handle_layout(&line.code, Some(&line.train.number)));
        if !s.traction_ready() && matches!(action, NotchAction::Power | NotchAction::MasterUp) {
            self.hold.release();
        }
        self.set_handle(scene, n);
    }
    pub fn set_handle(&mut self, scene: &mut impl Scene, mut n: i32) {
        let s = &mut self.sim;
        if self.stage != Stage::On || s.derailment.is_some() || s.mode != Mode::Drive {
            return;
        }
        let before = s.notch;
        // A lever dragged past N stops there while traction is interlocked.
        if n > 0 && before < 0 && !s.traction_ready() {
            n = 0;
        }
        if n != before || s.ato {
            s.set_notch(n);
            self.notify(scene);
        }
        if self.sim.notch != before {
            self.effects.push(Effect::Haptic(self.sim.notch));
        }
        self.effects.push(Effect::Refresh);
    }
    fn toast(&mut self, text: impl Into<Cow<'static, str>>, duration: f64) {
        self.effects.push(Effect::Toast(text.into(), duration));
    }
    /// After an attempt to turn the reverser.
    fn turned(&mut self, done: bool, wanted: Option<Reverser>) {
        if done {
            self.effects.push(Effect::Refresh);
        } else if wanted != Some(self.sim.reverser) {
            self.toast("정차 후 자동운전을 해제하고 노치를 N이나 제동에 놓으세요.", 1700.);
        }
    }
    fn select_direction(&mut self, next: Reverser) {
        let done = self.sim.select_reverser(next);
        self.turned(done, Some(next));
    }
    fn move_direction(&mut self, forward: bool) {
        self.hold.release();
        let done = self.sim.move_reverser(forward);
        self.turned(done, Some(if forward { Reverser::Forward } else { Reverser::Reverse }));
    }
    /// The buttons of the views work while the trip is paused, too.
    pub fn choose_view(&mut self, scene: &mut impl Scene, mode: View) {
        if self.stage != Stage::Finish {
            self.pick_view(scene, mode);
        }
    }
    /// The view of the cab chosen again is as at first.
    fn pick_view(&mut self, scene: &mut impl Scene, mode: View) {
        if mode == View::Cab && scene.sit_anew() {
            self.show_view(scene);
            return self.clear_input(scene);
        }
        self.view(scene, mode);
    }
    fn view(&mut self, scene: &mut impl Scene, mode: View) {
        scene.switch_to(&self.sim, mode);
        self.effects.push(Effect::View { mode, car: scene.car(), sitting: false });
        self.clear_input(scene);
        self.effects.push(Effect::Mix);
    }
    fn show_view(&mut self, scene: &impl Scene) {
        self.effects.push(Effect::View { mode: scene.mode(), car: scene.car(), sitting: scene.sitting() });
    }
    fn swap(&mut self, scene: &mut impl Scene) {
        let previous = self.sim.mode;
        self.sim.switch_mode();
        self.notify(scene);
        if previous == self.sim.mode {
            return self.toast("후진 중에는 정차 후 승객 모드로 전환하세요.", 1700.);
        }
        self.effects.push(Effect::Mode);
        self.view(scene, Self::first_view(self.sim.mode));
        self.effects.push(Effect::Refresh);
    }

    pub fn act(&mut self, scene: &mut impl Scene, action: Action) {
        if self.stage == Stage::Loading {
            return;
        }
        self.hold.release();
        if self.sim.derailment.is_some() && !action.after_derailment() {
            return;
        }
        let s = &mut self.sim;
        match action {
            Action::Pause | Action::Resume => return self.toggle_pause(scene),
            Action::Exit => return self.effects.extend([Effect::Forget, Effect::Back]),
            Action::Chart => {
                if self.stage == Stage::On {
                    let at = s.course.chainage(s.position);
                    self.stage = Stage::Chart;
                    self.clear_input(scene);
                    self.effects.push(Effect::Mix);
                    self.keep(scene);
                    self.effects.push(Effect::Chart(at));
                }
                return;
            }
            Action::Line => {
                self.stage = Stage::Route;
                self.clear_input(scene);
                self.effects.extend([Effect::Route, Effect::Mix]);
                return self.keep(scene);
            }
            Action::RouteClose => return self.resume(),
            Action::Restart => return self.effects.push(Effect::Restart(s.mode, s.plan.clone())),
            Action::Turn => {
                let back = Journey {
                    service: None,
                    line: s.plan.line.clone(),
                    start: s.course.stations[s.last].i,
                    dir: -s.plan.dir,
                    stop_indices: None,
                    train: None,
                };
                return self.effects.push(Effect::Restart(s.mode, back.into()));
            }
            Action::Settings => return self.effects.push(Effect::Settings),
            Action::Help => return self.effects.push(Effect::Help),
            Action::Full => return self.effects.push(Effect::Full),
            Action::Sound => return self.effects.push(Effect::Sound),
            Action::Rewind => return self.rewind(scene),
            Action::Skip => return self.skip(scene),
            _ => (),
        }
        if self.stage != Stage::On {
            return;
        }
        match action {
            Action::Hide => self.toggle_hud(),
            Action::PrevCar | Action::NextCar | Action::Seat => {
                let car = match action {
                    Action::PrevCar => scene.car().saturating_sub(1),
                    Action::NextCar => scene.car() + 1,
                    _ => scene.car(),
                };
                if action == Action::Seat
                    && let Some(done) = scene.settle()
                {
                    if !done {
                        self.toast("가까운 빈자리가 없습니다.", 1200.);
                    }
                    self.show_view(scene);
                    return self.effects.push(Effect::Refresh);
                }
                let sitting = scene.sitting() != (action == Action::Seat);
                scene.passenger_choice(s, car, sitting);
                self.show_view(scene);
            }
            Action::Speed => {
                self.rate = [2., 4., 1.][self.rate as usize / 2];
                self.effects.push(Effect::Refresh);
            }
            Action::Swap => self.swap(scene),
            Action::Assist => {
                let on = !self.preferences.assist;
                self.preferences.assist = on;
                s.driver_assist = on;
                self.effects.push(Effect::Save);
                self.toast(if on { "제동 보조 켜짐" } else { "제동 보조 꺼짐" }, 1800.);
            }
            Action::Dispatch => {
                if !matches!(s.plan.line.code.as_bytes(), [b'K', b'2'..=b'8', ..]) {
                    return;
                }
                self.view(scene, View::Cab);
                scene.focus_dispatch(&self.sim);
                self.effects.push(Effect::Dispatch);
            }
            Action::Ato => s.operate_ato(),
            Action::SwitchPower => s.switch_power(),
            Action::SwitchSignal => s.switch_signal(),
            Action::Regen => s.toggle_regen(),
            Action::Answer => {
                if !s.answer_radio() {
                    return;
                }
            }
            Action::Forward => return self.select_direction(Reverser::Forward),
            Action::DirectionNeutral => return self.select_direction(Reverser::Neutral),
            Action::Reverse => return self.select_direction(Reverser::Reverse),
            Action::DoorAuto => s.toggle_auto_doors(),
            Action::Headlight => {
                s.headlight = !s.headlight;
                let text = if s.headlight { "전조등 켜짐" } else { "전조등 꺼짐" };
                self.toast(text, 1200.);
            }
            Action::Foglight => {
                s.foglight = !s.foglight;
                let text = if s.foglight { "안개등 켜짐" } else { "안개등 꺼짐" };
                self.toast(text, 1200.);
            }
            Action::CabLamp => {
                let on = !s.cab_lamp();
                s.cab_switch = Some(on);
                self.toast(if on { "운전실 실내등 켜짐" } else { "운전실 실내등 꺼짐" }, 1200.);
            }
            Action::Wiper => {
                let speed = scene.wiper(true);
                self.toast(format!("와이퍼 {}", speed.name()), 1200.);
            }
            Action::Coast => s.set_notch(0),
            Action::Emergency => s.set_notch(-9),
            Action::Door => {
                if s.mode == Mode::Ride {
                    return;
                }
                s.use_door();
            }
            _ => (),
        }
        self.notify(scene);
        self.effects.push(Effect::Refresh);
        if action == Action::Door {
            self.effects.push(Effect::Branch);
        }
    }

    pub fn key(&mut self, scene: &mut impl Scene, press: KeyPress) {
        let KeyPress { key, repeat, shift, control, command } = press;
        if self.stage == Stage::Loading {
            return;
        }
        if matches!(key, Key::Escape | Key::Letter(b'P')) {
            if !repeat {
                self.toggle_pause(scene);
            }
            return;
        }
        if self.sim.derailment.is_some() {
            return self.watch(scene, press);
        }
        let flight = flight_key(scene, key);
        let pad = match key {
            Key::Numpad(n) => Some(n),
            _ if control && scene.mode() == View::Cab => key.on_pad(),
            _ => None,
        };
        if self.stage != Stage::On || command || control && pad.is_none() && !sprinting(scene, flight) {
            return;
        }
        if let Some(n) = pad {
            if control && shift && !repeat {
                self.press_pad(scene, Key::ShiftLeft, 0, false);
            }
            return self.press_pad(scene, key, n, repeat);
        }
        if let Some(flight) = flight {
            if repeat {
                self.flight_taps.press(flight);
            } else {
                self.press_flight_key(flight);
            }
        }
        let flying = flight.is_some();
        let walking = self.sim.mode == Mode::Ride && matches!(key, Key::Letter(b'W' | b'S' | b'A' | b'D'));
        if flying || walking {
            return self.hold_key(key);
        }
        let drive = self.sim.mode == Mode::Drive;
        if !repeat && drive {
            let control = match key {
                Key::BracketLeft => Some(Action::Forward),
                Key::Backslash => Some(Action::DirectionNeutral),
                Key::BracketRight => Some(Action::Reverse),
                Key::Letter(b'X') => Some(Action::DoorAuto),
                _ => None,
            };
            if let Some(control) = control {
                return self.act(scene, control);
            }
        }
        match key {
            Key::Letter(b'Y') => {
                if !repeat {
                    self.toggle_mouse();
                }
                return;
            }
            Key::F3 if shift => {
                if !repeat {
                    self.preferences.debug = !self.preferences.debug;
                    self.effects.push(Effect::Save);
                }
                return;
            }
            Key::F3 => {
                if !repeat {
                    self.preferences.fps = !self.preferences.fps;
                    self.effects.extend([Effect::Save, Effect::Fps]);
                }
                return;
            }
            Key::Enter if !repeat => return self.act(scene, Action::Answer),
            Key::Letter(b'U') if !repeat && shift => return self.act(scene, Action::CabLamp),
            Key::Letter(b'U') if !repeat => return self.act(scene, Action::Headlight),
            Key::Letter(b'O') if !repeat => return self.act(scene, Action::Foglight),
            Key::Up | Key::Down if repeat => return,
            Key::Up | Key::Down if !shift && drive && !scene.walkable() => return self.move_direction(key == Key::Up),
            Key::Letter(b'E') if scene.walkable() && !repeat => return self.act(scene, Action::Seat),
            Key::Up
            | Key::Down
            | Key::Left
            | Key::Right
            | Key::PageUp
            | Key::PageDown
            | Key::Minus
            | Key::Equal => {
                if !repeat && !self.keys.contains(&key) {
                    self.keys.push(key);
                    self.adjust_view(scene, 0.055, Some(key));
                }
                return;
            }
            _ if repeat => return,
            _ => (),
        }
        if let Some(action) = key.notch(self.preferences.pull_power) {
            return self.grip(scene, Grip::Key(key), action);
        }
        if let Some(action) = key.action() {
            return self.act(scene, action);
        }
        let view = match key {
            Key::Digit(1) => return self.act(scene, Action::Emergency),
            Key::Digit(7) => return self.act(scene, Action::Dispatch),
            // 2 to 6 and 8, 9, 0 are the views in their order.
            Key::Digit(n) => return self.pick_view(scene, VIEWS[[7, 0, 0, 1, 2, 3, 4, 0, 5, 6][n as usize]]),
            Key::Letter(b'V') => {
                let at = VIEWS.iter().position(|v| *v == scene.mode()).unwrap();
                VIEWS[(at + 1) % VIEWS.len()]
            }
            Key::Letter(b'R') => {
                self.clear_input(scene);
                scene.reset(&self.sim);
                return self.show_view(scene);
            }
            _ => return,
        };
        self.view(scene, view);
    }
    /// After a derailment the keys only move the camera.
    fn watch(&mut self, scene: &mut impl Scene, KeyPress { key, repeat, control, command, .. }: KeyPress) {
        let flight = flight_key(scene, key);
        if command || control && !sprinting(scene, flight) || !matches!(self.stage, Stage::On | Stage::Finish) {
            return;
        }
        if key == Key::Backspace && !repeat {
            return self.rewind(scene);
        }
        if let Key::Numpad(n) = key {
            return self.press_pad(scene, key, n, repeat);
        }
        if key == Key::Letter(b'Y') && !repeat {
            return self.toggle_mouse();
        }
        let turns = matches!(key, Key::Left | Key::Right | Key::Up | Key::Down | Key::Minus | Key::Equal);
        if turns || flight.is_some() {
            return self.hold_key(key);
        }
        if repeat || self.stage != Stage::On {
            return;
        }
        use View::*;
        let view = match key {
            Key::Enter => return self.skip(scene),
            Key::Digit(n) => [Glide, Side, Cab, Passenger, Window, Exterior, Front, Top, Drone, Free][n as usize],
            Key::Letter(b'V') => {
                let at = INCIDENT_VIEWS.iter().position(|v| *v == scene.mode());
                INCIDENT_VIEWS[at.map_or(0, |i| i + 1) % INCIDENT_VIEWS.len()]
            }
            Key::Letter(b'R') => {
                self.clear_input(scene);
                return scene.reset(&self.sim);
            }
            _ => return,
        };
        self.view(scene, view);
    }
    /// The number pad only walks: in the cab, through the train, and as
    /// somebody on foot or in the air.
    fn press_pad(&mut self, scene: &mut impl Scene, key: Key, n: u8, repeat: bool) {
        if n == 5 {
            if !repeat && scene.mode() == View::Cab {
                self.pads.clear();
                scene.sit_down();
            }
            return;
        }
        if repeat {
            return;
        }
        if scene.mode().flight().is_some() {
            for way in pad_keys(n) {
                self.press_flight_key(*way);
            }
        }
        self.pads.retain(|p| p.0 != key);
        self.pads.push((key, n));
    }
    fn toggle_mouse(&mut self) {
        let on = !self.preferences.mouse_look;
        self.preferences.mouse_look = on;
        self.effects.push(Effect::Save);
        self.toast(if on { "마우스로 둘러보기 켜짐" } else { "마우스로 둘러보기 꺼짐" }, 1200.);
    }
    fn hold_key(&mut self, key: Key) {
        if !self.keys.contains(&key) {
            self.keys.push(key);
        }
    }
    pub fn key_up(&mut self, key: Key) {
        self.keys.retain(|k| *k != key);
        let shift = |k: Key| matches!(k, Key::ShiftLeft | Key::ShiftRight);
        self.pads.retain(|p| p.0 != key && !(shift(p.0) && shift(key)));
        self.hold.release_key(&Grip::Key(key));
    }
    /// The window is no longer the one in use.
    pub fn blur(&mut self, scene: &mut impl Scene) {
        self.clear_input(scene);
    }

    /// Hold a button of the flight controls until `pointer_up`.
    pub fn press_flight(&mut self, scene: &impl Scene, pointer: u64, key: FlightKey) {
        if self.stage == Stage::On && (scene.mode().flight().is_some() || scene.walkable()) {
            self.flight_touches.retain(|t| t.0 != pointer);
            self.flight_touches.push((pointer, key.into()));
            self.press_flight_key(key);
            use FlightKey::*;
            if scene.mode() != View::Drone && matches!(key, Forward | Back | Left | Right) {
                self.steering = Some(pointer);
            } else if self.steering == Some(pointer) {
                self.steering = None;
            }
        }
    }
    /// A thumb resting on the pad steers by sliding: past the edge of the
    /// middle column it adds a sideways step, so forward turns into a
    /// diagonal. `left` and `back` are the buttons, as left, top, right and
    /// bottom.
    pub fn steer_flight(&mut self, pointer: u64, x: f64, y: f64, left: [f64; 4], back: [f64; 4]) {
        if self.steering != Some(pointer) {
            return;
        }
        let Some(touch) = self.flight_touches.iter_mut().find(|t| t.0 == pointer) else { return };
        let side = if x < back[0] {
            Some(FlightKey::Left)
        } else if x > back[2] {
            Some(FlightKey::Right)
        } else {
            None
        };
        touch.1 = side.map(Controls::from).unwrap_or_default();
        if y < left[1] {
            touch.1.forward = true;
        } else if y > left[3] || back[1] == left[1] && side.is_none() {
            // A short screen has back in the same row as left and right.
            touch.1.back = true;
        }
    }
    /// The same button used without a pointer.
    pub fn click_flight(&mut self, scene: &mut impl Scene, key: FlightKey) {
        if self.stage == Stage::On && scene.walkable() {
            let held = Controls::from(key);
            let axis = |a: bool, b: bool| f64::from(u8::from(a)) - f64::from(u8::from(b));
            return self.stroll(scene, 0.16, axis(held.forward, held.back), axis(held.right, held.left), false);
        }
        if self.stage == Stage::On && scene.mode().flight().is_some() {
            self.move_flight(scene, 0.16, key.into());
        }
    }
    pub fn reset_flight(&mut self, scene: &mut impl Scene) {
        if self.stage == Stage::On && scene.mode().flight().is_some() {
            scene.reset(&self.sim);
        }
    }
    /// Released, cancelled or lost.
    pub fn pointer_up(&mut self, pointer: u64) {
        self.flight_touches.retain(|t| t.0 != pointer);
        self.hold.release_key(&Grip::Pointer(pointer));
    }

    fn toggle_hud(&mut self) {
        self.hidden = !self.hidden;
        self.effects.push(Effect::Hidden(self.hidden));
    }
    fn pause(&mut self, scene: &mut impl Scene, end: bool) {
        if self.hidden {
            self.toggle_hud();
        }
        self.stage = if end { Stage::Finish } else { Stage::Pause };
        if end && self.sim.derailment.is_some() {
            self.after = 0.;
            scene.switch_to(&self.sim, View::Scene);
        }
        self.clear_input(scene);
        self.effects.extend([Effect::Mix, Effect::Incident { end }, Effect::Pause { end }]);
        if end {
            self.effects.push(Effect::Branch);
        }
        if end && self.sim.derailment.is_none() {
            self.effects.push(Effect::Forget);
        } else {
            self.keep(scene);
        }
    }
    pub fn auto_pause(&mut self, scene: &mut impl Scene) {
        if self.stage == Stage::On {
            self.pause(scene, false);
        }
    }
    fn toggle_pause(&mut self, scene: &mut impl Scene) {
        match self.stage {
            Stage::On => self.pause(scene, false),
            Stage::Pause | Stage::Route => self.resume(),
            _ => (),
        }
    }
    fn resume(&mut self) {
        self.stage = Stage::On;
        (self.last, self.fresh) = (self.now, true);
        self.effects.extend([Effect::Resume, Effect::ResetFps, Effect::Mix]);
    }
    /// Back from the network map.
    pub fn from_map(&mut self) {
        if self.on_map() {
            self.resume();
        }
    }
    /// The settings were changed, possibly in the menu before this trip.
    pub fn apply_settings(&mut self, scene: &mut impl Scene, preferences: Preferences, wall: f64) {
        self.preferences = preferences;
        let key = environment_key(&self.preferences);
        if self.settings_key != key {
            self.settings_key = key;
            let time = time_key(&self.preferences);
            if self.time_key != time {
                self.time_key = time;
                let booked = self.sim.plan.service.as_ref().map(|s| s.start);
                self.sim.environment_start = environmental_start(&self.preferences, self.sim.elapsed, wall, booked);
                if booked.is_none() {
                    // The intercity trains go by this clock.
                    self.sim.signals = None;
                }
            }
            scene.update_settings();
            if self.stage != Stage::Loading {
                scene.render(&self.sim, &self.preferences, self.now, 0.);
            }
        }
        self.effects.push(Effect::ResetFps);
        self.sim.driver_assist = self.preferences.assist;
        self.sim.set_fall(self.preferences.falling());
        self.sim.set_signals(self.preferences.trains);
        self.sim.set_radio(self.preferences.radio, self.preferences.falling());
        self.sim.set_incidents(self.preferences.incidents);
        if matches!(self.stage, Stage::Pause | Stage::Finish) {
            self.effects.push(Effect::Pause { end: self.stage == Stage::Finish });
        }
        self.effects.push(Effect::Mix);
        self.keep(scene);
    }
}

/// In the order of the buttons and of the V key.
pub const VIEWS: [View; 8] = [
    View::Cab,
    View::Passenger,
    View::Window,
    View::Exterior,
    View::Front,
    View::Drone,
    View::Free,
    View::Glide,
];

/// Where a derailment can be watched from, in the order of the buttons.
pub const INCIDENT_VIEWS: [View; 7] = [View::Exterior, View::Side, View::Top, View::Cab, View::Passenger, View::Drone, View::Free];

/// What a key does in the flight of this moment, if there is one.
fn flight_key(scene: &impl Scene, key: Key) -> Option<FlightKey> {
    scene.mode().flight().and_then(|mode| key.flight(mode))
}
/// Control runs. It goes with the other keys of a person.
fn sprinting(scene: &impl Scene, flight: Option<FlightKey>) -> bool {
    flight.is_some() && scene.mode() != View::Drone
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_drone_keeps_its_own_keys_and_a_person_has_jump_crouch_and_run() {
        assert_eq!(Key::ShiftLeft.flight(FlightMode::Drone), Some(FlightKey::Fast));
        assert_eq!(Key::Space.flight(FlightMode::Drone), None);
        for mode in [FlightMode::Free, FlightMode::Glide] {
            assert_eq!(Key::Space.flight(mode), Some(FlightKey::Up));
            assert_eq!(Key::ShiftRight.flight(mode), Some(FlightKey::Down));
            assert_eq!(Key::ControlLeft.flight(mode), Some(FlightKey::Fast));
            assert_eq!(Key::Letter(b'R').flight(mode), None);
        }
    }

}
