//! The application without its window: the interface on one side, the trip
//! on the other. The owner passes input, time and the scene in, draws the
//! pictures it gets back and carries out the [`Order`]s.
//!
//! The scene of a trip takes a while to make. The owner does that on
//! another thread after [`Order::Open`] and answers with [`Session::opened`]
//! or [`Session::failed`].
pub mod convert;
pub mod names;
pub mod readings;
mod train_map;
#[cfg(test)]
mod tests;

use seoul_port::{
    course::Course,
    drive::asking::Ask,
    game::{Effect, Game, Key, KeyPress, Scene, Stage},
    lines::{Journey, Network, point_at},
    scene::world::view::Mode as Camera,
    seoul::{
        branches::Branch,
        calendar::service_clock,
        driving_keys::NotchAction,
        environment::{Preferences, Weather},
        service::{self, Runs},
    },
    session::{Pick, Railway, Station},
    simulation::{
        EventName, Mode, Simulation,
        saved::{self, Look, Saved, Unfit, when},
    },
};
use seoul_ui::{
    act::Act,
    core::Patch,
    desk::{Layer, Window},
    edit,
    interface::{Event, Interface, Request, View},
    prefs::Prefs,
    report::{self, Facts, Kind},
    sheet::{diagram::Run, stations::called},
    start::{self, catalog},
    touch::{
        self,
        trip::{self, Glide},
    },
    trains::{Booking, Day},
};
use std::{collections::HashMap, path::Path, sync::Arc};

/// What the owner has to do, in this order.
#[derive(Clone)]
pub enum Order {
    /// Make the scene of a trip. An older scene is of no use any more.
    /// `saved` is where a trip that was cut short begins.
    Open { ticket: u64, course: Arc<Course>, plan: Arc<Journey>, view: Camera, saved: Option<Box<Simulation>> },
    /// The trip is over: forget its scene.
    Close,
    /// `Event` and `Mix`, for the sound.
    Sound(Effect),
    /// Store the settings.
    Save(String),
    /// Store the trip to go on with, or that there is none any more.
    Keep(Option<String>),
    /// The lever of a touch screen has moved to this notch.
    Haptic(i32),
    Fullscreen,
    Browse(&'static str),
    /// Tell of a problem or a difference. The owner knows the device and the
    /// sound.
    Report(Kind, Facts),
    /// Let the user choose a file, a PNG picture or a preset, and answer with
    /// `Session::chosen`.
    Choose { picture: bool },
    /// Let the user keep this file or hand it on.
    Export { name: String, bytes: Arc<[u8]> },
}
/// The pointer of a mouse.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Pointer {
    #[default]
    Shown,
    /// Not seen. A button of the mouse which is down turns the view.
    Hidden,
    /// Not seen and kept in the window. The mouse turns the view.
    Held,
}
const SOURCES: &str = "licenses/seoul.md";
const PRIVACY: &str = "https://github.com/2p31-1/seoul-subway-simulator/blob/main/PRIVACY.md";
const MAP_SOURCE: &str = "https://www.openstreetmap.org/copyright";
/// How a key is held.
#[derive(Clone, Copy, Debug, Default)]
pub struct Held {
    pub repeat: bool,
    pub shift: bool,
    pub control: bool,
    /// Command or option.
    pub command: bool,
    /// Command, which is for the system and the browser.
    pub system: bool,
}
/// The mouse button, for the repetition of a held control.
const POINTER: u64 = 1;
/// Points of the wheel for one step of the speed to fly at: a notch of a
/// mouse.
const WHEEL: f64 = 40.;

/// A trip and what is shown of it.
struct Ride {
    game: Game,
    history: train_map::History,
    pick: Pick,
    journey: trip::Journey,
    /// What `journey` was read from.
    plan: Arc<seoul_port::lines::Journey>,
    trip: trip::Trip,
    show: trip::Scene,
    /// Time of the timetable at the start, in ms since 1970.
    clock: f64,
    /// Elapsed time of the last arrival.
    scored: Option<f64>,
    branches: Vec<Branch>,
    /// The station to which it goes straight, for the loading screen.
    to: Option<String>,
}
impl Ride {
    fn new(game: Game, pick: Pick, wall: f64) -> Self {
        let sim = &game.sim;
        let clock = sim.plan.service.as_ref().map_or(wall, |s| (s.start - 32400.) * 1000.);
        let view = Game::first_view(sim.mode);
        let show = trip::Scene {
            view: convert::shown(view),
            dispatch: false,
            car: 0,
            seated: false,
            glide: Glide::default(),
            pace: 0.,
            rate: 1,
            muted: false,
            fps: None,
            debug: Vec::new(),
            // An app always fills its window there, and the web page of an
            // iPhone offers no such button either.
            fullscreen: !cfg!(target_os = "ios"),
            turns: false,
            lefty: false,
            pull_power: false,
            hidden: false,
            times: true,
            score: false,
            moves: false,
            branches: Vec::new(),
            caption: String::new(),
            wiper: trip::Wiper::default(),
        };
        let mut history = train_map::History::default();
        history.observe(sim);
        Self { journey: readings::journey(sim), plan: sim.plan.clone(), trip: readings::trip(sim, clock), show, clock, scored: None, branches: Vec::new(), to: None, pick, game, history }
    }
    fn read(&mut self) {
        let sim = &self.game.sim;
        self.history.observe(sim);
        // A train of the circle has a new number and new times on each lap.
        if !Arc::ptr_eq(&self.plan, &sim.plan) {
            (self.plan, self.journey) = (sim.plan.clone(), readings::journey(sim));
        }
        self.trip = readings::trip(sim, self.clock);
    }
    fn layer(&self) -> Option<Layer> {
        match self.game.stage {
            Stage::Pause => Some(Layer::Pause),
            Stage::Finish if self.game.sim.derailment.is_some() => Some(Layer::Incident),
            Stage::Finish => Some(Layer::Finish),
            Stage::Route => Some(Layer::Stops),
            Stage::Loading | Stage::On | Stage::Chart => None,
        }
    }
}
/// Counts finished frames in real time.
#[derive(Default)]
struct Meter {
    start: Option<f64>,
    frames: u32,
    text: Option<String>,
}
impl Meter {
    fn reset(&mut self, on: bool) {
        *self = Self { text: on.then(|| "— FPS".into()), ..Self::default() };
    }
    /// `between` counts the pictures made between the drawn ones, if any are.
    fn frame(&mut self, now: f64, between: &mut Option<u32>) {
        if self.text.is_none() {
            return;
        }
        let Some(start) = self.start else {
            self.start = Some(now);
            *between = between.map(|_| 0);
            return;
        };
        self.frames += 1;
        if now - start >= 1000. {
            let rate = |count: u32| (f64::from(count) * 1000. / (now - start)).round();
            self.text = Some(match between {
                Some(made) => format!("{} + 보간 {} FPS", rate(self.frames), rate(std::mem::take(made))),
                None => format!("{} FPS", rate(self.frames)),
            });
            (self.start, self.frames) = (Some(now), 0);
        }
    }
}

