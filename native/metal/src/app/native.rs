//! `--native`: the window of the game that runs without JavaScript, and
//! its replay off screen.
use super::{files, keyboard::Keyboard, menu, mouse::Mouse, pointer::Hold, screen::Screen};
use crate::{
    audio::Sound,
    host::{pose::Pose, ride_store::RideStore},
    render::SurfaceSource,
    sim::native::{Native, Request},
    wall_clock,
};
use seoul_play::{Pointer, Session};
use seoul_port::{
    game::{Key, KeyPress, Stage},
    session::Pick,
    simulation::Mode,
};
use seoul_ui::{
    desk::Window as Place,
    interface::{Element, Event, Phase},
    prefs::Prefs,
};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, Instant},
};
use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::{DeviceEvent, DeviceId, ElementState, MouseButton, MouseScrollDelta, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::PhysicalKey,
    monitor::MonitorHandle,
    window::{CursorIcon, Fullscreen, Window, WindowId},
};

/// `--native` opens the window. `--native --play file.txt` replays the file
/// off screen instead, see [`replay`]. Further options: `--size WxH`,
/// `--scale n`, `--mute`, `--prefs json` (for this run only), `--wall ms`
/// (time of day), `--depart "K3 1 옥수 drive"` and, with a replay,
/// `--hide-hud` to leave the interface out of the pictures,
/// `--sound file.wav` to keep what would be heard, `--hasty` to leave out
/// what still waits for its shader, as the window does, `--adapt` to let
/// the quality follow the speed of the replay, `--soft-rays` to see rays on
/// a GPU which is not made for them, and
/// `--ride file.json` for the trip to go on with, which a replay else does
/// not keep, and `--collect warm.json` to add the shaders used to that list.
pub fn command(args: &[String]) -> Option<Result<(), String>> {
    (args.first()? == "--native").then(|| run(&args[1..]))
}

/// Whether the files of the scene are installed.
pub fn available() -> bool {
    let data = crate::data_path("");
    data.parent().is_some_and(|public| {
        ["materials", "art/seoul", "data/service"].iter().all(|d| public.join(d).is_dir())
            && public.join("data/seoul.json").is_file()
    })
}

/// A trip that begins without the start screen.
pub struct Start {
    pub route: String,
    pub direction: i32,
    /// Station number.
    pub station: String,
    /// Departure in minutes of the day. None keeps the saved choice.
    pub minutes: Option<u16>,
    /// The key of the first view.
    pub view: Key,
}
/// The ordinary window of the application.
pub fn open(muted: bool, start: Option<Start>) -> Result<(), String> {
    let mut setup = Setup::new()?;
    setup.silent = muted;
    if let Some(start) = start {
        setup.depart = Some(format!("{} {} {}", start.route, start.direction, start.station));
        setup.minutes = start.minutes;
        setup.first = Some(start.view);
    }
    setup.restore();
    window(setup)
}

use super::measure::Pace;

struct Setup {
    public: PathBuf,
    /// Where the settings are kept. None leaves the stored ones alone.
    store: Option<PathBuf>,
    settings: String,
    /// The file of the trip to go on with, if not beside the settings.
    ride: Option<PathBuf>,
    size: (u32, u32),
    scale: f32,
    wall: f64,
    depart: Option<String>,
    minutes: Option<u16>,
    /// Pressed when the trip has begun.
    first: Option<Key>,
    silent: bool,
    /// Frames in a second of a replay, see `live::replay`.
    hz: f64,
    pace: Pace,
    /// Leave the interface out of the pictures.
    bare: bool,
    /// A phone with these parts covered: top, right, bottom and left.
    insets: Option<[f32; 4]>,
    /// A preset of names and marks for a replay, `SEOUL_NAMES`.
    names: Option<PathBuf>,
}

impl Setup {
    fn new() -> Result<Self, String> {
        if !available() {
            return Err("장면 자료가 빠져 있습니다(materials, art/seoul, data).".into());
        }
        let data = crate::data_path("");
        Ok(Self {
            public: data.parent().ok_or("자료 폴더를 찾지 못했습니다.")?.into(),
            store: crate::settings(),
            settings: String::new(),
            ride: None,
            size: (1280, 720),
            scale: 1.,
            wall: wall_clock(),
            depart: None,
            minutes: None,
            first: None,
            silent: false,
            hz: super::measure::replay_rate(),
            pace: Pace::default(),
            bare: false,
            insets: None,
            names: std::env::var_os("SEOUL_NAMES").map(Into::into),
        })
    }
    fn trips(&self) -> RideStore {
        match &self.ride {
            Some(path) => RideStore::at(Some(path.clone())),
            None => RideStore::beside(self.store.as_deref()),
        }
    }
    /// Read the stored settings.
    fn restore(&mut self) {
        let stored = self.store.as_ref().and_then(|path| std::fs::read_to_string(path).ok());
        self.settings = stored.unwrap_or_default();
    }
}

/// A picture asked for by the options in still.rs.
#[derive(Default)]
pub(super) struct Still {
    /// An entry of scripts/parity/poses.json.
    pub pose: serde_json::Map<String, serde_json::Value>,
    pub file: PathBuf,
    pub size: (u32, u32),
    /// Time of day in milliseconds. None is now.
    pub wall: Option<f64>,
    /// Without the interface.
    pub bare: bool,
    /// The start screen, or the diagram of the trip.
    pub menu: bool,
    pub map: bool,
    /// Frames to run before the picture.
    pub frames: usize,
}

