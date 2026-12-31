//! The whole game without JavaScript, apart from the window: the interface,
//! the trip, its scene and its sound. The owner passes in events and time,
//! puts the picture of [`Native::scene`] on the screen with the interface
//! on top, and carries out the [`Request`]s.
//!
//! Everything runs on the caller's thread, except for the opening of a
//! scene. It takes seconds, and the renderer is lent to it for that time.
use super::about;
use crate::audio::{Reception, Sound};
use crate::host::pose::{Pose, place};
use crate::sim::{
    beat,
    pace::{Cost, Pace},
};
use seoul_play::{Held, Order, Session};
use seoul_port::{
    around::{Neighbours, Wiper, around, through},
    audio::{Hearing, Listener, radio_reach},
    course::Course,
    drive::radio::From,
    game::{Effect, Game, KeyPress, Scene, Stage},
    lines::{Journey, Network},
    scene::world::{
        RailWorld,
        controls::Stagehand,
        floor_plane::floor_in_view,
        lighting::{Reflection, probe_position},
        view::{Mode as Camera, Shot, buffer_size},
    },
    seoul::environment::{Preferences, Quality, environmental_start},
    session::Pick,
    simulation::{self, Cause, Mode, Simulation},
    stages::{self, Stage as Lap},
};
use seoul_render::{
    between::{self, Lack},
    frame::Frame,
    gate::Gate,
    grade::Step,
    rays,
    scene::{Renderer, Stats},
    upscale::{self, Upscale},
};
use seoul_ui::{
    core,
    desk::Window,
    interface::{Event, Phase},
    prefs::{NO_HDR, NO_INTERPOLATION, NO_TEMPORAL, OLD_INTERPOLATION, TEMPORAL, NO_RAYS_YET},
    touch::trip::Glide,
};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
    thread::JoinHandle,
    time::{Duration, Instant},
};
use wgpu as g;

/// What only the owner of the window can do.
#[derive(Clone, Debug, PartialEq)]
pub enum Request {
    /// Store the settings.
    Save(String),
    /// Store the trip to go on with, or that there is none any more.
    Keep(Option<String>),
    /// A tick of the lever on a phone.
    Haptic(i32),
    Fullscreen,
    /// Show a page in the browser, or a file which comes with the app.
    Browse(String),
    /// Let the user choose a PNG picture or a preset of names, and answer with
    /// [`Native::chosen`].
    Choose { picture: bool },
    /// Let the user keep this file or hand it on.
    Export { name: String, bytes: Arc<[u8]> },
}

/// The scene of a trip to be made.
struct Job {
    ticket: u64,
    course: Arc<Course>,
    plan: Arc<Journey>,
    view: Camera,
    /// Where a trip that was cut short goes on.
    saved: Option<Box<Simulation>>,
    network: Arc<Network>,
    preferences: Preferences,
    step: Step,
    upscale: String,
    window: Window,
    now: f64,
    wall: f64,
}
/// With the time until the line was read, the surroundings were built and
/// the first picture was drawn.
type Scenery = (Box<RailWorld>, [Duration; 3]);
type Opened = (Box<Renderer>, Result<Scenery, String>);