/// Timetables of a route and a kind of day.
struct Timetable {
    runs: Runs,
    shown: Arc<Vec<Run>>,
}
pub struct Session {
    pub ui: Interface,
    railway: Railway,
    timetables: HashMap<(String, bool), Timetable>,
    /// The trip whose scene is being made.
    next: Option<(u64, Box<Ride>)>,
    ride: Option<Box<Ride>>,
    ticket: u64,
    /// The trip that was cut short, or would be now.
    saved: Option<Saved>,
    /// The start screen has to tell of it.
    news: bool,
    meter: Meter,
    /// Names and marks of the operators.
    shelf: names::Shelf,
    /// Measured by the app for the debug mode, one reading per line.
    pub debug: Vec<String>,
    /// Pictures shown between the drawn ones since the counter was last read.
    /// None while none are made.
    pub between: Option<u32>,
    /// Milliseconds since 1970.
    wall: f64,
    now: f64,
    /// Turned by the wheel since the last step of the speed, and when.
    wheeled: f64,
    turned: f64,
    orders: Vec<Order>,
}

impl Session {
    /// `data` is the folder with data/ and art/. `prefs` is what was stored
    /// by `Order::Save`.
    pub fn new(data: &Path, prefs: &str, window: Window) -> Result<Self, String> {
        seoul_port::seoul::city::set_source_dir(data);
        let railway = Railway::open()?;
        let ground = std::fs::read(data.join("data/seoul-map.json")).map_err(|e| format!("data/seoul-map.json: {e}"))?;
        let ground: Vec<Vec<Vec<[f64; 2]>>> = serde_json::from_slice(&ground).map_err(|e| format!("data/seoul-map.json: {e}"))?;
        let catalog = convert::catalog(&railway.network);
        let mut ui = Interface::new(catalog, &ground, data.join("art/seoul"), Prefs::read(prefs), window);
        ui.falling = convert::falling;
        Ok(Self {
            ui,
            railway,
            timetables: HashMap::new(),
            next: None,
            ride: None,
            ticket: 0,
            saved: None,
            news: false,
            meter: Meter::default(),
            shelf: names::Shelf::default(),
            debug: Vec::new(),
            between: None,
            wall: 0.,
            now: 0.,
            wheeled: 0.,
            turned: 0.,
            orders: Vec::new(),
        })
    }
    /// What was stored by `Order::Keep`. Text that cannot be used is thrown
    /// away.
    pub fn remember(&mut self, text: &str) {
        self.saved = Saved::read(text, &self.railway.network);
        self.news = true;
        if self.saved.is_none() {
            self.orders.push(Order::Keep(None));
        }
    }
    fn forget(&mut self) {
        (self.saved, self.news) = (None, true);
        self.orders.push(Order::Keep(None));
    }
    fn keep(&mut self, look: Look, sim: Option<&Simulation>) {
        let Some(ride) = &self.ride else { return };
        let clock = clock(&self.ui.prefs);
        let post = look.cab.unwrap_or_default();
        let vehicle = vehicle(&ride.game.sim);
        self.saved = Saved::new(sim.unwrap_or(&ride.game.sim), &ride.pick, look, &clock, self.wall);
        self.orders.push(Order::Keep(self.saved.as_ref().map(Saved::write)));
        let cab = Some(convert::cab(vehicle, post)).filter(|c| c.used());
        if self.ui.prefs.cab != cab {
            self.ui.prefs.cab = cab;
            self.orders.push(Order::Save(self.ui.prefs.write()));
        }
    }
    /// Go on with the trip that was cut short.
    fn go_on(&mut self) {
        let Some(saved) = self.saved.clone() else { return };
        if self.take_up(&saved).is_err() {
            self.forget();
            self.ui.toast("저장한 운행을 이어 갈 수 없습니다.", 3100.);
        }
    }
    fn take_up(&mut self, saved: &Saved) -> Result<(), Unfit> {
        let runs = match saved.timetable() {
            Some((key, day)) => Some(self.table(key, day != 0.).map_err(|_| Unfit)?.runs.clone()),
            None => None,
        };
        let pick = saved.pick(runs)?;
        let preferences = convert::preferences(&self.ui.prefs);
        let mut game = self.railway.depart(&pick, saved.mode(), preferences, self.wall, None).map_err(|_| Unfit)?;
        game.resume_from(saved, &clock(&self.ui.prefs), self.wall)?;
        self.ui.lead(&pick.vehicle);
        self.select(&pick.key, pick.index, pick.dir);
        if let Some(train) = &pick.booking {
            self.book(train);
        }
        let sim = game.sim.clone();
        self.open(game, pick, Some(sim.into()));
        Ok(())
    }
    pub fn game(&self) -> Option<&Game> {
        self.ride.as_ref().map(|r| &r.game)
    }
    /// Names of the buttons that lead to another route.
    pub fn branches(&self) -> &[String] {
        self.ride.as_ref().map_or(&[], |r| &r.show.branches)
    }
    /// The trip is what the window shows.
    pub fn riding(&self) -> bool {
        self.ride.as_ref().is_some_and(|r| !r.game.on_map()) && self.next.is_none()
    }
    /// What becomes of the pointer of a mouse. `called`: the key is held
    /// which brings it out for the buttons of the screen.
    pub fn pointer(&self, called: bool) -> Pointer {
        let Some(ride) = self.ride.as_ref().filter(|_| self.riding() && !called) else { return Pointer::Shown };
        let list = self.ui.takes_keys() || self.ui.talking().is_some() || self.ui.fingers().is_some_and(|h| h.sheet().is_some());
        if ride.game.stage != Stage::On || list {
            return Pointer::Shown;
        }
        // The dispatch screen is looked at from a fixed place.
        if self.ui.prefs.mouse_look && !ride.show.dispatch { Pointer::Held } else { Pointer::Hidden }
    }
    /// Since the last call.
    pub fn orders(&mut self) -> Vec<Order> {
        std::mem::take(&mut self.orders)
    }