pub(super) fn still(mut still: Still) -> Result<(), String> {
    let mut setup = Setup::new()?;
    (setup.store, setup.silent, setup.hz) = (None, true, 60.);
    (setup.size, setup.bare) = (still.size, still.bare);
    setup.wall = still.wall.unwrap_or(setup.wall);
    let choice = |name: &str, usual: &str| still.pose.get(name).and_then(|v| v.as_str()).unwrap_or(usual).to_string();
    setup.settings = serde_json::json!({
        "muted": true, "quality": choice("quality", "high"), "shake": false, "time": choice("time", "12:00"), "weather": choice("weather", "clear"),
    })
    .to_string();
    let mut r = Replay::new(&setup, None)?;
    super::still::station(&mut still, r.game.session.network())?;
    if still.menu {
        let dir = if still.pose.get("dir").is_some_and(|d| d == -1.) { -1 } else { 1 };
        let text = |name: &str| still.pose[name].as_str().unwrap_or_default();
        r.choose(&format!("{} {dir} {}", text("route"), text("station")))?;
        for _ in 0..30 {
            r.step();
        }
    } else {
        let pose: Pose = serde_json::from_value(still.pose.into()).map_err(|e| format!("포즈: {e}"))?;
        let pick = pose.pick(r.game.session.network())?;
        r.game.depart(pick, Mode::Drive);
        r.open()?;
        r.game.pose(&pose)?;
        r.still = still.frames == 0;
        for _ in 0..still.frames {
            r.step();
        }
        if still.frames > 0 {
            println!("{}프레임  {} m  {} km/h", still.frames, r.value("position")?, r.value("speed")?);
        }
        if still.map {
            r.press("KeyG", true)?;
            r.press("KeyG", false)?;
            for _ in 0..30 {
                r.step();
            }
        }
    }
    r.shot(&still.file)?;
    r.game.errors.pop().map_or(Ok(()), Err)
}

fn run(args: &[String]) -> Result<(), String> {
    let mut setup = Setup::new()?;
    let (mut play, mut record, mut given) = (None, None, None);
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        if arg == "--mute" {
            setup.silent = true;
            continue;
        }
        if arg == "--hide-hud" {
            setup.bare = true;
            continue;
        }
        // `Renderer::device` looks for it by itself.
        if arg == seoul_render::rays::SOFT {
            continue;
        }
        if setup.pace.flag(arg) {
            continue;
        }
        let value = rest.next().ok_or_else(|| format!("{arg} 값이 필요합니다."))?;
        match arg.as_str() {
            "--collect" => setup.pace.collect = Some(value.into()),
            "--trace" => setup.pace.trace = Some(value.into()),
            "--play" => play = Some(value),
            "--sound" => record = Some(Path::new(value)),
            "--prefs" => given = Some(value.clone()),
            "--ride" => setup.ride = Some(value.into()),
            "--depart" => setup.depart = Some(value.clone()),
            "--wall" => setup.wall = value.parse().map_err(|_| "--wall 밀리초")?,
            "--scale" => setup.scale = value.parse().ok().filter(|v| (1. ..=3.).contains(v)).ok_or("--scale 1..3")?,
            "--hz" => setup.hz = value.parse().ok().filter(|v| *v >= 1.).ok_or("--hz 프레임 수")?,
            "--insets" => {
                let sides: Option<Vec<f32>> = value.split(',').map(|v| v.parse().ok()).collect();
                setup.insets = Some(sides.and_then(|v| v.try_into().ok()).ok_or("--insets 위,오른쪽,아래,왼쪽")?);
            }
            "--size" => {
                let size = value.split_once('x').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?)));
                let fits = |(w, h): &(u32, u32)| (64..=8192).contains(w) && (64..=8192).contains(h);
                setup.size = size.filter(fits).ok_or("--size 1440x810")?;
            }
            _ => return Err(format!("--native와 함께 쓸 수 없는 옵션 {arg}")),
        }
    }
    if given.is_some() || play.is_some() {
        setup.store = None;
    }
    match given {
        Some(settings) => setup.settings = settings,
        None => setup.restore(),
    }
    match play {
        Some(file) => {
            let script = std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
            replay(&setup, &script, record)
        }
        None if record.is_some() || setup.insets.is_some() => Err("--sound와 --insets는 --play와 함께 쓰세요.".into()),
        None => window(setup),
    }
}

/// `<route> <1|-1> <station> [drive|ride] [leading car]`
fn pick(session: &Session, text: &str) -> Result<(Pick, Mode), String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let [key, dir, station, rest @ ..] = &words[..] else {
        return Err(format!("계통 방향 역 [drive|ride]: {text}"));
    };
    let line = session.network().iter().find(|l| l.code == *key).ok_or_else(|| format!("계통 없음: {key}"))?;
    let index = line.stops.iter().position(|s| s.name == *station || s.code == *station);
    let pick = Pick {
        key: line.code.clone(),
        index: index.ok_or_else(|| format!("역 없음: {station}"))?,
        dir: if *dir == "-1" { -1. } else { 1. },
        booking: None,
        vehicle: rest.get(1).unwrap_or(&"312025").to_string(),
    };
    Ok((pick, if rest.first() == Some(&"ride") { Mode::Ride } else { Mode::Drive }))
}
fn place((width, height): (u32, u32), scale: f32) -> Place {
    Place { width: width as f32, height: height as f32, scale }
}

// Replays.

/// Keep the first exact button or, failing that, the first button with this
/// prefix. Only fall back to a single enabled list with the full name.
fn push_target(elements: &[Element], name: &str) -> Option<u32> {
    let buttons = elements.iter().filter(|e| e.kind == "button" && e.label.starts_with(name));
    if let Some(button) = buttons.min_by_key(|e| e.label != name) {
        return Some(button.id);
    }
    let mut lists = elements.iter().filter(|e| e.kind == "select" && !e.disabled && e.label == name);
    let id = lists.next()?.id;
    lists.next().is_none().then_some(id)
}