/// A finger or the pressed mouse on the scene.
struct Finger {
    id: u64,
    at: [f32; 2],
    /// Where it came down, as long as this may still become a tap.
    tap: Option<[f32; 2]>,
    /// It came soon after another tap there.
    second: bool,
}
/// Two taps on the scene are a double click within this time between them and
/// this distance, and a finger which moves further does not tap. Measured in
/// Chrome as it plays a phone.
const AGAIN: f64 = 420.;
const NEAR: f32 = 20.;
const STEADY: f32 = 15.;
fn apart(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

pub struct Native {
    pub session: Session,
    device: g::Device,
    queue: g::Queue,
    public: PathBuf,
    /// Closed while the app is away, see [`Native::away`].
    gate: Arc<Gate>,
    /// Absent while a scene is opened on another thread.
    renderer: Option<Box<Renderer>>,
    world: Option<Box<RailWorld>>,
    opening: Option<(u64, JoinHandle<Opened>)>,
    /// What to open after that.
    next: Option<Job>,
    /// Absent in silent runs.
    pub sound: Option<Sound>,
    /// Why it stands still: no frame comes that could pause it, or a call
    /// has taken the device away.
    hidden: bool,
    called: bool,
    requests: Vec<Request>,
    window: Window,
    fingers: Vec<Finger>,
    /// The mouse is over the interface, and one of its buttons is down.
    over: bool,
    pub pressed: bool,
    /// Distance of two fingers.
    spread: f64,
    /// When and where a finger last tapped the scene.
    tapped: Option<(f64, [f32; 2])>,
    now: f64,
    wall: f64,
    /// The camera moved while the trip stands still.
    moved: bool,
    /// Detail of the last picture, even when the camera stands still.
    drawn_detail: Option<[bool; 2]>,
    /// Draw complete pictures, however long a new shader takes. Otherwise
    /// things appear once their shaders are ready.
    pub patient: bool,
    /// What the trip is drawn with, behind the settings for a moment.
    quality: Quality,
    /// Draw at full size and with all effects however long it takes, for
    /// comparisons.
    pub steady: bool,
    pace: Pace,
    neighbours: Neighbours,
    /// Also wait for every piece of the scene, for comparisons.
    pub complete: bool,
    /// How many times as bright as white the display can be now, and at best.
    /// 1 where it cannot.
    pub headroom: [f64; 2],
    /// How the last picture was enlarged, see `Prefs::upscale`.
    upscale: String,
    /// Whether it was drawn with `Preferences::floor_mirror`.
    mirrors: bool,
    /// The camera of the last picture.
    shot: Option<Shot>,
    /// Milliseconds from one refresh of the screen to the next.
    pub refresh: f64,
    /// The last frame has made a picture between its own and the one before.
    made: bool,
    /// What that takes the GPU, and the whole of a picture over the last ones,
    /// in milliseconds.
    pub making: f64,
    load: f64,
    /// How long the last scene took, see `Scenery`.
    pub took: [Duration; 3],
    /// How long the last frame took: the trip, its scene and the interface,
    /// and then to record the picture.
    pub spent: [Duration; 2],
    /// Frames drawn, for measurements.
    pub drawn: usize,
    /// Milliseconds by which `settle` has put the clock of mirrors and
    /// monitors ahead.
    ahead: f64,
    /// What went wrong, for a replay to report.
    pub errors: Vec<String>,
}

fn detail_changed(drawn: &mut Option<[bool; 2]>, prefs: &Preferences) -> bool {
    let current = [prefs.ballast_3d, prefs.detailed_trains];
    drawn.replace(current) != Some(current)
}

// A normal world update collects completed work itself. On an idle frame,
// only a newly available model can wake the picture. Wrecks freeze traffic.
fn refresh_still(dirty: bool, derailed: bool, poll: impl FnOnce() -> bool) -> bool {
    dirty || !derailed && poll()
}

/// `low` tells which shaders are needed first.
fn renderer(device: &g::Device, queue: &g::Queue, public: &Path, low: bool) -> Box<Renderer> {
    let mut renderer = Renderer::new(device.clone(), queue.clone(), public.into());
    renderer.warm_for(seoul_render::warm::Origin::Native, low);
    renderer.reach = upscale::reach(device);
    Box::new(renderer)
}
fn pixels(w: &Window) -> [u32; 2] {
    [w.width, w.height].map(|v| ((v * w.scale).round() as u32).max(1))
}
fn draw(renderer: &mut Renderer, world: &mut RailWorld, sim: &Simulation, quality: Quality, prefs: &Preferences, upscale: &str, step: Step, window: &Window) -> Stats {
    let (w, h, scale) = (f64::from(window.width), f64::from(window.height), f64::from(window.scale));
    let shown = pixels(window);
    renderer.upscale = match upscale {
        "off" => Upscale::Off,
        TEMPORAL => Upscale::Temporal,
        _ => Upscale::Spatial,
    };
    let [width, height] = if renderer.upscale != Upscale::Off {
        let size = smaller(buffer_size(w, h, scale, quality, 1.).into(), shown, upscale == "speed", step.scale);
        renderer.reach.filter(|_| renderer.upscale == Upscale::Temporal).map_or(size, |most| within(size, shown, most))
    } else {
        buffer_size(w, h, scale, quality, step.scale).into()
    };
    let probe = match world.lighting.reflection {
        Reflection::Probe { index, .. } => probe_position(&world.course, index),
        _ => Default::default(),
    };
    let frame = Frame {
        eye: &world.view.eye,
        lighting: &world.lighting,
        weather: &world.weather,
        glass: world.drops(),
        seconds: sim.elapsed,
        mirror: world.reflection.mirror.as_ref(),
        feed: world.feed.as_ref(),
        probe,
        settings: world.settings,
        hidden_from_probe: &world.hidden_from_probe(),
        size: [width.max(1), height.max(1)],
        low: quality == Quality::Low,
        grade: step.grade.only(prefs.effects()),
    };
    renderer.floor = prefs.floor_mirror.then(|| floor_in_view(&world.course, &world.view)).flatten();
    renderer.cabin = world.view.cabin(&world.player.body);
    renderer.frame(&frame, shown)
}
/// What to draw before it is enlarged to `shown`. Where the quality draws less
/// than the screen already it stays at that, and enlarging only costs time.
/// `fast` then draws less still, or it would be slower than without.
fn smaller(buffer: [u32; 2], shown: [u32; 2], fast: bool, step: f64) -> [u32; 2] {
    // Shares of the screen, to each side. They do not add up with the quality: a phone at the high
    // one draws 1/1.5 already, and 1/1.95 broke thin wires into dots. Both are to be judged by eye.
    const FINE: f64 = 1. / 1.3;
    const FAST: f64 = 1. / 1.7;
    // Of what the quality draws, to each side: 78% of the pixels. The same as from high to `FAST` on a phone.
    const FEWER: f64 = 1.5 / 1.7;
    // Below this share of the screen there is too little left to enlarge (an estimate).
    const LEAST: f64 = 0.4;
    let own = f64::from(buffer[0]) / f64::from(shown[0]);
    let ratio = if fast { (own * FEWER).max(own.min(LEAST)).min(FAST) } else { own.min(FINE) };
    shown.map(|v| ((f64::from(v) * ratio * step).round() as u32).max(1))
}
/// Not so small that a side would have to grow more than `most` times.
fn within(size: [u32; 2], shown: [u32; 2], most: f64) -> [u32; 2] {
    std::array::from_fn(|k| size[k].max((f64::from(shown[k]) / most).ceil() as u32))
}

impl Job {
    /// Runs on its own thread, with the first frame so that nothing has to
    /// be loaded when the trip begins.
    fn run(self, mut renderer: Box<Renderer>) -> Opened {
        let world = self.open(&mut renderer);
        (renderer, world)
    }
    fn open(self, renderer: &mut Renderer) -> Result<Scenery, String> {
        let start = Instant::now();
        stages::begin();
        let sim = match self.saved {
            Some(sim) => *sim,
            None => {
                let mut sim = Simulation::new(self.course, self.plan, Mode::Drive).map_err(|e| e.to_string())?;
                let booked = sim.plan.service.as_ref().map(|s| s.start);
                sim.environment_start = environmental_start(&self.preferences, 0., self.wall, booked);
                sim
            }
        };
        let aspect = f64::from(self.window.width / self.window.height);
        let mut world = RailWorld::open(&sim, &self.network, self.view, aspect, renderer)?;
        let opened = start.elapsed();
        world.render(&sim, &self.preferences, self.now, 0., false, renderer);
        let built = start.elapsed();
        stages::time(Lap::Upload, || renderer.settle());
        // The first picture waits for the shaders it needs. The others are
        // still being made behind it.
        stages::time(Lap::Draw, || {
            let _hold = renderer.gpu.warmer.hold();
            draw(renderer, &mut world, &sim, self.preferences.quality, &self.preferences, &self.upscale, self.step, &self.window);
            renderer.wait();
        });
        if let Some(table) = stages::report() {
            eprintln!("{table}");
        }
        let took = [opened, built, start.elapsed()];
        Ok((Box::new(world), took))
    }
}

impl Native {
    /// `public` is the folder with data/, art/ and materials/. `settings` is
    /// what was stored by [`Request::Save`].
    pub fn new(public: &Path, settings: &str, window: Window, device: g::Device, queue: g::Queue, sound: Option<Sound>) -> Result<Self, String> {
        let mut session = Session::new(public, settings, window)?;
        session.ui.prefs.near_detail_off_by_default = about::default_near_detail_off();
        session.ui.app = about::app();
        if upscale::supported(&device) {
            session.ui.no_upscale = "";
        }
        if rays::supported(&device) {
            session.ui.no_rays = "";
        } else if rays::hardware(&device) {
            session.ui.no_rays = NO_RAYS_YET;
        }
        let low = session.preferences().quality == Quality::Low;
        let renderer = renderer(&device, &queue, public, low);
        if renderer.reach.is_some() {
            session.ui.no_temporal = "";
        }
        session.ui.no_interpolation = match between::lack(&device) {
            None => "",
            Some(Lack::System) => OLD_INTERPOLATION,
            Some(Lack::Device) => NO_INTERPOLATION,
        };
        Ok(Self {
            session,
            gate: renderer.gate(),
            renderer: Some(renderer),
            device,
            queue,
            public: public.into(),
            world: None,
            opening: None,
            next: None,
            sound,
            hidden: false,
            called: false,
            requests: vec![],
            window,
            fingers: vec![],
            over: false,
            pressed: false,
            spread: 0.,
            tapped: None,
            now: 0.,
            wall: 0.,
            moved: false,
            drawn_detail: None,
            patient: false,
            quality: Quality::Auto,
            steady: false,
            pace: Pace::default(),
            neighbours: Neighbours::default(),
            complete: false,
            headroom: [1.; 2],
            upscale: "off".into(),
            mirrors: false,
            shot: None,
            refresh: 1000. / 60.,
            made: false,
            making: 0.,
            load: 0.,
            took: [Duration::ZERO; 3],
            spent: [Duration::ZERO; 2],
            drawn: 0,
            errors: vec![],
            ahead: 0.,
        })
    }
    /// Since the last call.
    pub fn requests(&mut self) -> Vec<Request> {
        std::mem::take(&mut self.requests)
    }
    /// The picture of the trip, when the window shows it.
    pub fn scene(&self) -> Option<&g::Texture> {
        let shown = self.session.riding() && self.world.is_some() && self.opening.is_none();
        self.renderer.as_ref().filter(|_| shown)?.output()
    }
    /// The picture halfway between the last two of the trip, to be shown before
    /// [`Self::scene`]. None if the last frame has made none.
    pub fn between(&self) -> Option<&g::Texture> {
        self.scene()?;
        self.renderer.as_ref().filter(|_| self.made)?.between()
    }
    /// `Prefs::interpolate`, as far as the GPU can.
    fn interpolates(&self) -> bool {
        self.session.ui.prefs.interpolate && self.session.ui.no_interpolation.is_empty()
    }
    /// The trip moves and every other picture of the screen is to be made.
    pub fn doubles(&self) -> bool {
        let running = self.session.game().is_some_and(|g| matches!(g.stage, Stage::On | Stage::Finish));
        running && self.interpolates() && self.scene().is_some()
    }
    pub fn world(&self) -> Option<&RailWorld> {
        self.world.as_deref()
    }
    pub fn renderer(&self) -> Option<&Renderer> {
        self.renderer.as_deref()
    }
    /// When the GPU began and ended the scenes since the last call, in
    /// milliseconds of its own clock. The first call begins to collect them.
    #[cfg_attr(not(target_os = "ios"), allow(dead_code))]
    pub fn scenes(&mut self) -> Vec<[f64; 2]> {
        self.renderer.as_deref_mut().and_then(|r| r.gpu.clock.spans.replace(vec![])).unwrap_or_default()
    }
    /// A scene is on its way.
    pub fn opening(&self) -> bool {
        self.opening.is_some() || self.next.is_some()
    }
    pub fn resize(&mut self, window: Window, touch: bool, insets: [f32; 4]) {
        self.window = window;
        self.session.ui.resize(window, touch, insets);
        if let Some(world) = &mut self.world {
            world.view.eye.aspect = f64::from(window.width / window.height);
        }
        self.moved = true;
    }
    /// Set out without the start screen.
    pub fn depart(&mut self, pick: Pick, mode: Mode) {
        self.session.set_out(pick, mode);
        self.orders();
    }

    /// Stand at a comparison pose, with everything built that is seen there.
    pub fn pose(&mut self, pose: &Pose) -> Result<(), String> {
        // A still picture shows no button halfway to its new colour.
        self.session.ui.still(true);
        let code = self.session.game().ok_or("운행이 없습니다.")?.sim.course.stations.iter();
        let stop = code.map(|s| &s.stop).find(|s| s.name == pose.station() || s.code == pose.station());
        let station = stop.map(|s| [s.code.clone(), s.name.clone()]).ok_or("노선에 없는 역")?;
        self.with(|session, scene| {
            let set = |game: &mut Game, scene: &mut Stagehand| {
                game.choose_view(scene, pose.camera()?);
                // The picture does not wait for the eye to get there.
                scene.world.view.settle_down(1.);
                game.preferences.fall = pose.fall();
                game.sim.set_fall(game.preferences.falling());
                place(pose, &station, &mut game.sim, scene.world, scene.sink)?;
                if let Some(d) = &pose.derail {
                    game.after = d.after;
                    if game.sim.phase == simulation::Phase::End {
                        game.stage = Stage::Finish;
                    }
                }
                Ok::<(), String>(())
            };
            session.set_up(scene.ok_or("장면이 없습니다.")?, set).ok_or("운행이 없습니다.")?
        })?;
        self.settle()
    }
    /// How many times as bright as white the brightest lights are. None
    /// without HDR.
    pub fn peak(&self) -> Option<f64> {
        let [now, most] = self.headroom;
        // The display makes room only once there is something to show, so
        // begin above white. Four times is enough for lamps and does not
        // make the eye squint (an estimate).
        (self.session.ui.prefs.hdr && most > 1.05).then(|| now.max(1.5).min(most).min(4.))
    }
    /// `Prefs::upscale`, as far as the GPU can.
    fn enlarged(&self) -> String {
        let ui = &self.session.ui;
        let able = ui.no_upscale.is_empty() && (ui.prefs.upscale != TEMPORAL || ui.no_temporal.is_empty());
        if able { ui.prefs.upscale.clone() } else { "off".into() }
    }
    /// `Prefs::rays`, as far as the GPU can and with the shade they add to.
    fn traced(&self) -> bool {
        let ui = &self.session.ui;
        ui.no_rays.is_empty() && ui.prefs.rays && ui.prefs.shade.unwrap_or(true)
    }
    /// The display has told what it can do.
    pub fn display(&mut self, headroom: [f64; 2]) {
        self.headroom = headroom;
        self.session.ui.no_hdr = if headroom[1] > 1.05 { "" } else { NO_HDR };
    }
    /// Build and draw all that a trip standing still has in view.
    pub fn settle(&mut self) -> Result<(), String> {
        let (Some(game), Some(world), Some(renderer)) = (self.session.game(), self.world.as_deref_mut(), self.renderer.as_deref_mut()) else {
            return Err("장면이 없습니다.".into());
        };
        // Mirrors and monitors take turns, by a clock of their own. It goes
        // on from the last time, else they would keep their old pictures.
        for _ in 0..12 {
            self.ahead += 250.;
            world.render(&game.sim, &game.preferences, self.now + self.ahead, game.after, true, renderer);
            renderer.settle();
            draw(renderer, world, &game.sim, game.preferences.quality, &game.preferences, &self.upscale, self.pace.step(), &self.window);
        }
        renderer.wait();
        Ok(())
    }

    // Input.

    /// Call the session with the scene, if there is one.
    fn with<T>(&mut self, call: impl FnOnce(&mut Session, Option<&mut Stagehand>) -> T) -> T {
        let (world, renderer) = (self.world.as_deref_mut(), self.renderer.as_deref_mut());
        let complete = self.complete;
        let mut scene = world.zip(renderer).map(|(world, sink)| Stagehand { world, sink, complete });
        let out = call(&mut self.session, scene.as_mut());
        self.orders();
        out
    }
    /// While the app is away the system throws out work for the GPU. A scene
    /// that is being opened then waits with it until the app is back; the
    /// caller's thread must not ask for frames meanwhile.
    #[cfg_attr(not(target_os = "ios"), allow(dead_code))]
    pub fn away(&self, away: bool) {
        if away { self.gate.close() } else { self.gate.open() }
    }
    /// Change the camera by hand. A trip that stands still is drawn again.
    fn look(&mut self, change: impl FnOnce(&mut Stagehand)) {
        if !self.session.riding() {
            return;
        }
        self.with(|_, scene| scene.map(change));
        self.moved = true;
    }
    /// Change the settings as the dialog does.
    pub fn set(&mut self, mut prefs: seoul_ui::prefs::Prefs) {
        prefs.near_detail_off_by_default = self.session.ui.prefs.near_detail_off_by_default;
        self.with(|session, scene| session.set(scene, prefs));
    }
    /// The file which [`Request::Choose`] has asked for.
    pub fn chosen(&mut self, path: &Path) {
        self.session.chosen(seoul_play::names::read(path));
        self.orders();
    }
    /// A preset of names was dropped on the window or sent to the app.
    pub fn received(&mut self, path: &Path) {
        let file = seoul_play::names::read(path);
        self.with(|session, scene| session.received(scene, file));
    }
    pub fn event(&mut self, event: Event) -> bool {
        let used = self.with(|session, scene| session.event(scene, event.clone()));
        match event {
            Event::Point { phase, id, x, y, touch } => self.point(phase, id, [x, y], touch, used),
            Event::Leave => self.over = false,
            Event::Blur => self.fingers.clear(),
            _ => (),
        }
        used
    }
    /// Little memory is left: let go of what no picture needs now.
    pub fn spare(&mut self) {
        // While a scene is opened there is no renderer here, and nothing
        // which has been passed.
        if let Some(world) = &mut self.world {
            world.spare();
        }
        if let Some(renderer) = &mut self.renderer {
            renderer.spare();
        }
        crate::pages::relieve();
    }
    /// Whether the mouse was last seen over the interface.
    pub fn over(&self) -> bool {
        self.over
    }
    /// Another button than the left one goes down. It turns the view and
    /// moves the map of the start screen, but presses nothing.
    pub fn grasp(&mut self, id: u64, at: [f32; 2]) {
        let [x, y] = at;
        if self.session.ui.map_at(x, y) {
            self.event(Event::Point { phase: Phase::Down, id, x, y, touch: false });
        } else if !self.over {
            self.hold(id, at);
        }
    }
    fn hold(&mut self, id: u64, at: [f32; 2]) {
        self.fingers.retain(|f| f.id != id);
        self.fingers.push(Finger { id, at, tap: None, second: false });
        self.spread = 0.;
    }
    fn point(&mut self, phase: Phase, id: u64, at: [f32; 2], touch: bool, used: bool) {
        match phase {
            Phase::Down if !used => {
                let second = self.tapped.take().is_some_and(|(then, p)| self.now - then <= AGAIN && apart(p, at) <= NEAR);
                self.hold(id, at);
                let alone = touch && self.fingers.len() == 1;
                for f in &mut self.fingers {
                    (f.tap, f.second) = (alone.then_some(at), second);
                }
            }
            Phase::Move => {
                let Some(finger) = self.fingers.iter_mut().find(|f| f.id == id) else {
                    if !touch {
                        self.over = used;
                    }
                    return;
                };
                let [dx, dy] = [at[0] - finger.at[0], at[1] - finger.at[1]].map(f64::from);
                finger.at = at;
                finger.tap = finger.tap.filter(|&from| apart(from, at) < STEADY);
                if let [a, b] = &self.fingers[..] {
                    let distance = f64::from((a.at[0] - b.at[0]).hypot(a.at[1] - b.at[1]));
                    let before = std::mem::replace(&mut self.spread, distance);
                    if before != 0. {
                        self.look(|scene| scene.zoom((before - distance) * 7.5));
                    }
                } else {
                    self.swing([dx, dy], touch);
                }
            }
            Phase::Up | Phase::Cancel => {
                let Some(i) = self.fingers.iter().position(|f| f.id == id) else { return };
                let finger = self.fingers.remove(i);
                if phase == Phase::Up && finger.tap.is_some() {
                    if finger.second {
                        self.reset_view();
                    } else {
                        self.tapped = Some((self.now, at));
                    }
                }
            }
            Phase::Down => self.tapped = None,
        }
    }
    /// Turn the view with a finger or the mouse, by points to the right and
    /// down.
    fn swing(&mut self, [dx, dy]: [f64; 2], touch: bool) {
        let prefs = &self.session.ui.prefs;
        let speed = f64::from(prefs.look_speed) / 100.;
        let [x, y] = match () {
            // What is touched comes along, as on a page which is scrolled.
            () if touch && prefs.look_along => [-speed, -speed],
            () if !touch && prefs.look_flip => [speed, -speed],
            () => [speed, speed],
        };
        let height = f64::from(self.window.height);
        self.look(|scene| {
            let view = &mut scene.world.view;
            let by = if touch { view.per_point(height) } else { view.per_count() };
            view.swing(dx * x * by, dy * y * by);
        });
    }
    /// The mouse moved by points without a pointer.
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub fn turn(&mut self, way: [f64; 2]) {
        if self.session.game().is_some_and(|g| g.stage == Stage::On) {
            self.swing(way, false);
        }
    }
    /// Scrolled by points, positive to the right and down.
    pub fn wheel(&mut self, [x, y]: [f32; 2], [dx, dy]: [f32; 2], shift: bool) {
        if self.event(Event::Wheel { x, y, dx, dy }) || self.over {
            return;
        }
        let amount = f64::from(if dy != 0. { dy } else { dx });
        if self.session.wheel(amount) {
            return;
        }
        self.look(|scene| {
            if shift && scene.mode() == Camera::Cab {
                scene.move_cab(amount * 0.0007);
            } else {
                scene.zoom(amount);
            }
        });
    }
    /// Two fingers on a trackpad, as the wheel they would be in a browser.
    /// They scale what is seen but scroll no list.
    pub fn pinch(&mut self, [x, y]: [f32; 2], dy: f32) {
        if self.session.ui.map_at(x, y) {
            self.event(Event::Wheel { x, y, dx: 0., dy });
        } else if !self.over {
            self.look(|scene| scene.zoom(f64::from(dy)));
        }
    }
    /// Choose a view as its button does.
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub fn show(&mut self, mode: Camera) {
        self.with(|session, scene| scene.map(|scene| session.set_up(scene, |game, scene| game.choose_view(scene, mode))));
    }
    /// An accident, which the signals hardly ever allow, for comparisons.
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub fn derail(&mut self) {
        let accident = |game: &mut Game, _: &mut Stagehand| {
            let sim = &mut game.sim;
            sim.ato = false;
            if sim.remaining() > 400. {
                sim.position += 300.;
            }
            (sim.phase, sim.speed) = (simulation::Phase::Driving, 26.);
            sim.derail(Cause::Overspeed, 0, 1.);
        };
        self.with(|session, scene| scene.map(|scene| session.set_up(scene, accident)));
    }
    /// The next tap is not the second of two. For replays, whose clock stands.
    pub fn blink(&mut self) {
        self.tapped = None;
    }
    /// Clicked twice on the scene. Walking and flying go on as they are.
    pub fn reset_view(&mut self) {
        let Some(sim) = self.session.game().map(|g| &g.sim) else { return };
        if let Some(world) = self.world.as_deref_mut().filter(|w| !matches!(w.view.mode, Camera::Free | Camera::Glide)) {
            world.reset(sim);
            self.moved = true;
        }
    }
    pub fn key(&mut self, press: KeyPress, down: bool) -> bool {
        self.with(|session, scene| session.key(scene, press, down))
    }
    /// A key by its W3C code. Text goes to `event`.
    pub fn press(&mut self, code: &str, down: bool, how: Held) -> bool {
        self.with(|session, scene| session.press(scene, code, down, how))
    }
    pub fn hide(&mut self, hidden: bool) {
        if hidden {
            self.with(|session, scene| session.hide(scene));
        }
        self.hidden = hidden;
        self.rest_sound();
    }
    /// A call, an alarm or Siri takes the sound. The trip pauses, but the
    /// player can look at it and go on in silence.
    #[cfg_attr(not(target_os = "ios"), allow(dead_code))]
    pub fn call(&mut self, on: bool) {
        if on {
            self.with(|session, scene| session.hide(scene));
        }
        self.called = on;
        self.rest_sound();
    }
    fn rest_sound(&mut self) {
        if let Some(sound) = &mut self.sound {
            sound.hold(self.hidden || self.called);
        }
    }

    // Frames.

    /// Move on to `now`, in ms of a clock that never runs back, and draw
    /// the scene. `wall` is in ms since 1970. Returns what has changed in
    /// the interface.
    pub fn frame(&mut self, now: f64, wall: f64) -> Vec<core::Patch> {
        (self.now, self.wall) = (now, wall);
        self.receive();
        let glide = self.world.as_ref().map(|w| {
            let [speed, height] = w.in_air();
            Glide { speed, height }
        });
        let start = Instant::now();
        let patches = self.with(|session, scene| session.frame(scene, now, wall, glide));
        // Chosen on the start screen: make its shaders while the player is
        // still there, not while the first picture waits.
        let low = |q| q == Quality::Low;
        let wanted = self.session.preferences().quality;
        if let Some(renderer) = self.renderer.as_deref_mut().filter(|_| low(wanted) != low(self.quality)) {
            renderer.warm_quality(low(wanted));
        }
        let moved = start.elapsed();
        self.draw();
        self.spent = [moved, start.elapsed() - moved];
        if let Some(sound) = &mut self.sound {
            sound.wait(now / 1000.);
            self.session.ui.voiced = sound.voiced().unwrap_or(true);
            self.session.caption(&sound.caption_text());
        }
        patches
    }
    fn draw(&mut self) {
        let (moved, peak, upscale) = (std::mem::take(&mut self.moved), self.peak(), self.enlarged());
        self.made = false;
        let interpolate = self.interpolates();
        if !interpolate {
            self.session.between = None;
            (self.making, self.load) = (0., 0.);
            // Now, as a trip that stands still draws no other picture.
            if let Some(renderer) = &mut self.renderer {
                renderer.drop_between();
            }
        }
        let skin = self.session.ui.prefs.skin;
        let shafts = self.session.ui.prefs.shafts;
        let blur = self.session.ui.prefs.motion_blur;
        let rays = self.traced();
        let Some(game) = self.session.game().filter(|_| self.session.riding()) else { return };
        let (Some(world), Some(renderer)) = (self.world.as_deref_mut(), self.renderer.as_deref_mut()) else { return };
        // Almost every shader differs between the qualities. Until those of a
        // new one are made the trip goes on in the old one, instead of
        // standing still or leaving out the train.
        let wanted = game.preferences.quality;
        let low = |q| q == Quality::Low;
        let ready = low(wanted) == low(self.quality) || self.patient || renderer.warm_quality(low(wanted));
        let changed = ready && wanted != self.quality || peak.is_some() != renderer.peak.is_some() || upscale != self.upscale || shafts != renderer.shafts || blur != renderer.blur || skin != renderer.skin || rays != renderer.rays || game.preferences.floor_mirror != self.mirrors;
        self.upscale = upscale;
        self.mirrors = game.preferences.floor_mirror;
        if ready {
            self.quality = wanted;
        }
        let detail = detail_changed(&mut self.drawn_detail, &game.preferences);
        let running = matches!(game.stage, Stage::On | Stage::Finish);
        if !running {
            // Pictures put together from several ones need those also while
            // the trip stands still.
            let dirty = moved || changed || detail || renderer.settling();
            if !refresh_still(dirty, game.sim.derailment.is_some(), || world.others.poll_detail()) {
                return;
            }
            world.render(&game.sim, &game.preferences, self.now, 0., false, renderer);
        }
        if self.complete {
            renderer.settle();
        }
        let quality = self.quality;
        let adapts = quality == Quality::Auto && !self.steady;
        if running {
            self.pace.part = if interpolate { beat::part(self.refresh) } else { 1. };
            self.making = renderer.between_took().unwrap_or(self.making);
            let cost = Cost { cpu: self.spent.iter().sum::<Duration>().as_secs_f64() * 1e3, gpu: renderer.gpu.clock.take().map(|ms| ms + self.making + renderer.enlarging()) };
            if let Some(ms) = cost.gpu {
                self.load += (ms - self.load) * 0.02;
            }
            self.pace.picture(self.now, cost, adapts);
        }
        let step = self.pace.step();
        world.sparing = step.grade.reflections > 0;
        renderer.peak = peak;
        renderer.skin = skin;
        renderer.shafts = shafts;
        renderer.blur = blur;
        renderer.interpolate = interpolate;
        renderer.clock = self.now / 1000.;
        renderer.rays = rays;
        let shot = Some(world.view.shot());
        if std::mem::replace(&mut self.shot, shot) != shot {
            renderer.cut();
        }
        let mut made = draw(renderer, world, &game.sim, quality, &game.preferences, &self.upscale, step, &self.window);
        if self.steady {
            // More than any way to enlarge pictures puts together.
            for _ in 0..80 {
                if !renderer.settling() {
                    break;
                }
                made = draw(renderer, world, &game.sim, quality, &game.preferences, &self.upscale, step, &self.window);
            }
        }
        self.drawn += 1;
        self.made = running && renderer.between().is_some();
        let failed = interpolate && !renderer.interpolate;
        if !game.preferences.debug {
            self.session.debug.clear();
        } else if !self.steady
            && let Some(mut lines) = self.pace.lines(adapts, renderer.size())
        {
            lines.push(format!("그리기 {} · 바닥 반사 {} · 삼각형 {:.2}백만", made.draws, made.mirrored, made.triangles as f64 / 1e6));
            if let Some([used, most]) = renderer.rays_bytes() {
                lines.push(format!("광선 {:.1}/{:.0} MB", used as f64 / 1e6, most as f64 / 1e6));
            }
            self.session.debug = lines;
        }
        // The GPU has said that it could, and then could not.
        if self.upscale == TEMPORAL && renderer.reach.is_none() {
            self.session.ui.no_temporal = NO_TEMPORAL;
        }
        if failed {
            self.session.ui.no_interpolation = NO_INTERPOLATION;
        } else if interpolate {
            *self.session.between.get_or_insert(0) += u32::from(self.made);
            // The drawn and the made picture have to be done within two refreshes.
            self.session.ui.slow_interpolation = self.load > 1000. / 60. * self.pace.part;
        }
    }
    fn hearing(&self) -> Option<Hearing> {
        let (game, world) = (self.session.game()?, self.world.as_ref()?);
        let p = &game.preferences;
        Some(Hearing {
            listener: Listener::at(world.audio_mode()),
            paused: game.stage != Stage::On && !(game.stage == Stage::Finish && game.sim.derailment.is_some()),
            volume: if p.muted { 0. } else { p.volume * world.view.audibility() * through(&game.sim.course, &world.view) },
            chosen: if p.muted { 0. } else { p.volume },
            rate: game.rate,
            car: world.view.listener_car(),
            // On foot it is one of the `Neighbours`.
            passing: if world.view.flying() { f64::INFINITY } else { world.others.traffic.distance },
            after: game.after,
            quiet: p.quiet_derail,
        })
    }
    fn mix(&mut self) {
        if let (Some(hearing), Some(game), Some(sound)) = (self.hearing(), self.session.game(), &mut self.sound) {
            sound.set_old_chime(game.preferences.old_chime);
            sound.set_captions(game.preferences.captions, self.now / 1000.);
            if let Some(world) = &self.world {
                let p = &game.preferences;
                let mut place = around(&game.sim, &world.view, p.falling(), if p.muted { 0. } else { p.volume }, world.screens());
                if !place.away {
                    let [at, dry] = world.wiping();
                    place.wiper = Wiper { at, dry };
                    place.pace = world.pace();
                    place.ends = world.end_doors();
                }
                if game.sim.derailment.is_none() {
                    let others = &world.others;
                    place.passers = self.neighbours.hear(&game.sim.course, &world.view, &others.traffic, others.guests(), game.sim.elapsed, world.screens());
                }
                sound.around(place);
            }
            // Not less with the distance to the train: see `radio_reach`.
            let p = &game.preferences;
            let loud = if p.muted || game.sim.derailment.is_some() { 0. } else { radio_reach(game.sim.mode, hearing.listener) * p.volume * p.radio_volume };
            let log = game.sim.radio.as_ref().map_or(&[][..], |r| &r.log);
            let how = Reception { level: loud, paused: hearing.paused, rate: hearing.rate };
            sound.radio(log.iter().map(|l| (l.from == From::Driver, &*l.text)), how);
            sound.mix(&game.sim, &hearing, self.now / 1000.);
        }
    }

    // Scenes.

    fn orders(&mut self) {
        for order in self.session.orders() {
            match order {
                Order::Open { ticket, course, plan, view, saved } => {
                    self.close();
                    self.next = Some(Job {
                        ticket,
                        course,
                        plan,
                        view,
                        saved,
                        network: self.session.network().clone(),
                        preferences: self.session.preferences(),
                        upscale: self.enlarged(),
                        step: self.pace.step(),
                        window: self.window,
                        now: self.now,
                        wall: self.wall,
                    });
                }
                Order::Close => self.close(),
                Order::Sound(effect) => self.hear(effect),
                Order::Save(settings) => self.requests.push(Request::Save(settings)),
                Order::Keep(trip) => self.requests.push(Request::Keep(trip)),
                Order::Haptic(notch) => self.requests.push(Request::Haptic(notch)),
                Order::Fullscreen => self.requests.push(Request::Fullscreen),
                Order::Choose { picture } => self.requests.push(Request::Choose { picture }),
                Order::Export { name, bytes } => self.requests.push(Request::Export { name, bytes }),
                Order::Browse(url) => self.requests.push(Request::Browse(url.into())),
                Order::Report(kind, mut facts) => {
                    (facts.app, facts.device, facts.system) = (about::app(), about::device(), about::system());
                    if let Some(sound) = &self.sound {
                        facts.sound = format!("{} · {}", facts.sound, sound.describe().replace('\n', " · "));
                    }
                    self.requests.push(Request::Browse(facts.address(kind)));
                }
            }
        }
        self.start();
    }
    fn hear(&mut self, effect: Effect) {
        match effect {
            Effect::Event(name, at) => {
                if let (Some(sound), Some(game)) = (&mut self.sound, self.session.game()) {
                    sound.event((name, at), &game.sim, self.now / 1000.);
                }
            }
            Effect::Rewind(at) => {
                if let Some(sound) = &mut self.sound {
                    sound.rewind(at);
                }
            }
            _ => self.mix(),
        }
    }
    /// Forget the scene of the trip.
    fn close(&mut self) {
        self.next = None;
        self.fingers.clear();
        if let Some(sound) = &mut self.sound {
            sound.leave();
        }
        if let (Some(world), Some(renderer)) = (self.world.take(), self.renderer.as_deref_mut()) {
            world.dispose(renderer);
            // The next scene needs the memory while it is made.
            renderer.drop_between();
        }
    }
    /// Begin to open the scene that waits, once the renderer is here.
    fn start(&mut self) {
        if self.opening.is_some() {
            return;
        }
        if let Some(job) = self.next.take() {
            let mut renderer = self.renderer.take().expect("nothing else borrows it");
            renderer.patient(true);
            renderer.skin = self.session.ui.prefs.skin;
            renderer.shafts = self.session.ui.prefs.shafts;
            renderer.blur = self.session.ui.prefs.motion_blur;
            renderer.interpolate = self.interpolates();
            renderer.rays = self.traced();
            let ticket = job.ticket;
            // Its first picture waits for all shaders.
            self.quality = job.preferences.quality;
            self.session.progress(ticket, "선로와 재질 불러오는 중");
            let thread = std::thread::Builder::new().name("scene".into());
            self.opening = Some((ticket, thread.spawn(|| job.run(renderer)).expect("a thread")));
        }
    }
    /// Take back the renderer and a finished scene.
    fn receive(&mut self) {
        let Some((ticket, thread)) = self.opening.take_if(|o| o.1.is_finished()) else { return };
        let (mut renderer, world) = thread.join().unwrap_or_else(|_| {
            let low = self.session.preferences().quality == Quality::Low;
            let new = renderer(&self.device, &self.queue, &self.public, low);
            self.gate = new.gate();
            (new, Err("장면을 만드는 중에 멈췄습니다.".into()))
        });
        renderer.patient(self.patient);
        self.renderer = Some(renderer);
        match world {
            Ok((world, took)) => {
                self.took = took;
                if let Some(sound) = &mut self.sound {
                    sound.depart(&world.course.line, self.now / 1000.);
                }
                self.world = Some(world);
                self.drawn_detail = None;
                let (now, window) = (self.now, self.window);
                let wanted = self.with(|session, scene| {
                    let scene = scene.expect("both are here");
                    scene.world.view.eye.aspect = f64::from(window.width / window.height);
                    session.opened(ticket, scene, now)
                });
                if !wanted {
                    // Cancelled, or another trip was chosen meanwhile.
                    let next = self.next.take();
                    self.close();
                    self.next = next;
                }
            }
            Err(error) => {
                eprintln!("장면: {error}");
                self.errors.push(error);
                self.session.failed(ticket);
            }
        }
        self.orders();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{app::screen::Screen, render::SurfaceSource};
    use std::path::Path;

    #[test]
    fn idle_trip_only_refreshes_on_receipt_of_a_new_train_model() {
        assert!(refresh_still(true, false, || panic!("the scene will poll")));
        assert!(!refresh_still(false, true, || panic!("traffic is frozen")));
        let mut completed = [false, true, false, false].into_iter();
        let redraws: [_; 4] = std::array::from_fn(|_| refresh_still(false, false, || completed.next().unwrap()));
        assert_eq!(redraws, [false, true, false, false]);
    }

    #[test]
    fn a_still_trip_redraws_once_for_either_model_setting() {
        let choices = [[false, false], [true, false], [false, true], [true, true]];
        for before in choices {
            for after in choices {
                let mut drawn = None;
                let mut prefs = Preferences { ballast_3d: before[0], detailed_trains: before[1], ..Preferences::default() };
                assert!(detail_changed(&mut drawn, &prefs));
                assert!(!detail_changed(&mut drawn, &prefs));
                (prefs.ballast_3d, prefs.detailed_trains) = (after[0], after[1]);
                assert_eq!(detail_changed(&mut drawn, &prefs), before != after);
                assert!(!detail_changed(&mut drawn, &prefs));
            }
        }
    }

    #[test]
    fn the_fast_picture_is_smaller_than_that_of_the_quality() {
        let draws = |w: f64, h: f64, dots: f64, quality, fast| {
            let shown = [w * dots, h * dots].map(|v| v as u32);
            smaller(buffer_size(w, h, dots, quality, 1.).into(), shown, fast, 1.)
        };
        // A phone, whose high quality is two thirds of the screen.
        assert_eq!(draws(402., 874., 3., Quality::High, false), [804, 1748]);
        assert_eq!(draws(402., 874., 3., Quality::High, true), [709, 1542]);
        // The others draw less than that already. An iPhone 15 without, with quality and with speed:
        assert_eq!(buffer_size(393., 852., 3., Quality::Auto, 1.), (609, 1321));
        assert_eq!(draws(393., 852., 3., Quality::Auto, false), [609, 1320]);
        assert_eq!(draws(393., 852., 3., Quality::Auto, true), [537, 1165]);
        assert_eq!(draws(393., 852., 3., Quality::Low, true), draws(393., 852., 3., Quality::Low, false));
        assert_eq!([false, true].map(|fast| smaller([2560, 1600], [2560, 1600], fast, 1.)), [[1969, 1231], [1506, 941]]);
        // The pace of the trip still counts.
        assert_eq!(smaller([804, 1748], [1206, 2622], true, 0.5), [355, 771]);
        // As far as the GPU can enlarge it.
        assert_eq!(within([355, 771], [1206, 2622], 2.), [603, 1311]);
        assert_eq!(within([804, 1748], [1206, 2622], 2.), [804, 1748]);
        assert_eq!(within([100, 100], [1001, 1001], 3.), [334, 334]);
    }

    /// Turned off while the trip stands still, and when the trip is closed.
    #[test]
    #[ignore = "needs a GPU and macOS 26"]
    fn nothing_is_kept_of_the_pictures_between() {
        let public = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../assets"));
        let window = Window { width: 402., height: 874., scale: 1. };
        let screen = Screen::new(SurfaceSource::Offscreen, (402, 874)).unwrap();
        let mut game = Native::new(public, r#"{"interpolate":true}"#, window, screen.device.clone(), screen.queue.clone(), None).unwrap();
        assert!(game.interpolates());
        game.resize(window, true, [0.; 4]);
        let pose = r#"{"route":"K1","dir":1,"station":"덕계","offset":600,"speed":100,"view":"cab","date":"2026-03-20T03:00:00Z"}"#;
        let pose: Pose = serde_json::from_str(pose).unwrap();
        let pick = pose.pick(game.session.network()).unwrap();
        game.depart(pick, Mode::Drive);
        let mut now = 0.;
        let mut run = |game: &mut Native, count: usize| {
            for _ in 0..count {
                now += 1000. / 60.;
                game.frame(now, 1_773_975_600_000. + now);
            }
        };
        while game.opening() {
            std::thread::sleep(std::time::Duration::from_millis(5));
            run(&mut game, 1);
        }
        assert!(game.errors.is_empty(), "{:?}", game.errors);
        game.pose(&pose).unwrap();
        let held = |game: &Native| game.renderer().unwrap().between().is_some();
        run(&mut game, 8);
        assert!(game.between().is_some() && held(&game));
        game.hide(true);
        run(&mut game, 2);
        assert!(game.between().is_none() && held(&game), "still there for the trip to go on");
        let mut prefs = game.session.ui.prefs.clone();
        prefs.interpolate = false;
        game.set(prefs.clone());
        run(&mut game, 1);
        assert!(!held(&game));
        // On again, and the trip goes on.
        prefs.interpolate = true;
        game.set(prefs);
        game.with(|session, scene| scene.map(|scene| session.set_up(scene, |game, _| game.stage = Stage::On)));
        run(&mut game, 8);
        assert!(game.between().is_some());
        game.close();
        assert!(!held(&game));
    }

    /// The frames of a drive, then those of a derailment up to its report, on
    /// a picture as large as that of an iPhone 17 Pro. Also for the simulator,
    /// see docs/metal-parity/derailment.md.
    #[test]
    #[ignore = "measures"]
    fn a_derailment_costs_little() {
        let public = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../assets"));
        let window = Window { width: 402., height: 874., scale: 3. };
        let screen = Screen::new(SurfaceSource::Offscreen, (1206, 2622)).unwrap();
        let mut game = Native::new(public, "{}", window, screen.device.clone(), screen.queue.clone(), None).unwrap();
        game.resize(window, true, [62., 0., 34., 0.]);
        let pose = r#"{"route":"K1","dir":1,"station":"덕계","offset":600,"speed":100,"view":"cab","date":"2026-03-20T03:00:00Z"}"#;
        let pose: Pose = serde_json::from_str(pose).unwrap();
        let pick = pose.pick(game.session.network()).unwrap();
        game.depart(pick, Mode::Drive);
        let mut now = 0.;
        unsafe extern "C" {
            fn clock_gettime(clock: i32, out: *mut [i64; 2]) -> i32;
        }
        // Of this thread, which does not wait for other programs or the GPU.
        let worked = || {
            let mut t = [0; 2];
            // SAFETY: `struct timespec` is two 64-bit integers on Apple
            // systems, where 16 is CLOCK_THREAD_CPUTIME_ID.
            unsafe { clock_gettime(16, &mut t) };
            t[0] as f64 * 1e3 + t[1] as f64 / 1e6
        };
        let mut run = |game: &mut Native, seconds: f64| {
            let mut times = vec![];
            for _ in 0..(seconds * 60.) as usize {
                now += 1000. / 60.;
                let stage = |game: &Native| game.session.game().map(|g| g.stage == Stage::Finish);
                let (start, drawn, before, spent) = (std::time::Instant::now(), game.drawn, stage(game), worked());
                game.frame(now, 1_773_975_600_000. + now);
                let spent = worked() - spent;
                if game.drawn > drawn {
                    game.renderer().unwrap().wait();
                    times.push(start.elapsed().as_secs_f64() * 1e3);
                }
                if before == Some(false) && stage(game) == Some(true) {
                    println!("결과 창 {:.1} ms, CPU {spent:.1} ms", start.elapsed().as_secs_f64() * 1e3);
                }
            }
            times
        };
        while game.opening() {
            std::thread::sleep(std::time::Duration::from_millis(5));
            run(&mut game, 0.02);
        }
        assert!(game.errors.is_empty(), "{:?}", game.errors);
        game.pose(&pose).unwrap();
        game.session.ui.still(false);
        run(&mut game, 2.);
        let drive = run(&mut game, 8.);
        game.derail();
        let wreck = run(&mut game, 16.);
        assert_eq!(game.session.game().unwrap().stage, Stage::Finish);
        for (name, mut times) in [("주행", drive), ("탈선", wreck)] {
            let first = times[0];
            times.sort_by(f64::total_cmp);
            let at = |q: f64| times[((times.len() - 1) as f64 * q) as usize];
            let slow = times.iter().filter(|t| **t > 50.).count();
            println!("{name} {}프레임 ms: 첫 {first:.1} 중앙 {:.1} 95% {:.1} 99% {:.1} 최대 {:.1}, 50 초과 {slow}", times.len(), at(0.5), at(0.95), at(0.99), at(1.));
        }
    }
}