    /// Change the trip from outside, for a picture of a given moment.
    pub fn set_up<S: Scene, T>(&mut self, scene: &mut S, change: impl FnOnce(&mut Game, &mut S) -> T) -> Option<T> {
        let out = change(&mut self.ride.as_mut()?.game, scene);
        self.effects(Some(scene));
        let ride = self.ride.as_mut()?;
        ride.read();
        self.ui.toast("", 0.);
        Some(out)
    }
    /// Set out without the start screen.
    pub fn set_out(&mut self, pick: Pick, mode: Mode) {
        self.select(&pick.key, pick.index, pick.dir);
        if let Some(train) = &pick.booking {
            self.book(train);
        }
        self.depart(pick, mode, None);
    }
    /// Show a train as the one that was chosen in the timetable.
    fn book(&mut self, train: &service::Booking) {
        let (pick, holiday) = (self.ui.pick(), train.day != 0.);
        let Ok(day) = self.day(pick, holiday) else { return };
        let key = (self.ui.catalog().routes[pick.route].code.clone(), holiday);
        if let Some(run) = self.timetables[&key].runs.iter().position(|r| *r == train.run) {
            self.ui.book(Booking { day, holiday, run, at: train.at });
        }
    }
    /// The start screen and the map during the trip show the same route.
    fn select(&mut self, key: &str, stop: usize, dir: f64) {
        if let Some(route) = self.ui.catalog().find(key) {
            let pick = self.ui.catalog().choose(route, Some(stop), if dir > 0. { 1 } else { -1 });
            self.ui.choose(pick, false);
        }
    }
    pub fn network(&self) -> &Arc<Network> {
        &self.railway.network
    }
    /// The settings as the trip and the scene read them.
    pub fn preferences(&self) -> Preferences {
        convert::preferences(&self.ui.prefs)
    }

    // The scene.