struct Replay<'a> {
    game: Native,
    trips: RideStore,
    screen: Screen,
    setup: &'a Setup,
    /// Seconds.
    clock: f64,
    /// Seconds of them spent waiting for a scene. How many depends on how
    /// busy the computer is, so the time of day leaves them out.
    waited: f64,
    /// The trip stands at a pose. Menus go on.
    still: bool,
    mouse: Mouse,
    keyboard: Keyboard,
    /// Milliseconds of the trip and the recording of the scene, and until
    /// the GPU was done.
    times: [Vec<f64>; 2],
    /// Lines of `--trace`.
    rows: Vec<String>,
}
impl<'a> Replay<'a> {
    fn new(setup: &'a Setup, sound: Option<Sound>) -> Result<Self, String> {
        let place = place(setup.size, setup.scale);
        let size = [place.width, place.height].map(|v| (v * place.scale).round() as u32);
        let screen = Screen::new(SurfaceSource::Offscreen, size.into())?;
        let mut game = Native::new(&setup.public, &setup.settings, place, screen.device.clone(), screen.queue.clone(), sound)?;
        game.patient = !setup.pace.hasty;
        game.steady = !setup.pace.adapt;
        game.session.ui.patient(true);
        if let Some(insets) = setup.insets {
            game.resize(place, true, insets);
        }
        if let Some(names) = &setup.names {
            game.chosen(names);
        }
        let trips = setup.trips();
        if let Some(trip) = trips.read() {
            game.session.remember(&trip);
        }
        let mut r = Self { game, trips, screen, setup, clock: 0., waited: 0., still: false, mouse: Mouse::default(), keyboard: Keyboard::default(), times: Default::default(), rows: vec![] };
        r.step();
        Ok(r)
    }
    /// A station on the start screen: `<route> <1|-1> <station>`.
    fn choose(&mut self, text: &str) -> Result<(), String> {
        let (pick, _) = pick(&self.game.session, text)?;
        let ui = &mut self.game.session.ui;
        let route = ui.catalog().find(&pick.key).ok_or("계통 없음")?;
        let choice = ui.catalog().choose(route, Some(pick.index), if pick.dir > 0. { 1 } else { -1 });
        ui.choose(choice, true);
        Ok(())
    }
    /// With HDR on: what is brighter than white, in red, on a display with
    /// four times as much. A file cannot show it itself.
    fn shot(&mut self, file: &Path) -> Result<(), String> {
        if self.game.session.ui.prefs.hdr {
            self.game.display([4.; 2]);
        }
        self.step();
        if let Some(renderer) = self.game.renderer().filter(|r| r.peak.is_some())
            && let Some(scene) = self.game.scene()
        {
            return seoul_render::tool::save(file, [scene.width(), scene.height()], &renderer.beyond_white());
        }
        self.screen.save(self.game.scene(), file)
    }
    /// Two pictures one after the other and the one made between them:
    /// `file.before.png`, `file.png` and `file.after.png`.
    fn between(&mut self, file: &Path) -> Result<(), String> {
        self.step();
        self.screen.save(self.game.scene(), &file.with_extension("before.png"))?;
        self.step();
        let made = self.game.between().ok_or("사이의 그림이 없습니다. 달리는 중이고 `interpolate`가 켜져 있어야 합니다. 시간 방식이면 --adapt도 줍니다.")?;
        self.screen.save(Some(made), file)?;
        self.screen.save(self.game.scene(), &file.with_extension("after.png"))
    }
    fn step(&mut self) {
        let running = self.game.session.game().is_some_and(|g| g.stage == Stage::On);
        if !(self.still && running) {
            self.clock += 1. / self.setup.hz;
        }
        let start = Instant::now();
        let drawn = self.game.drawn;
        let known = self.game.renderer().map_or(0, |r| r.gpu.late());
        let patches = self.game.frame(self.clock * 1000., self.setup.wall + (self.clock - self.waited) * 1000.);
        let spent = start.elapsed().as_secs_f64() * 1e3;
        for patch in patches.iter().filter(|_| !self.setup.bare) {
            self.screen.apply(patch);
        }
        if self.game.drawn > drawn {
            self.times[0].push(spent);
            self.game.renderer().expect("it has drawn").wait();
            let spent = start.elapsed().as_secs_f64() * 1e3;
            self.times[1].push(spent);
            let [scene, record] = self.game.spent.map(|t| t.as_secs_f64() * 1e3);
            let renderer = self.game.renderer().expect("it has drawn");
            let (new, waiting) = (renderer.gpu.late().saturating_sub(known), usize::from(renderer.unfinished()));
            self.rows.push(format!("{:.3}\t{scene:.2}\t0\t{record:.2}\t{spent:.2}\t{spent:.2}\t{new}\t{waiting}\t\t", self.clock));
            if spent > 250. {
                println!("느린 화면 {:.2}초 {spent:.0} ms: 운행·장면 {scene:.0}, 기록 {record:.0}, 새 파이프라인 {new}", self.clock);
            }
        }
        if let Some(sound) = &mut self.game.sound {
            sound.advance(1. / self.setup.hz);
        }
        for request in self.game.requests() {
            match request {
                Request::Keep(trip) => {
                    let what = trip.as_ref().map_or("지움".into(), |t| format!("{}바이트", t.len()));
                    println!("{:.2}초 이어 갈 운행 {what}", self.clock);
                    self.trips.keep(trip);
                }
                request => println!("{:.2}초 {request:?}", self.clock),
            }
        }
        if self.setup.pace.real {
            super::measure::rest(start, self.setup.hz);
        }
    }
    /// Until the scene is there. The clock of the trip and the time of day
    /// stand still.
    fn open(&mut self) -> Result<(), String> {
        let start = Instant::now();
        while self.game.opening() {
            std::thread::sleep(Duration::from_millis(5));
            let before = self.clock;
            self.step();
            self.waited += self.clock - before;
        }
        let [opened, built, drawn] = self.game.took.map(|t| t.as_secs_f64() * 1e3);
        println!("장면 준비 {:.0} ms: 열기까지 {opened:.0}, 주변까지 {built:.0}, 첫 그림까지 {drawn:.0}", start.elapsed().as_secs_f64() * 1e3);
        self.game.errors.pop().map_or(Ok(()), Err)
    }
    fn press(&mut self, code: &str, down: bool) -> Result<(), String> {
        self.keyboard.read(&mut self.game, code, down)
    }
    /// What the keys of the page change, as JSON.
    fn state(&self) -> serde_json::Value {
        let ui = &self.game.session.ui;
        let mut all = serde_json::json!({
            "sheet": ui.sheet_name(), "riding": self.game.session.riding(), "muted": ui.prefs.muted, "volume": ui.prefs.volume,
            "route": ui.catalog().routes[ui.pick().route].code, "station": ui.pick().stop, "booked": ui.booked(), "scenery": ui.scenery(), "clock": self.clock * 1000., "vehicle": ui.chosen().0, "trains": ui.chosen().1, "marked": ui.marked_train(),
            "map": ui.map_look(), "scrolled": ui.scrolled(), "row": ui.ringed_row(), "time": ui.prefs.time, "light": ui.prefs.light, "weather": ui.prefs.weather, "quality": ui.prefs.quality,
            "captions": ui.prefs.captions, "offered": ui.offered().filter(|_| !self.game.session.riding()),
            "layers": [ui.prefs.terrain, ui.prefs.roads, ui.prefs.cars, ui.prefs.passengers],
            "focus": ui.ringed().map(|(name, shown)| if shown { name } else { name + " (숨음)" }),
        });
        if let Some((game, world)) = self.game.session.game().zip(self.game.world()) {
            let (s, view) = (&game.sim, &world.view);
            let turn = serde_json::from_str::<serde_json::Value>(&view.sight()).expect("it is JSON");
            let trip = serde_json::json!({
                "stage": format!("{:?}", game.stage), "rate": game.rate, "hidden": game.hidden, "view": format!("{:?}", view.mode),
                "car": view.car, "sitting": view.sitting, "phase": format!("{:?}", s.phase), "mode": format!("{:?}", s.mode),
                "notch": s.notch, "reverser": s.reverser as i32, "ato": s.ato, "autoDoors": s.auto_doors, "headlight": s.headlight,
                "foglight": s.foglight, "cutOut": s.brakes.as_ref().is_some_and(|b| b.cut_out), "position": s.position,
                "mouseLook": game.preferences.mouse_look, "fps": game.preferences.fps, "debug": game.preferences.debug, "assist": game.preferences.assist,
                "trip": [s.course.line.code, s.course.dir, s.plan.start, s.calls.len(), s.plan.service.as_ref().map_or(0., |v| v.start), s.results.len()],
                "from": s.course.stations[s.calls[0]].stop.name, "elapsed": s.elapsed, "distance": s.distance_travelled,
                "began": s.environment_start, "branches": self.game.session.branches(),
                "held": game.held_keys().iter().map(|k| format!("{k:?}")).collect::<Vec<_>>(),
                "turn": turn["turn"], "fov": turn["fov"], "offset": turn["offset"],
                "fingers": ui.fingers().map(|hud| serde_json::json!({
                    "panel": hud.sheet().map_or("".into(), |s| format!("{s:?}").to_lowercase()), "awake": hud.awake(), "grip": hud.grip(),
                    "spots": hud.spots().iter().map(|s| (&s.name, [s.area.x, s.area.y, s.area.w, s.area.h], s.enabled, s.on)).collect::<Vec<_>>(),
                })),
            });
            if let (Some(all), serde_json::Value::Object(trip)) = (all.as_object_mut(), trip) {
                all.extend(trip);
            }
        }
        all
    }
    fn click(&mut self, at: &str) -> Result<(), String> {
        let at = at.split_once(' ').and_then(|(x, y)| Some((x.parse().ok()?, y.parse().ok()?)));
        let (x, y) = at.ok_or("click x y")?;
        for phase in [Phase::Move, Phase::Down, Phase::Up] {
            self.game.event(Event::Point { phase, id: 1, x, y, touch: false });
        }
        Ok(())
    }
    /// Click a button or open a list by its name, after scrolling to it.
    fn push(&mut self, name: &str) -> Result<(), String> {
        let ui = &mut self.game.session.ui;
        let id = push_target(&ui.all_elements(), name).ok_or_else(|| format!("단추 없음: {name}"))?;
        ui.show(id);
        self.step();
        let now = self.game.session.ui.elements().into_iter().find(|e| e.id == id);
        let [x, y, w, h] = now.ok_or_else(|| format!("보이지 않음: {name}"))?.rect;
        self.click(&format!("{} {}", x + w / 2., y + h / 2.))
    }
    /// The commands of the mouse and the camera.
    fn point(&mut self, word: &str, rest: &str) -> Result<bool, String> {
        let words: Vec<&str> = rest.split_whitespace().collect();
        let number = |i: usize| words.get(i).and_then(|v| v.parse::<f64>().ok()).ok_or_else(|| format!("{word} 값이 필요함: {rest}"));
        match word {
            "move" => self.mouse.moved(&mut self.game, [number(0)? as f32, number(1)? as f32]),
            "press" | "release" => {
                let button = match rest {
                    "left" => MouseButton::Left,
                    "right" => MouseButton::Right,
                    "middle" => MouseButton::Middle,
                    _ => return Err(format!("left, right, middle: {rest}")),
                };
                self.mouse.button(&mut self.game, button, word == "press");
            }
            "double" => {
                for down in [true, false, true, false] {
                    self.mouse.button(&mut self.game, MouseButton::Left, down);
                }
            }
            "wheel" => {
                let delta = MouseScrollDelta::PixelDelta((0., -number(0)?).into());
                self.mouse.wheel(&mut self.game, delta, 1., words.get(1) == Some(&"shift"));
            }
            "pinch" => self.mouse.pinch(&mut self.game, number(0)? - 1.),
            "view" => {
                let pose: Pose = serde_json::from_value(serde_json::json!({ "view": rest })).map_err(|e| e.to_string())?;
                self.game.show(pose.camera()?);
                self.step();
            }
            "straight" => self.game.reset_view(),
            "sight" => println!("sight {}", self.game.world().ok_or("장면이 없습니다.")?.view.sight()),
            "under" => {
                let step = number(0)?.max(1.) as f32;
                let mut y = step / 2.;
                while y < self.setup.size.1 as f32 {
                    let mut row = String::new();
                    let mut x = step / 2.;
                    while x < self.setup.size.0 as f32 {
                        self.mouse.moved(&mut self.game, [x, y]);
                        row.push(if self.game.over() { '#' } else { '.' });
                        x += step;
                    }
                    println!("under {row}");
                    y += step;
                }
            }
            _ => return Ok(false),
        }
        Ok(true)
    }
    /// The mouse, or a finger on a phone. The next frame shows what it did.
    fn finger(&mut self, what: &str) -> Result<(), String> {
        let wrong = || format!("point down|move|up x y [손가락]: {what}");
        let words: Vec<&str> = what.split_whitespace().collect();
        let [kind, x, y, ref rest @ ..] = words[..] else { return Err(wrong()) };
        let id = rest.first().map_or(Ok(1), |id| id.parse().map_err(|_| wrong()))?;
        let phase = match kind {
            "down" => Phase::Down,
            "move" => Phase::Move,
            "up" => Phase::Up,
            _ => return Err(wrong()),
        };
        let [x, y] = [x.parse().map_err(|_| wrong())?, y.parse().map_err(|_| wrong())?];
        self.game.event(Event::Point { phase, id, x, y, touch: self.setup.insets.is_some() });
        Ok(())
    }
    /// What `print` and `expect` can ask for.
    fn value(&self, name: &str) -> Result<String, String> {
        let game = self.game.session.game().ok_or("운행이 없습니다.")?;
        let s = &game.sim;
        Ok(match name {
            "stage" => format!("{:?}", game.stage),
            "phase" => format!("{:?}", s.phase),
            "mode" => format!("{:?}", s.mode),
            "view" => self.game.world().map_or("None".into(), |w| format!("{:?}", w.view.mode)),
            "station" => s.current_platform().stop.name.clone(),
            "notch" => s.notch.to_string(),
            "reverser" => (s.reverser as i32).to_string(),
            "speed" => format!("{:.3}", s.velocity()),
            "position" => format!("{:.3}", s.position),
            "remaining" => format!("{:.3}", s.remaining()),
            "distance" => format!("{:.3}", s.distance_travelled),
            "buzzer" => format!("{:.3}", s.buzzer),
            "doors" => format!("{:.3}", s.doors),
            "elapsed" => format!("{:.3}", s.elapsed),
            "rate" => game.rate.to_string(),
            "stops" => s.results.len().to_string(),
            _ => return Err(format!("알 수 없는 값: {name}")),
        })
    }
    /// `<name> <=|<|>> <value>`
    fn holds(&self, text: &str) -> Result<bool, String> {
        let words: Vec<&str> = text.split_whitespace().collect();
        let [name, sign, wanted] = words[..] else { return Err(format!("이름 = 값: {text}")) };
        let found = self.value(name)?;
        let order = match (found.parse::<f64>(), wanted.parse::<f64>()) {
            (Ok(a), Ok(b)) => a.partial_cmp(&b),
            _ => Some(found.as_str().cmp(wanted)),
        };
        Ok(match sign {
            "=" => order.is_some_and(|o| o.is_eq()),
            "<" => order.is_some_and(|o| o.is_lt()),
            ">" => order.is_some_and(|o| o.is_gt()),
            _ => return Err(format!("=, <, > 중 하나: {text}")),
        })
    }
}

/// Replay a script without a window. Each line is one of
///   `depart <route> <1|-1> <station> [drive|ride] [car]`, and waits for the scene
///   `pick <route> <1|-1> <station>` on the start screen
///   `pose <file.json>` stands still at an entry of scripts/parity/poses.json
///   `begin <file.json> [ride]` sets out on the trip of such an entry and
///                      stands there
///   `go`               drives on from there, every frame with all its pieces
///                      unless the replay is `--hasty`
///   `file <path>`      answers a request for a file, and `drop <path>` is a
///                      preset which was dropped on the window
///   `rest`             the window is hidden, as when the app is left
///   `prefs <json>`     the settings of the trips from here on
///   `open`             waits for the scene of a trip that was begun by a click
///   `set <settings>`   during a trip, as the dialog does. At a pose, waits
///                      for what they bring into view
///   `run <seconds>`    at 60 frames per second
///   `key <code>`       press and release, `down <code>` / `up <code>`. Then
///                      `shift`, `super`, `control`, `alt` or `repeat`
///   `hold`             the clock of the trip stands still until `go`
///   `blur`             another window is in front
///   `derail`           an accident, 300 m further on
///   `state`            prints what the keys change
///   `click <x> <y>`    in points, `push <name>` a button or a list, wherever it is
///   `move <x> <y>`, `press` and `release <left|right|middle>`, `double` for
///                      two clicks, `wheel <points> [shift]`, `pinch <scale>`
///   `view <name>`, `straight` as after two clicks, `sight` prints where the
///                      camera was turned to, `under <step>` what is under
///                      the pointer on a grid of points
///   `point <down|move|up> <x> <y>`  a finger with `--insets t,r,b,l`, which
///                      makes the window a phone, and else the mouse
///   `until <name> = <value>`, also `<` and `>`, for up to ten minutes
///   `expect <name> = <value>` fails the replay with the line
///   `print <names>`    see `Replay::value`
///   `shot <file.png>`, `memory <label>` of this process
///   `between <file.png>` during a drive, with `interpolate` in the settings:
///                      the made picture, and the drawn ones around it
///   `spare` as on a phone with little memory left, and `relieve` only gives
///                      back what malloc keeps. Both print the time taken
///   `mark`             leaves the frames so far out of the times at the end
fn replay(setup: &Setup, script: &str, record: Option<&Path>) -> Result<(), String> {
    let mut r = Replay::new(setup, record.map(|_| Sound::offline()))?;
    let first = setup.depart.iter().map(|d| format!("depart {d}"));
    for line in first.chain(script.lines().map(str::to_string)) {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (word, rest) = line.split_once(' ').unwrap_or((line, ""));
        match word {
            "depart" => {
                let (pick, mode) = pick(&r.game.session, rest)?;
                r.game.depart(pick, mode);
                r.open()?;
            }
            "open" => r.open()?,
            "pick" => r.choose(rest)?,
            "pose" => {
                r.game.pose(&Pose::read(rest)?)?;
                r.still = true;
            }
            "begin" => {
                let (file, mode) = rest.strip_suffix(" ride").map_or((rest, Mode::Drive), |file| (file, Mode::Ride));
                let pose = Pose::read(file)?;
                let pick = pose.pick(r.game.session.network())?;
                r.game.depart(pick, mode);
                r.open()?;
                r.game.pose(&pose)?;
                r.still = true;
            }
            "go" => {
                r.still = false;
                // `pose` stopped the buttons between two colours.
                r.game.session.ui.still(false);
                r.game.complete = !setup.pace.hasty;
            }
            "prefs" => r.game.session.ui.prefs = Prefs::read(rest),
            "set" => {
                r.game.set(Prefs::read(rest));
                if r.still {
                    r.game.settle()?;
                }
            }
            "run" => {
                let seconds: f64 = rest.parse().map_err(|_| format!("run 초: {line}"))?;
                for _ in 0..(seconds * setup.hz).round().max(1.) as usize {
                    r.step();
                }
            }
            "key" => {
                r.press(rest, true)?;
                r.press(rest, false)?;
                r.step();
            }
            // A character which no key of a code gives, such as a syllable.
            "text" => {
                r.game.event(Event::Text(rest.into()));
                r.step();
            }
            "down" => r.press(rest, true)?,
            "up" => r.press(rest, false)?,
            "click" => {
                r.click(rest)?;
                r.step();
            }
            "push" => {
                r.push(rest)?;
                r.step();
            }
            "point" => r.finger(rest)?,
            "until" => {
                let mut left = 36000;
                while !r.holds(rest)? {
                    left -= 1;
                    if left == 0 {
                        return Err(format!("10분이 지나도 아님: {rest}"));
                    }
                    r.step();
                }
            }
            "expect" => {
                if !r.holds(rest)? {
                    let name = rest.split(' ').next().unwrap_or("");
                    return Err(format!("확인 실패: {rest} (지금 {})", r.value(name)?));
                }
            }
            "print" => {
                for name in rest.split_whitespace() {
                    println!("{name} = {}", r.value(name)?);
                }
            }
            "hold" => r.still = true,
            "derail" => r.game.derail(),
            // A phone is turned: its new size and what is covered then.
            "turn" => {
                let mut v = rest.split([' ', 'x', ',']).map(str::parse::<f32>);
                let [Some(Ok(width)), Some(Ok(height)), Some(Ok(top)), Some(Ok(right)), Some(Ok(bottom)), Some(Ok(left))] = std::array::from_fn(|_| v.next()) else {
                    return Err(format!("turn WxH 위,오른쪽,아래,왼쪽: {line}"));
                };
                let place = Place { width, height, scale: setup.scale };
                r.screen.resize((width * place.scale).round() as u32, (height * place.scale).round() as u32);
                r.game.resize(place, true, [top, right, bottom, left]);
            }
            // Long enough that the next tap is no double one.
            "blink" => r.game.blink(),
            // The answer to a request for a file, and a preset from outside.
            "file" => r.game.chosen(Path::new(rest)),
            "drop" => r.game.received(Path::new(rest)),
            "rest" => r.game.hide(true),
            "blur" => _ = r.game.event(Event::Blur),
            "state" => {
                r.step();
                println!("state {}", r.state());
            }
            "shot" => r.shot(Path::new(rest))?,
            "between" => r.between(Path::new(rest))?,
            "memory" => println!(
                "메모리 {rest}: {:.0} MB, 힙에서 쓰는 중 {:.0} MB",
                super::measure::footprint(),
                super::measure::heap()
            ),
            "relieve" | "spare" => {
                let before = super::measure::footprint();
                let start = std::time::Instant::now();
                if word == "spare" {
                    r.game.spare();
                } else {
                    crate::pages::relieve();
                }
                let took = start.elapsed().as_secs_f64() * 1000.;
                println!("{word}: {took:.1} ms, {before:.0} → {:.0} MB", super::measure::footprint());
            }
            "mark" => r.times.iter_mut().for_each(Vec::clear),
            _ if r.point(word, rest)? => (),
            _ => return Err(format!("알 수 없는 명령: {line}")),
        }
    }
    if let (Some(path), Some(sound)) = (record, &r.game.sound) {
        sound.save(path)?;
        println!("Saved {}", path.display());
    }
    setup.pace.keep(&r.rows)?;
    if let (Some(path), Some(renderer)) = (&setup.pace.collect, r.game.renderer()) {
        let (added, all) = seoul_render::warm::collect(renderer, path)?;
        println!("셰이더 목록: 새로 {added}, 모두 {all}");
    }
    for (name, times) in ["운행·장면·기록", "GPU 완료까지"].into_iter().zip(&mut r.times) {
        super::measure::report(name, times);
    }
    r.game.errors.pop().map_or(Ok(()), Err)
}