    /// What the loading screen says about the scene in the making.
    pub fn progress(&mut self, ticket: u64, note: &str) {
        if let Some((_, ride)) = self.next.as_ref().filter(|n| n.0 == ticket) {
            self.ui.loading(&title(ride), note);
        }
    }
    /// The scene is complete. Returns whether it is still wanted.
    pub fn opened(&mut self, ticket: u64, scene: &mut impl Scene, now: f64) -> bool {
        if self.next.as_ref().is_none_or(|n| n.0 != ticket) {
            return false;
        }
        let (_, mut ride) = self.next.take().unwrap();
        self.now = now;
        ride.game.begin(scene, now);
        self.ride = Some(ride);
        self.ui.trip();
        self.effects(Some(scene));
        self.warn_of_wet_rails();
        true
    }
    /// Only once, before the first drive in rain or snow.
    fn warn_of_wet_rails(&mut self) {
        // Rubber tyres hold on wet tracks.
        let drives = self.ride.as_ref().is_some_and(|r| r.game.sim.mode == Mode::Drive && r.game.sim.adhesion.is_some());
        let prefs = &mut self.ui.prefs;
        if !drives || prefs.wet_told || !prefs.falls() {
            return;
        }
        prefs.wet_told = true;
        let what = if prefs.weather == "snow" { "눈" } else { "비" };
        self.orders.push(Order::Save(prefs.write()));
        self.ui.toast(&format!("{what} 때문에 지상 구간의 레일이 미끄럽습니다. 평소보다 일찍, 약하게 제동하세요."), 7000.);
    }
    pub fn failed(&mut self, ticket: u64) {
        if self.next.as_ref().is_some_and(|n| n.0 == ticket) {
            self.back();
            self.ui.toast("3D 장면을 불러오지 못했습니다. 앱을 완전히 닫았다가 다시 열어 주세요.", 6000.);
        }
    }
    fn depart(&mut self, pick: Pick, mode: Mode, previous: Option<&Simulation>) {
        let preferences = convert::preferences(&self.ui.prefs);
        let Ok(mut game) = self.railway.depart(&pick, mode, preferences, self.wall, previous) else {
            self.ui.toast("이 역에서는 출발할 수 없습니다.", 3100.);
            return;
        };
        let at = vehicle(&game.sim);
        game.post = self.ui.prefs.cab.as_ref().filter(|c| c.vehicle == at).map(convert::post);
        self.open(game, pick, None);
    }
    /// The stations a passenger can go straight to, in the order of travel.
    /// Empty while driving.
    pub fn stations(&self) -> Vec<Station> {
        self.ride.as_ref().map_or(vec![], |r| self.railway.stations(&r.pick, &r.game.sim))
    }
    /// Go straight to the station with this `Station::index`. A walker comes
    /// down on its platform, a passenger is in the train that stands there.
    pub fn go_to<S: Scene>(&mut self, scene: &S, index: usize) {
        let Some(ride) = &self.ride else { return };
        let (look, preferences) = (ride.game.look(scene), convert::preferences(&self.ui.prefs));
        let Some((pick, game)) = self.railway.go_to(&ride.pick, &ride.game.sim, index, look, preferences, self.wall) else {
            self.ui.toast("이 역으로 이동할 수 없습니다.", 3100.);
            return;
        };
        self.travel(game, pick);
    }
    fn travel(&mut self, game: Game, pick: Pick) {
        self.select(&pick.key, pick.index, pick.dir);
        if let Some(train) = &pick.booking {
            self.book(train);
        }
        let to = game.sim.course.stations[game.sim.current].stop.name.clone();
        self.open(game, pick, None);
        if let Some((_, ride)) = &mut self.next {
            ride.to = Some(to);
            self.ui.loading(&title(ride), "전동차 준비 중");
        }
    }
    /// The train that has come round the loop at Eungam goes back to Sinnae.
    fn come_round<S: Scene>(&mut self, scene: &S) {
        let Some(ride) = self.ride.as_ref().filter(|r| r.game.stage == Stage::Finish) else { return };
        let (look, preferences) = (ride.game.look(scene), convert::preferences(&self.ui.prefs));
        if let Some((pick, game)) = self.railway.onward(&ride.pick, &ride.game.sim, look, preferences, self.wall) {
            self.travel(game, pick);
        }
    }
    fn open(&mut self, game: Game, pick: Pick, saved: Option<Box<Simulation>>) {
        self.ticket += 1;
        self.drawn_with_names();
        self.ride = None;
        let ride = Box::new(Ride::new(game, pick, self.wall));
        let sim = &ride.game.sim;
        let view = Game::first_view(sim.mode);
        self.orders.push(Order::Open { ticket: self.ticket, course: sim.course.clone(), plan: sim.plan.clone(), view, saved });
        self.ui.loading(&title(&ride), "전동차 준비 중");
        self.next = Some((self.ticket, ride));
    }
    fn back(&mut self) {
        (self.next, self.ride, self.news) = (None, None, true);
        self.orders.push(Order::Close);
        self.ui.start(None);
    }

    // Input.