// The window.

struct Live {
    setup: Setup,
    trips: RideStore,
    game: Option<Native>,
    screen: Option<Screen>,
    window: Option<Arc<Window>>,
    start: Instant,
    mouse: Mouse,
    keyboard: Keyboard,
    hold: Hold,
    pointing: bool,
    typing: bool,
    /// The last drawn picture waits, as one made before it is on the screen.
    held: bool,
    monitor: Option<MonitorHandle>,
    error: Option<String>,
}

/// Keep in mind where the window is now. True if that is another place than `last`, or if `again` asks for the
/// same one: its settings may have changed. A window without a place keeps the last one.
fn settled<M: PartialEq>(last: &mut Option<M>, now: Option<M>, again: bool) -> bool {
    let new = now.is_some() && (again || now != *last);
    if new {
        *last = now;
    }
    new
}
/// Milliseconds between two pictures of a display, 60 Hz if it does not say.
fn between_refreshes(millihertz: Option<u32>) -> f64 {
    millihertz.filter(|hz| *hz > 0).map_or(1000. / 60., |hz| 1e6 / f64::from(hz))
}

/// What the window and the menu call the game.
const NAME: &str = "서울 지하철 시뮬레이터";

fn window(setup: Setup) -> Result<(), String> {
    let event_loop = EventLoop::new().map_err(|e| e.to_string())?;
    event_loop.set_control_flow(ControlFlow::Wait);
    let mut live = Live {
        trips: setup.trips(),
        setup,
        game: None,
        screen: None,
        window: None,
        start: Instant::now(),
        mouse: Mouse::default(),
        keyboard: Keyboard::default(),
        hold: Hold::default(),
        pointing: false,
        typing: false,
        held: false,
        monitor: None,
        error: None,
    };
    event_loop.run_app(&mut live).map_err(|e| e.to_string())?;
    live.error.map_or(Ok(()), Err)
}
/// Whether the system is asked to reduce motion, like the media query
/// `prefers-reduced-motion` of the web.
fn less_motion() -> bool {
    use crate::audio::apple::{Id, class, msg, pool};
    // SAFETY: both methods take no arguments, and the shared workspace lives
    // as long as the process. winit has loaded AppKit.
    pool(|| unsafe {
        let space = msg!(class("NSWorkspace\0"), "sharedWorkspace"; Id);
        !space.is_null() && msg!(space, "accessibilityDisplayShouldReduceMotion"; bool)
    })
}
/// How many times as bright as white the display can be now, and at best.
fn headroom() -> [f64; 2] {
    use crate::audio::apple::{Id, class, msg, pool};
    // SAFETY: the methods take no arguments, and this is the main thread.
    pool(|| unsafe {
        let screen = msg!(class("NSScreen\0"), "mainScreen"; Id);
        if screen.is_null() {
            return [1.; 2];
        }
        [
            msg!(screen, "maximumExtendedDynamicRangeColorComponentValue"; f64),
            msg!(screen, "maximumPotentialExtendedDynamicRangeColorComponentValue"; f64),
        ]
    })
}
/// Show a page of the web, or a file which comes with the app, in the program
/// which the player uses for it.
fn browse(link: &str, public: &Path) -> bool {
    use crate::audio::apple::{Id, NsString, class, msg, pool};
    let web = link.contains("://");
    let link = if web { link.to_owned() } else { public.join(link).display().to_string() };
    // SAFETY: both kinds of URL are made from a valid string and are null if
    // it is no address. winit has loaded AppKit.
    pool(|| unsafe {
        let Some(text) = NsString::new(&link) else { return false };
        let url = class("NSURL\0");
        let url = if web { msg!(url, "URLWithString:", text.0 => Id; Id) } else { msg!(url, "fileURLWithPath:", text.0 => Id; Id) };
        let space = msg!(class("NSWorkspace\0"), "sharedWorkspace"; Id);
        !url.is_null() && !space.is_null() && msg!(space, "openURL:", url => Id; bool)
    })
}
/// The window in points.
fn bounds(window: &Window) -> Place {
    let (size, scale) = (window.inner_size(), window.scale_factor() as f32);
    Place { width: size.width as f32 / scale, height: size.height as f32 / scale, scale }
}
impl Live {
    fn open(&mut self, el: &ActiveEventLoop) -> Result<(), String> {
        let (width, height) = self.setup.size;
        let size = el.primary_monitor().map_or(LogicalSize::new(f64::from(width), f64::from(height)), |m| {
            super::initial_size(m.size().to_logical(m.scale_factor()))
        });
        let attributes = Window::default_attributes()
            .with_title(NAME)
            .with_inner_size(size)
            .with_min_inner_size(LogicalSize::new(640., 400.));
        let window = Arc::new(el.create_window(attributes).map_err(|e| e.to_string())?);
        menu::name(NAME);
        let screen = Screen::new(SurfaceSource::Window(window.clone()), window.inner_size().into())?;
        let sound = (!self.setup.silent).then(Sound::new);
        let (device, queue) = (screen.device.clone(), screen.queue.clone());
        let mut game = Native::new(&self.setup.public, &self.setup.settings, bounds(&window), device, queue, sound)?;
        game.session.names_in(self.setup.store.as_ref().map(|p| p.with_file_name("names")));
        if let Some(trip) = self.trips.read() {
            game.session.remember(&trip);
        }
        if let Some(minutes) = self.setup.minutes {
            game.session.ui.prefs.time = format!("{:02}:{:02}", minutes / 60, minutes % 60);
        }
        if let Some(text) = self.setup.depart.take() {
            let (pick, mode) = pick(&game.session, &text)?;
            game.depart(pick, mode);
        }
        game.session.ui.still(less_motion());
        super::cadence::keep(None);
        window.request_redraw();
        (self.game, self.screen, self.window) = (Some(game), Some(screen), Some(window));
        self.pace(true);
        Ok(())
    }
    /// Follow the display that the window is on. Its rate is read only when `again` says so or the display is
    /// another one, as a window that is dragged asks at every step.
    fn pace(&mut self, again: bool) {
        let (Some(game), Some(window)) = (&mut self.game, &self.window) else { return };
        if settled(&mut self.monitor, window.current_monitor(), again) {
            let rate = self.monitor.as_ref().and_then(|m| m.refresh_rate_millihertz());
            super::cadence::keep(rate.map(|hz| f64::from(hz) / 1e3));
            game.refresh = between_refreshes(rate);
        }
    }
    /// Hide the pointer during a trip and bring it back for everything else.
    fn point(&mut self) {
        let (Some(game), Some(window)) = (&mut self.game, &self.window) else { return };
        // What the pointer has taken hold of keeps it until it lets go.
        let called = !window.has_focus() || self.keyboard.modifiers.alt_key() || self.hold.seen() && self.mouse.down();
        let Some(put) = self.hold.set(game.session.pointer(called), &**window) else { return };
        self.mouse.seen(game, self.hold.seen(), self.hold.loose(), put);
    }
    fn step(&mut self) {
        self.point();
        let (Some(game), Some(screen), Some(window)) = (&mut self.game, &mut self.screen, &self.window) else { return };
        if std::mem::take(&mut self.held) {
            screen.present(game.scene());
            window.request_redraw();
            return;
        }
        game.display(if screen.deep() { headroom() } else { [1.; 2] });
        screen.hdr(game.peak().is_some());
        for patch in game.frame(self.start.elapsed().as_secs_f64() * 1e3, wall_clock()) {
            screen.apply(&patch);
        }
        if game.scene().is_some()
            && let Some(key) = self.setup.first.take()
        {
            let press = KeyPress { key, repeat: false, shift: false, control: false, command: false };
            game.key(press, true);
            game.key(press, false);
        }
        self.held = game.between().is_some();
        screen.present(game.between().or(game.scene()));
        for request in game.requests() {
            match request {
                Request::Save(settings) => {
                    if let Some(path) = &self.setup.store {
                        let folder = path.parent().map_or(Ok(()), std::fs::create_dir_all);
                        if let Err(e) = folder.and_then(|()| std::fs::write(path, settings)) {
                            eprintln!("설정 저장: {e}");
                        }
                    }
                }
                Request::Fullscreen => {
                    let full = window.fullscreen().is_none();
                    window.set_fullscreen(full.then_some(Fullscreen::Borderless(None)));
                }
                Request::Browse(url) => {
                    if !browse(&url, &self.setup.public) {
                        game.session.ui.toast("브라우저를 열지 못했습니다.", 3100.);
                    }
                }
                Request::Keep(trip) => self.trips.keep(trip),
                Request::Haptic(_) => (),
                Request::Choose { picture } => {
                    if let Some(path) = files::choose(picture) {
                        game.chosen(&path);
                    }
                }
                Request::Export { name, bytes } => {
                    if let Some(path) = files::save(&name) {
                        let done = std::fs::write(path, bytes);
                        game.session.ui.toast(if done.is_ok() { "프리셋을 저장했습니다." } else { "프리셋을 저장하지 못했습니다." }, 3100.);
                    }
                }
            }
        }
        let ui = &game.session.ui;
        let (pointing, typing) = (ui.points(), ui.typing().is_some());
        if pointing != self.pointing {
            self.pointing = pointing;
            window.set_cursor(if pointing { CursorIcon::Pointer } else { CursorIcon::Default });
        }
        if typing != self.typing {
            self.typing = typing;
            self.keyboard.settle();
            window.set_ime_allowed(typing);
        }
        window.request_redraw();
    }
}

impl ApplicationHandler for Live {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.window.is_none()
            && let Err(e) = self.open(el)
        {
            self.error = Some(e);
            el.exit();
        }
    }
    /// Also when the system ends the app: that never returns to `window`.
    fn exiting(&mut self, _: &ActiveEventLoop) {
        if let Some(window) = &self.window {
            self.hold.set(Pointer::Shown, &**window);
        }
        if let Some(game) = &mut self.game {
            game.hide(true);
            for request in game.requests() {
                if let Request::Keep(trip) = request {
                    self.trips.keep(trip);
                }
            }
        }
        self.trips.flush();
    }
    /// The mouse without its pointer.
    fn device_event(&mut self, _: &ActiveEventLoop, _: DeviceId, event: DeviceEvent) {
        if let (DeviceEvent::MouseMotion { delta: (x, y) }, true, Some(game)) = (event, self.hold.locked(), &mut self.game) {
            game.turn([x, y]);
        }
    }
    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let Some(window) = self.window.clone() else { return };
        let Some(game) = &mut self.game else { return };
        let scale = window.scale_factor();
        match event {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::RedrawRequested => self.step(),
            WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {
                let size = window.inner_size();
                if size.width != 0 && size.height != 0 {
                    self.held = false;
                    game.resize(bounds(&window), false, [0.; 4]);
                    if let Some(screen) = &mut self.screen {
                        screen.resize(size.width, size.height);
                    }
                }
                self.pace(false);
            }
            WindowEvent::Moved(_) => self.pace(false),
            WindowEvent::Focused(false) => {
                self.mouse.forget(game);
                game.event(Event::Blur);
                self.point();
            }
            // The setting may have changed elsewhere.
            WindowEvent::Focused(true) => {
                game.session.ui.still(less_motion());
                self.pace(true);
            }
            WindowEvent::Occluded(hidden) => {
                game.hide(hidden);
                if !hidden {
                    window.request_redraw();
                }
            }
            WindowEvent::ModifiersChanged(m) => {
                self.keyboard.modifiers = m.state();
                game.session.ui.shift(self.keyboard.modifiers.shift_key());
                self.point();
            }
            // The pointer rests while only the way of the mouse counts.
            WindowEvent::CursorMoved { .. } if self.hold.locked() => (),
            WindowEvent::CursorMoved { position, .. } => {
                self.hold.inside = true;
                let at = position.to_logical::<f32>(scale);
                self.mouse.moved(game, [at.x, at.y]);
            }
            WindowEvent::DroppedFile(path) => game.received(&path),
            WindowEvent::CursorLeft { .. } => {
                self.hold.inside = false;
                game.event(Event::Leave);
            }
            WindowEvent::MouseInput { button, state, .. } => self.mouse.button(game, button, state == ElementState::Pressed),
            WindowEvent::PinchGesture { delta, .. } => self.mouse.pinch(game, delta),
            WindowEvent::MouseWheel { delta, .. } => self.mouse.wheel(game, delta, scale, self.keyboard.modifiers.shift_key()),
            WindowEvent::KeyboardInput { event, is_synthetic, .. }
                if !is_synthetic || event.state == ElementState::Released =>
            {
                if let PhysicalKey::Code(code) = event.physical_key {
                    self.keyboard.press(game, code, event.state == ElementState::Pressed, event.repeat, event.text.as_deref());
                }
            }
            WindowEvent::Ime(ime) => self.keyboard.compose(game, ime),
            _ => (),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Element, between_refreshes, push_target, settled};

    fn control(id: u32, kind: &'static str, label: &str) -> Element {
        Element { id, kind, label: label.into(), value: String::new(), rect: [0.; 4], disabled: false, on: false, hidden: false }
    }

    #[test]
    fn push_keeps_the_first_exact_button_then_the_first_prefix() {
        let controls = [
            control(1, "select", "설정"),
            control(2, "button", "설정 열기"),
            control(3, "button", "설정 바꾸기"),
            control(4, "button", "설정"),
            control(5, "button", "설정"),
        ];
        assert_eq!(push_target(&controls, "설정"), Some(4));
        assert_eq!(push_target(&controls[..3], "설정"), Some(2));
    }

    #[test]
    fn push_opens_only_one_enabled_list_by_its_full_name() {
        let controls = [
            control(1, "text", "노치 방향"),
            Element { disabled: true, ..control(2, "select", "노치 방향") },
            // An offscreen list can be scrolled into view.
            Element { hidden: true, ..control(3, "select", "노치 방향") },
            control(4, "select", "노치 방향"),
        ];
        assert_eq!(push_target(&controls[..2], "노치 방향"), None);
        assert_eq!(push_target(&controls[..3], "노치 방향"), Some(3));
        assert_eq!(push_target(&controls[..3], "노치"), None);
        assert_eq!(push_target(&controls, "노치 방향"), None);
    }

    #[test]
    fn the_rate_is_read_again_only_on_another_display() {
        let mut last = None;
        assert!(settled(&mut last, Some('a'), false));
        assert!(!settled(&mut last, Some('a'), false));
        assert!(settled(&mut last, Some('b'), false));
        // Its settings may have changed.
        assert!(settled(&mut last, Some('b'), true));
        // For a moment on none, as when one is unplugged.
        assert!(!settled(&mut last, None, true));
        assert_eq!(last, Some('b'));
    }
    #[test]
    fn a_display_that_names_no_rate_counts_as_60_hz() {
        assert!((between_refreshes(Some(120_000)) - 1000. / 120.).abs() < 1e-9);
        assert!((between_refreshes(Some(59_940)) - 1000. / 59.94).abs() < 1e-9);
        assert_eq!([None, Some(0)].map(between_refreshes), [1000. / 60.; 2]);
    }

    /// The class and its answer exist. The answer itself is the user's.
    #[test]
    fn the_setting_for_less_motion_can_be_read() {
        use crate::audio::apple::{class, sel};
        unsafe extern "C" {
            fn class_getInstanceMethod(class: crate::audio::apple::Id, name: crate::audio::apple::Id) -> *const std::ffi::c_void;
        }
        let space = class("NSWorkspace\0");
        assert!(!space.is_null());
        // SAFETY: a lookup in a class which exists.
        assert!(!unsafe { class_getInstanceMethod(space, sel("accessibilityDisplayShouldReduceMotion\0")) }.is_null());
        super::less_motion();
    }
}