    /// Returns whether the interface used the event. Otherwise it belongs to
    /// the camera.
    pub fn event<S: Scene>(&mut self, scene: Option<&mut S>, event: Event) -> bool {
        let mut scene = scene;
        if let (Some(ride), Some(scene)) = (&mut self.ride, scene.as_deref_mut()) {
            ride.game.tick(scene, self.now);
            if event == Event::Blur {
                ride.game.blur(scene);
            }
        }
        let used = self.ui.event(event);
        self.carry_out(scene);
        used
    }
    /// A key went down or up. Text goes to `event`. Returns whether the
    /// interface or the trip took the key.
    pub fn key<S: Scene>(&mut self, scene: Option<&mut S>, press: KeyPress, down: bool) -> bool {
        let KeyPress { key, control, command, .. } = press;
        let command = command || control;
        let mut scene = scene;
        if !down {
            if let Some(ride) = &mut self.ride {
                ride.game.key_up(key);
            }
            return false;
        }
        // Commands leave the ring as it is.
        if !command {
            self.ui.key_used();
        }
        if self.ui.takes_keys() || self.next.is_some() {
            return false;
        }
        if key == Key::Letter(b'M') && !command {
            self.ui.sound();
            self.carry_out(scene);
            return true;
        }
        let on = self.ride.as_ref().filter(|r| !command && r.game.stage == Stage::On);
        if let Some(talk) = on.and_then(|r| r.trip.talk.clone()) {
            let open = self.ui.talking();
            match (key, open) {
                (Key::Quote, _) => {
                    if !press.repeat {
                        self.ui.talk();
                    }
                    return true;
                }
                (Key::Escape, Some(_)) => {
                    self.ui.talk();
                    return true;
                }
                (Key::Digit(n), Some(reports)) => {
                    let topic = talk.page(reports).nth(usize::from(n).wrapping_sub(1)).filter(|_| !talk.busy && !press.repeat);
                    if n == 0 && talk.turns(reports) {
                        self.ui.turn_talk();
                    } else if let Some(topic) = topic {
                        self.ui.talk();
                        self.tap(scene, Act::Topic(topic.id));
                    }
                    return true;
                }
                _ => (),
            }
        }
        let Some(ride) = &mut self.ride else { return false };
        if ride.game.on_map() {
            let back = matches!(key, Key::Letter(b'G') | Key::Escape);
            if back {
                self.resume(scene);
            }
            return back;
        }
        if let Some(scene) = scene.as_deref_mut() {
            ride.game.tick(scene, self.now);
            ride.game.key(scene, press);
        }
        self.effects(scene);
        true
    }
    /// A key for the interface, such as an arrow or the return key. Returns
    /// whether it was one.
    pub fn edit<S: Scene>(&mut self, scene: Option<&mut S>, key: edit::Key) -> bool {
        // While a trip is shown, also under a menu, the other keys are its
        // controls. The space bar is for the doors.
        let moves = matches!(key, edit::Key::Tab | edit::Key::BackTab | edit::Key::Enter);
        let pages = self.ui.pages() && matches!(key, edit::Key::PageUp | edit::Key::PageDown | edit::Key::Home | edit::Key::End);
        (self.ui.takes_keys() || moves || pages || !self.riding()) && self.event(scene, Event::Key(key))
    }
    /// A key by its W3C code, as the page takes it: the interface first,
    /// then the trip. Text goes to `event`.
    pub fn press<S: Scene>(&mut self, mut scene: Option<&mut S>, code: &str, down: bool, how: Held) -> bool {
        let Held { repeat, shift, control, command: other, system } = how;
        let command = control || other;
        let sheet = self.ui.takes_keys();
        if down
            && (sheet || !command)
            && let Some(key) = edit::Key::parse(code, shift)
            // A held key presses a button once.
            && (sheet || !repeat || !matches!(key, edit::Key::Enter | edit::Key::Space))
            && self.edit(scene.as_deref_mut(), key)
        {
            return true;
        }
        if down && sheet {
            if !command {
                self.ui.key_used();
            }
            return false;
        }
        // The sound heeds no other keys.
        let sound = code == "KeyM";
        let (control, command) = (control && !sound, other && (system || !sound));
        // These two only have a meaning after a derailment, and Enter also
        // while the control room waits for an answer.
        let fallen = self.game().is_some_and(|g| g.sim.derailment.is_some());
        let called = self.game().is_some_and(|g| g.sim.radio.as_ref().is_some_and(|r| r.open().is_some()));
        let key = Key::parse(code).filter(|key| fallen || called && *key == Key::Enter || !matches!(key, Key::Enter | Key::Backspace));
        key.is_some_and(|key| self.key(scene, KeyPress { key, repeat, shift, control, command }, down))
    }
    /// The window is hidden.
    pub fn hide<S: Scene>(&mut self, mut scene: Option<&mut S>) {
        self.shelf.save(f64::INFINITY);
        if let (Some(ride), Some(scene)) = (&mut self.ride, scene.as_deref_mut()) {
            ride.game.auto_pause(scene);
        }
        self.effects(scene);
    }
    /// Press a control by its number in `Interface::elements`.
    pub fn activate<S: Scene>(&mut self, scene: Option<&mut S>, id: u32) -> bool {
        let used = self.ui.activate(id);
        self.carry_out(scene);
        used
    }
    fn resume<S: Scene>(&mut self, scene: Option<&mut S>) {
        if let Some(ride) = self.ride.as_mut().filter(|r| r.game.on_map()) {
            ride.game.from_map();
            self.ui.trip();
        }
        self.effects(scene);
    }

    /// Do what the buttons ask for.
    fn carry_out<S: Scene>(&mut self, mut scene: Option<&mut S>) {
        loop {
            let requests = std::mem::take(&mut self.ui.requests);
            if requests.is_empty() {
                return;
            }
            for request in requests {
                self.request(scene.as_deref_mut(), request);
                self.effects(scene.as_deref_mut());
            }
        }
    }
    /// Change the settings as the dialog does, also during a trip.
    pub fn set<S: Scene>(&mut self, scene: Option<&mut S>, prefs: Prefs) {
        self.ui.prefs = prefs;
        self.request(scene, Request::Prefs);
    }
    fn request<S: Scene>(&mut self, scene: Option<&mut S>, request: Request) {
        #[cfg(test)]
        tests::opening::observe(&request);
        match request {
            Request::Depart { ride, pick, car, booking } => {
                let pick = self.picked(pick, car, booking.as_ref());
                self.depart(pick, if ride { Mode::Ride } else { Mode::Drive }, None);
            }
            Request::Return => self.resume(scene),
            Request::GoOn => self.go_on(),
            Request::Forget => {
                self.forget();
                self.ui.toast("저장한 운행을 지웠습니다.", 3100.);
            }
            Request::CancelLoading => self.back(),
            Request::GoTo(i) => {
                if let Some(scene) = scene {
                    self.go_to(&*scene, i);
                }
            }
            Request::Trains { pick, holiday } => {
                let day = self.day(pick, holiday).map_err(|e| eprintln!("시간표: {e}")).ok();
                self.ui.timetable(pick, holiday, day);
            }
            Request::StartTime => self.orders.push(Order::Save(self.ui.prefs.write())),
            Request::Prefs => {
                self.orders.push(Order::Save(self.ui.prefs.write()));
                if let (Some(ride), Some(scene)) = (&mut self.ride, scene) {
                    ride.game.apply_settings(scene, convert::preferences(&self.ui.prefs), self.wall);
                    self.ui.renew_menu();
                }
            }
            Request::Fullscreen => self.orders.push(Order::Fullscreen),
            Request::Sources => self.orders.push(Order::Browse(SOURCES)),
            Request::Privacy => self.orders.push(Order::Browse(PRIVACY)),
            Request::Report(kind) => self.orders.push(Order::Report(kind, self.facts())),
            Request::Names(ask) => self.ask(scene, ask),
            Request::MapCredit => self.orders.push(Order::Browse(MAP_SOURCE)),
            Request::Press(Act::Fly(m)) => {
                if let (Some(ride), Some(scene)) = (&mut self.ride, scene) {
                    ride.game.press_flight(scene, POINTER, convert::flight(m));
                }
            }
            Request::Press(act) => {
                let held = match act {
                    Act::Brake => NotchAction::Brake,
                    Act::Power => NotchAction::Power,
                    _ => return,
                };
                if let (Some(ride), Some(scene)) = (&mut self.ride, scene) {
                    ride.game.press_notch(scene, POINTER, held);
                }
            }
            Request::Release(_) => {
                if let Some(ride) = &mut self.ride {
                    ride.game.pointer_up(POINTER);
                }
            }
            Request::Tap(act) => self.tap(scene, act),
            Request::Touch(command) => self.touch(scene, command),
        }
    }
    fn tap<S: Scene>(&mut self, scene: Option<&mut S>, act: Act) {
        let Some(ride) = &mut self.ride else { return };
        if let Act::Branch(i) = act {
            if let Some(to) = ride.branches.get(usize::from(i)).cloned() {
                let old = self.ride.take().unwrap();
                self.select(&to.key, to.index, to.dir);
                self.depart(old.pick.branch(&to), old.game.sim.mode, Some(&old.game.sim));
            }
            return;
        }
        let Some(scene) = scene else { return };
        match act {
            Act::TrainMap => {
                if ride.game.stage == Stage::Pause && !self.ui.takes_keys() {
                    let snapshot = train_map::snapshot(ride, &self.railway, self.ui.catalog(), &*scene);
                    self.ui.train_map(snapshot);
                }
            }
            Act::Pace(faster) => self.pace(faster),
            Act::Hold(upright) => {
                // The owner turns the screen by the settings.
                self.ui.prefs.hold(upright);
                self.orders.push(Order::Save(self.ui.prefs.write()));
                if !self.ui.ask_to_turn() {
                    self.ui.toast(if upright { "화면 방향: 세로 고정" } else { "화면 방향: 가로 고정" }, 1700.);
                }
            }
            Act::Tell(kind) => self.orders.push(Order::Report(kind, self.facts())),
            Act::Stations => self.offer(None),
            Act::Halt(i) => self.offer(Some(i.into())),
            Act::Talk => self.ui.talk(),
            Act::TopicPage => self.ui.turn_talk(),
            Act::Topic(id) => {
                // On a small screen the sheet has closed already.
                if self.ui.talking().is_some() {
                    self.ui.talk();
                }
                // What cannot be asked any more is ignored.
                if let Some(&topic) = Ask::ALL.get(usize::from(id)) {
                    ride.game.sim.ask(topic);
                }
            }
            Act::View(v) => ride.game.choose_view(scene, convert::view(v)),
            Act::ResetCamera => ride.game.reset_flight(scene),
            _ => {
                if let Some(action) = convert::action(act) {
                    ride.game.act(scene, action);
                }
            }
        }
    }
    /// Let the passenger choose a station of the line.
    fn offer(&mut self, to: Option<usize>) {
        let stations = self.stations();
        let Some(ride) = self.ride.as_ref().filter(|_| !stations.is_empty()) else { return };
        let journey = &ride.journey;
        let code = |i: usize| journey.stations.iter().find(|s| s.i as usize == i).map_or(String::new(), |s| s.code.clone());
        let places = stations.into_iter().map(|s| convert::place(code(s.index), s)).collect();
        let (about, color) = (format!("{} · {}", journey.line.name, journey.bound()), journey.line.color.clone());
        self.ui.stations(places, about, color, to);
    }
    /// Fly one step faster or slower.
    fn pace(&mut self, faster: bool) {
        let Some(ride) = &mut self.ride else { return };
        if self.ui.prefs.pace(faster) {
            ride.game.preferences.flight = convert::preferences(&self.ui.prefs).flight;
            self.orders.push(Order::Save(self.ui.prefs.write()));
        }
    }
    /// The wheel over the scene, in points, positive downwards. In the air it
    /// sets the speed. Returns whether it was that.
    pub fn wheel(&mut self, by: f64) -> bool {
        if !self.riding() || !self.ride.as_ref().is_some_and(|r| r.show.view == trip::View::Glide && r.game.stage == Stage::On) {
            self.wheeled = 0.;
            return false;
        }
        // Another way begins anew, and so does the next turn after a while.
        if self.wheeled * by < 0. || self.now - self.turned > 400. {
            self.wheeled = 0.;
        }
        self.turned = self.now;
        self.wheeled += by;
        while self.wheeled.abs() >= WHEEL {
            let faster = self.wheeled < 0.;
            self.wheeled -= WHEEL.copysign(self.wheeled);
            self.pace(faster);
        }
        true
    }
    fn touch<S: Scene>(&mut self, scene: Option<&mut S>, command: touch::Command) {
        use touch::Command;
        let way = |w| if w == touch::Way::Power { NotchAction::Power } else { NotchAction::Brake };
        if let Command::Tap(part) = command {
            match convert::part(part) {
                Some(act) => self.tap(scene, act),
                None if part == touch::Part::ResetCamera => {
                    if let (Some(ride), Some(scene)) = (&mut self.ride, scene) {
                        ride.game.reset_flight(scene);
                    }
                }
                None => (),
            }
            return;
        }
        let (Some(ride), Some(scene)) = (&mut self.ride, scene) else { return };
        let game = &mut ride.game;
        match command {
            Command::Notch(n) => game.set_handle(scene, n),
            Command::Hold(w) => game.press_lever(scene, way(w)),
            Command::Step(w) => game.step_handle(scene, way(w)),
            Command::Release => game.release_lever(),
            Command::EmergencyHint => {
                let pull = if self.ui.prefs.pull_power { "미세요" } else { "당기세요" };
                self.ui.toast(&format!("비상제동은 길게 누르거나 B8에서 한 번 더 {pull}."), 1700.);
            }
            Command::Fly(m, down) => {
                // Every direction is a finger of its own.
                let finger = 100 + m as u64;
                if down { game.press_flight(scene, finger, convert::flight(m)) } else { game.pointer_up(finger) }
            }
            Command::Steer { key, x, y, left, back } => {
                let wide = |edges: [f32; 4]| edges.map(f64::from);
                game.steer_flight(100 + key as u64, x.into(), y.into(), wide(left), wide(back));
            }
            Command::Tap(_) => (),
        }
    }

    /// Where the player is, for the report of a problem.
    pub fn facts(&self) -> Facts {
        let (words, prefs) = (report::words(), &self.ui.prefs);
        let sound = if prefs.muted { words.muted.clone() } else { format!("{} {}%", words.volume, (prefs.volume * 100.).round()) };
        if let Some(ride) = &self.ride {
            let sim = &ride.game.sim;
            let [from, to] = saved::between(sim);
            let (line, bound, station) = (sim.course.line.name.clone(), saved::bound(sim), saved::place(&from, &to));
            // Without the seconds.
            let mut time = touch::reading::clock(touch::reading::now(&ride.journey, &ride.trip));
            time.truncate(5);
            return Facts { line, bound, station, view: words.view(ride.show.view).into(), time, sound, ..Facts::default() };
        }
        let (catalog, pick) = (self.ui.catalog(), self.ui.pick());
        let route = &catalog.routes[pick.route];
        Facts { line: route.name.clone(), bound: catalog.way(pick, pick.way).name, station: route.stops[pick.stop].name.clone(), sound, ..Facts::default() }
    }
    fn picked(&self, pick: catalog::Pick, car: &str, booking: Option<&Booking>) -> Pick {
        let key = self.ui.catalog().routes[pick.route].code.clone();
        let booking = booking.and_then(|b| {
            let runs = self.timetables.get(&(key.clone(), b.holiday))?.runs.clone();
            let day = if b.holiday { 1. } else { 0. };
            Some(service::Booking { run: runs.get(b.run)?.clone(), day, at: b.at, runs })
        });
        Pick { key, index: pick.stop, dir: pick.way.into(), booking, vehicle: car.into() }
    }
    fn table(&mut self, code: &str, holiday: bool) -> Result<&Timetable, String> {
        let key = (code.to_owned(), holiday);
        if !self.timetables.contains_key(&key) {
            let runs = self.railway.runs(code, if holiday { 1. } else { 0. })?;
            let shown = Arc::new(runs.iter().map(|r| convert::run(r)).collect());
            self.timetables.insert(key.clone(), Timetable { runs, shown });
        }
        Ok(&self.timetables[&key])
    }
    /// Trains which stop at a station.
    fn day(&mut self, pick: catalog::Pick, holiday: bool) -> Result<Arc<Day>, String> {
        let code = self.ui.catalog().routes[pick.route].code.clone();
        let day = if holiday { 1. } else { 0. };
        let table = self.table(&code, holiday)?;
        let places: HashMap<_, _> = table.runs.iter().enumerate().map(|(i, r)| (Arc::as_ptr(r), i)).collect();
        let departures = service::departures(&table.runs, &code, pick.stop, pick.way.into(), day);
        let departures = departures.iter().map(|b| (places[&Arc::as_ptr(&b.run)], b.at)).collect();
        Ok(Arc::new(Day { runs: table.shown.clone(), departures }))
    }

    /// What the station says without a voice, or nothing.
    pub fn caption(&mut self, text: &str) {
        if let Some(ride) = self.ride.as_mut().filter(|r| r.show.caption != text) {
            ride.show.caption = text.into();
        }
    }

    // Frames.

    /// Move the trip on and draw what has changed. `now` in milliseconds of
    /// a clock which never runs back, `wall` since 1970. `glide` is the state
    /// of the glider, which only the scene knows.
    pub fn frame<S: Scene>(&mut self, scene: Option<&mut S>, now: f64, wall: f64, glide: Option<Glide>) -> Vec<Patch> {
        (self.now, self.wall) = (now, wall);
        let mut scene = scene;
        if let Some(at) = self.ui.held(now) {
            if let (Some(ride), Some(scene)) = (&mut self.ride, scene.as_deref_mut()) {
                ride.game.tick(scene, at);
            }
            self.carry_out(scene.as_deref_mut());
        }
        if let (Some(ride), Some(scene)) = (&mut self.ride, scene.as_deref_mut()) {
            ride.game.frame(scene, now);
            ride.show.wiper = trip::Wiper {
                step: scene.wiper(false) as u8,
                wet: matches!(ride.game.preferences.weather, Weather::Rain | Weather::Snow),
            };
        }
        if let Some(scene) = scene.as_deref() {
            self.come_round(scene);
        }
        self.effects(scene.as_deref_mut());
        self.meter.frame(now, &mut self.between);
        self.shelf.save(now);
        let prefs = &self.ui.prefs;
        if let Some(ride) = &mut self.ride {
            let show = &mut ride.show;
            show.glide = glide.unwrap_or_default();
            show.pace = prefs.flight_speed.into();
            (show.muted, show.lefty, show.times) = (prefs.muted, prefs.lefty, prefs.times);
            show.pull_power = prefs.pull_power;
            show.turns = self.ui.handheld();
            show.hidden = ride.game.hidden;
            show.moves = ride.game.sim.mode == Mode::Ride && ride.game.sim.derailment.is_none();
            show.rate = ride.game.rate as u32;
            show.fps.clone_from(&self.meter.text);
            show.debug.clear();
            if ride.game.preferences.debug {
                let sim = &ride.game.sim;
                let [from, to] = saved::between(sim);
                show.debug.extend(self.debug.iter().cloned());
                show.debug.extend(Some(&self.ui.app).filter(|s| !s.is_empty()).map(|s| format!("앱 {s}")));
                show.debug.push(format!("{} · {} · {}", sim.course.line.name, saved::bound(sim), saved::place(&from, &to)));
                show.debug.push(format!("위치 {:.0} m · 시속 {:.1} km", sim.position, sim.speed * 3.6));
            }
            show.score = ride.scored.is_some_and(|at| ride.game.sim.elapsed - at <= 5.);
        }
        if std::mem::take(&mut self.news) {
            let line = |s: &Saved| self.railway.line(&s.key).map_or(String::new(), |l| l.name.clone());
            let card = |s: &Saved| start::Saved { place: format!("{} {} · {}", line(s), s.bound, s.place()), when: when(s.saved, wall) };
            self.ui.saved = self.saved.as_ref().map(card);
        }
        let clock = (wall / 1000. + 32400.).rem_euclid(86400.);
        self.ui.holiday = service_clock(wall / 1000.).day == 1;
        let view = self.ride.as_ref().map(|r| View { journey: &r.journey, trip: &r.trip, scene: &r.show, layer: r.layer() });
        let patches = self.ui.frame(now, clock, view.as_ref());
        self.carry_out(scene);
        patches
    }
    /// What happened in the trip.
    fn effects<S: Scene>(&mut self, mut scene: Option<&mut S>) {
        loop {
            let Some(ride) = &mut self.ride else { return };
            let effects: Vec<Effect> = ride.game.effects().collect();
            if effects.is_empty() {
                return;
            }
            for effect in effects {
                self.effect(scene.as_deref_mut(), effect);
            }
        }
    }
    fn effect<S: Scene>(&mut self, scene: Option<&mut S>, effect: Effect) {
        // An earlier one may have ended the trip.
        let Some(ride) = &mut self.ride else { return };
        match effect {
            Effect::Event(name, at) => {
                if name == EventName::Arrival && ride.game.sim.mode == Mode::Drive {
                    ride.scored = Some(at);
                }
                self.orders.push(Order::Sound(Effect::Event(name, at)));
            }
            Effect::Mix => self.orders.push(Order::Sound(Effect::Mix)),
            Effect::Rewind(at) => self.orders.push(Order::Sound(Effect::Rewind(at))),
            Effect::Refresh | Effect::Incident { .. } | Effect::Mode | Effect::Pause { .. } | Effect::Route | Effect::Resume => {
                ride.read();
            }
            Effect::View { mode, car, sitting } => {
                (ride.show.view, ride.show.car, ride.show.seated) = (convert::shown(mode), car as u32, sitting);
                ride.show.dispatch = false;
            }
            Effect::Dispatch => ride.show.dispatch = true,
            Effect::Hidden(_) => (),
            Effect::ResetFps | Effect::Fps => self.meter.reset(ride.game.preferences.fps),
            Effect::ReleaseTouch => {
                if let Some(hud) = self.ui.small() {
                    hud.cancel();
                }
            }
            Effect::Haptic(n) => self.orders.push(Order::Haptic(n)),
            Effect::Toast(text, ms) => self.ui.toast(&text, ms),
            Effect::Save => {
                convert::adopt(&mut self.ui.prefs, &ride.game);
                self.orders.push(Order::Save(self.ui.prefs.write()));
            }
            Effect::Branch => {
                ride.branches = self.railway.branches(&ride.pick, &ride.game.sim);
                ride.show.branches = ride.branches.iter().map(|b| format!("{} 분기 · {}", b.junction, b.destination)).collect();
            }
            Effect::Chart(d) => {
                let p = point_at(&ride.game.sim.course.line.path, d);
                self.ui.start(Some([p.x, p.y]));
            }
            Effect::Restart(mode, plan) => {
                let pick = ride.pick.again(&plan);
                if pick.dir != ride.pick.dir {
                    // The cab at the other end is one where nobody has been.
                    self.ui.prefs.cab = None;
                }
                self.depart(pick, mode, None);
            }
            Effect::Keep(look, sim) => self.keep(look, sim.as_deref()),
            Effect::Forget => self.forget(),
            Effect::Back => self.back(),
            Effect::Help => self.ui.help(),
            Effect::Settings => self.ui.settings(),
            Effect::Full => self.orders.push(Order::Fullscreen),
            Effect::Sound => {
                self.ui.sound();
                let _ = scene;
            }
        }
    }
}
/// Which time of day is set, for `Saved`.
fn clock(p: &Prefs) -> String {
    format!("{}{}", p.time, p.light)
}
/// The kind of the train, whose cabs are all alike.
fn vehicle(sim: &Simulation) -> String {
    let train = &sim.course.line.train;
    format!("{}/{}", train.code, train.number)
}
fn title(ride: &Ride) -> String {
    if let Some(to) = &ride.to {
        return format!("{}으로 이동", called(to));
    }
    let line = &ride.journey.line;
    format!("{} · {}", line.name, line.model)
}
