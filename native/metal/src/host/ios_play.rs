//! The game behind the iOS view: passes what UIKit sends
//! to `sim::native` and tells it what changed.
use super::{ELEMENTS, Engine, GAP, Meter, Options, Shared, State, ios_fault, keep, lock, log};
use crate::{
    app::screen::Screen,
    audio::Sound,
    host::{low_memory::{self, LowMemory}, ride_store::RideStore},
    render::SurfaceSource,
    sim::{
        beat::{Beat, Turn},
        native::{Native, Request},
        order::Order,
        pace,
    },
    ui::{access, event, touch},
    wall_clock,
};
use seoul_play::Held;
use seoul_port::game::Stage;
use seoul_ui::{
    desk::Window,
    interface::{Event, Phase, TypingKind},
    touch::Screen as Panel,
};
use std::{
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
        mpsc::Receiver,
    },
    time::Instant,
};

pub struct Play<'a> {
    shared: &'a Shared,
    game: Native,
    screen: Screen,
    inbox: Receiver<Order>,
    /// File of the settings, if they are kept.
    store: PathBuf,
    trips: RideStore,
    low: LowMemory,
    /// The system has asked for memory since the last step.
    warned: bool,
    insets: [f32; 4],
    comfort: event::Comfort,
    describe: bool,
    started: Instant,
    previous: Option<f64>,
    /// Milliseconds of the trip. Stands still while the app is away.
    clock: f64,
    /// Time of the step under way, and where the clock will be then. The
    /// touches it receives are told by them when they were made.
    mark: Option<(f64, f64)>,
    /// The state of the sound as shown, and the clock when it was read.
    sound: (String, f64),
    dirty: bool,
    drawn: usize,
    /// Which picture is due, while every other one is made.
    beat: Beat,
    queued: Arc<AtomicUsize>,
    timings: Arc<Mutex<Vec<f64>>>,
}

fn window(width: u32, height: u32, scale: f64) -> Window {
    let scale = scale as f32;
    Window { width: width as f32 / scale, height: height as f32 / scale, scale }
}

impl<'a> Play<'a> {
    pub fn new(shared: &'a Shared, source: SurfaceSource, options: Options, inbox: Receiver<Order>) -> Result<Self, String> {
        let size = (options.width.max(1), options.height.max(1));
        let mut screen = Screen::new(source, size)?;
        if options.measure {
            screen.measure();
            lock(&shared.public).meter = Some(Meter::default());
        }
        ios_fault::watch_device(&screen.device);
        let sound = (!options.silent).then(Sound::new);
        let settings = std::fs::read_to_string(&options.settings).unwrap_or_default();
        let place = window(size.0, size.1, options.scale);
        let (device, queue) = (screen.device.clone(), screen.queue.clone());
        let mut game = Native::new(&options.resources, &settings, place, device, queue, sound)?;
        game.resize(place, true, options.insets);
        choose(&mut game, &options.query);
        let kept = Some(&options.settings).filter(|p| !p.as_os_str().is_empty());
        game.session.names_in(kept.map(|p| p.with_file_name("names")));
        let trips = RideStore::beside(Some(&options.settings));
        if let Some(trip) = trips.read() {
            game.session.remember(&trip);
        }
        let low = LowMemory::beside(&options.settings);
        game.session.ui.low_memory.clone_from(&low.before);
        Ok(Self {
            shared,
            game,
            screen,
            inbox,
            store: options.settings,
            trips,
            low,
            warned: false,
            insets: options.insets,
            comfort: Default::default(),
            describe: false,
            started: Instant::now(),
            previous: None,
            clock: 0.,
            mark: None,
            sound: (String::new(), f64::NEG_INFINITY),
            dirty: true,
            drawn: 0,
            beat: Beat::default(),
            queued: Arc::default(),
            timings: Arc::default(),
        })
    }

    /// The trip and the device, for [`ios_fault`].
    fn about(&self) -> String {
        let (ui, device) = (&self.game.session.ui, &self.screen.device);
        let pick = ui.pick();
        let info = device.adapter_info();
        format!(
            "{} · 역 {} · 방향 {} · 열차 {}\n{:?}\n{} · {:?} · 텍스처 {} · 버퍼 {} MB",
            ui.catalog().routes[pick.route].code, pick.stop, pick.way, ui.train().unwrap_or("자유 운행"), ui.prefs,
            info.name, device.features(), device.limits().max_texture_dimension_2d, device.limits().max_buffer_size >> 20,
        )
    }

    fn receive(&mut self) {
        while let Ok(order) = self.inbox.try_recv() {
            match order {
                Order::Event(event) => self.event(event),
                Order::Insets(insets) => self.insets = insets,
                Order::Size { width, height, scale } => {
                    self.game.resize(window(width, height, scale), true, self.insets);
                    self.dirty = true;
                }
                Order::Audible(on) => self.game.call(!on),
                Order::LowMemory => self.warned = true,
                Order::Keyboard(height) => self.game.session.ui.cover(height),
                Order::Headroom(room) => {
                    self.game.display(if self.screen.deep() { room } else { [1.; 2] });
                    self.dirty = true;
                }
                Order::Show(element) => {
                    self.game.session.ui.show(element);
                    self.dirty = true;
                }
                Order::File { path, asked } => {
                    if asked { self.game.chosen(&path) } else { self.game.received(&path) }
                    self.dirty = true;
                }
                Order::Describe(on) => {
                    self.describe = on;
                    self.dirty = true;
                }
            }
        }
    }
    fn event(&mut self, event: event::Event) {
        use event::Event as In;
        let game = &mut self.game;
        match event {
            In::Touch { phase, id, x, y, seconds } => {
                let phase = match phase {
                    event::Phase::Down => Phase::Down,
                    event::Phase::Move => Phase::Move,
                    event::Phase::Up => Phase::Up,
                    event::Phase::Cancel => Phase::Cancel,
                };
                if let Some((time, clock)) = self.mark {
                    game.session.ui.moment(clock + (seconds - time) * 1e3);
                }
                game.event(Event::Point { phase, id: id.into(), x, y, touch: true });
            }
            In::Wheel { x, y, dx, dy, modifiers } => {
                game.wheel([x as f32, y as f32], [dx as f32, dy as f32], modifiers & 1 != 0);
            }
            In::Key { code, down, repeat, modifiers, .. } => {
                game.press(&code, down, Held { repeat, shift: modifiers & 1 != 0, control: modifiers & 2 != 0, command: modifiers & 12 != 0, system: modifiers & 8 != 0 });
            }
            In::Text(text) => _ = game.event(Event::Text(text)),
            In::Compose(text) => _ = game.event(Event::Compose(text)),
            In::Replace(text) => _ = game.event(Event::Replace(text)),
            In::Done | In::Blur => _ = game.event(Event::Blur),
            In::Visible(on) => game.hide(!on),
            In::Comfort(comfort) => {
                self.comfort = comfort;
                self.dirty = true;
            }
        }
    }
    /// The controls of the trip are made anew with every trip and size.
    fn comfort(&mut self) {
        let event::Comfort { still, steady, contrast } = self.comfort;
        self.game.session.ui.still(still);
        if let Some(hud) = self.game.session.ui.small() {
            (hud.still, hud.steady) = (still, steady);
            if hud.screen().contrast != contrast {
                hud.resize(Panel { contrast, ..hud.screen() });
            }
        }
    }

    /// Little is left: let go of memory, and note where that was.
    fn spare(&mut self) {
        let warned = std::mem::take(&mut self.warned);
        if self.low.due(self.clock, warned, pace::left) {
            let facts = self.game.session.facts();
            let place = format!("{} {}", facts.line, facts.station);
            // Before anything is tried: the app may end at any moment.
            self.low.tell(&low_memory::line(wall_clock(), &self.game.session.ui.app, &place, pace::footprint(), pace::left()));
            self.game.spare();
        }
    }
    fn requests(&mut self) {
        for request in self.game.requests() {
            match request {
                Request::Save(settings) if !self.store.as_os_str().is_empty() => {
                    let folder = self.store.parent().map_or(Ok(()), std::fs::create_dir_all);
                    if let Err(e) = folder.and_then(|()| std::fs::write(&self.store, settings)) {
                        log(&format!("설정 저장: {e}"));
                    }
                }
                Request::Keep(trip) => self.trips.keep(trip),
                Request::Haptic(notch) => {
                    let kind = match touch::haptic(notch) {
                        touch::Haptic::Step => 1,
                        touch::Haptic::Neutral => 2,
                        touch::Haptic::Emergency => 3,
                    };
                    self.shared.haptic.store(kind, Ordering::Release);
                }
                Request::Browse(link) => self.shared.state(|s| {
                    s.link = link;
                    s.links += 1;
                }),
                Request::Choose { picture } => self.shared.state(|s| {
                    s.file = if picture { "picture" } else { "preset" }.into();
                    s.files += 1;
                }),
                Request::Export { name, bytes } => {
                    let path = std::env::temp_dir().join(name);
                    match std::fs::write(&path, bytes) {
                        Ok(()) => self.shared.state(|s| {
                            s.file = path.to_string_lossy().into_owned();
                            s.files += 1;
                        }),
                        Err(_) => self.game.session.ui.toast("프리셋을 저장하지 못했습니다.", 3100.),
                    }
                }
                // An app always fills its window here.
                Request::Save(_) | Request::Fullscreen => (),
            }
        }
    }
    fn publish(&mut self, changed: bool) {
        let session = &self.game.session;
        let (screen, stage) = if session.riding() {
            let stage = match session.game().map(|g| g.stage) {
                Some(Stage::Pause) => "pause",
                Some(Stage::Route) => "route",
                Some(Stage::Finish) => "finish",
                _ => "on",
            };
            ("trip", Some(stage))
        } else {
            (if self.game.opening() { "loading" } else { "select" }, None)
        };
        let field = session.ui.typing().map(|t| access::Field {
            kind: match t.kind {
                TypingKind::Time => "time",
                TypingKind::Query => "search",
                TypingKind::Name => "text",
            }
            .into(),
            value: t.value,
            rect: t.rect,
        });
        if self.clock - self.sound.1 >= 1000. {
            // Also for the tests, which cannot hear anything.
            let shown = crate::audio::hushed() || session.game().is_some_and(|g| g.preferences.debug);
            let sound = self.game.sound.as_ref().filter(|_| shown).map(Sound::describe);
            self.sound = (sound.unwrap_or_default(), self.clock);
        }
        let sound = &self.sound.0;
        self.shared.state(|s: &mut State| {
            if s.sound != *sound {
                s.sound.clone_from(sound);
            }
            if s.screen != screen {
                s.screen = screen.into();
            }
            if s.stage.as_deref() != stage {
                s.stage = stage.map(Into::into);
            }
            s.field = field;
            if s.turn != session.ui.prefs.turn {
                s.turn.clone_from(&session.ui.prefs.turn);
            }
        });
        if self.describe && changed {
            let list = session.ui.all_elements().into_iter().map(|e| access::Element {
                id: e.id,
                kind: e.kind,
                label: e.label,
                value: e.value,
                rect: e.rect,
                disabled: e.disabled,
                on: e.on,
                hidden: e.hidden,
            });
            let list: Vec<_> = list.collect();
            let mut public = lock(&self.shared.public);
            if public.elements != list {
                public.elements = list;
                drop(public);
                self.shared.publish(ELEMENTS);
            }
        }
    }

    fn present(&mut self) {
        let start = Instant::now();
        // The picture between comes first, the drawn one at the next refresh.
        self.screen.present(self.game.between().or(self.game.scene()));
        self.queued.fetch_add(1, Ordering::AcqRel);
        let (queued, timings) = (self.queued.clone(), self.timings.clone());
        self.screen.queue.on_submitted_work_done(move || {
            queued.fetch_sub(1, Ordering::AcqRel);
            keep(&mut lock(&timings), start.elapsed().as_secs_f64() * 1e3);
        });
        let mut public = lock(&self.shared.public);
        keep(&mut public.draw, start.elapsed().as_secs_f64() * 1e3);
        for ms in std::mem::take(&mut *lock(&self.timings)) {
            keep(&mut public.gpu, ms);
        }
        if let Some(meter) = &mut public.meter {
            let shown = self.screen.interface.clock.as_mut().and_then(|c| c.spans.replace(vec![])).unwrap_or_default();
            let waits = self.screen.waits.iter_mut().flat_map(std::mem::take);
            meter.add(self.game.scenes(), shown, waits.map(|(at, ms)| [at.duration_since(self.started).as_secs_f64() * 1e3, ms]));
            meter.size = self.game.renderer().map_or([0; 2], |r| r.size());
            (meter.refresh, meter.between) = (self.beat.refresh, self.game.making);
        }
        public.frames += 1;
        // Only a trip under way draws all the time.
        let moving = self.game.session.game().is_some_and(|g| g.stage == Stage::On) && self.game.scene().is_some();
        if moving { public.late.picture() } else { public.late.rest() }
        public.open = self.game.took.map(|t| t.as_secs_f64() * 1e3);
        let at = self.started.elapsed().as_secs_f64();
        public.first[0].get_or_insert(at);
        if self.game.scene().is_some() {
            public.first[1].get_or_insert(at);
        }
    }
}

impl Engine for Play<'_> {
    fn step(&mut self, time: f64, size: Option<(u32, u32)>) {
        if let Some((width, height)) = size {
            self.screen.resize(width, height);
            self.dirty = true;
            self.beat.drop_held();
        }
        let doubles = self.game.doubles();
        self.shared.rate.store(if doubles { 120 } else { 60 }, Ordering::Relaxed);
        if doubles || self.beat.held() {
            match self.beat.tick(time * 1e3) {
                Turn::Step => (),
                Turn::Show => return self.screen.present_late(self.game.scene(), self.beat.least()),
                Turn::Rest => return,
            }
        }
        self.game.refresh = self.beat.refresh;
        self.game.away(false);
        let dt = self.previous.map_or(1. / 60., |before| (time - before).max(0.));
        let clock = self.clock + if dt > GAP { 1. / 60. } else { dt } * 1e3;
        self.mark = Some((time, clock));
        self.receive();
        let _ = self.screen.device.poll(wgpu::PollType::Poll);
        // A slow GPU would otherwise collect pictures and show every touch
        // that much later. The time is made up for in the next step.
        if self.queued.load(Ordering::Acquire) >= 2 {
            return;
        }
        (self.previous, self.clock) = (Some(time), clock);
        self.comfort();
        self.spare();
        let start = Instant::now();
        let patches = self.game.frame(self.clock, wall_clock());
        self.beat.cpu = start.elapsed().as_secs_f64() * 1e3;
        keep(&mut lock(&self.shared.public).page, self.beat.cpu);
        self.screen.hdr(self.game.peak().is_some());
        for patch in &patches {
            self.screen.apply(patch);
        }
        while let Some(error) = self.game.errors.pop() {
            let error = ios_fault::explain(&error, &self.about());
            log(&error);
            self.shared.state(|s| (s.fault, s.faults) = (error, s.faults + 1));
        }
        self.requests();
        self.publish(!patches.is_empty() || self.dirty);
        if !patches.is_empty() || self.dirty || self.game.drawn != self.drawn {
            (self.dirty, self.drawn) = (false, self.game.drawn);
            self.present();
        }
        self.beat.done(time * 1e3, self.game.between().is_some());
    }
    /// A scene that is being made goes on when the app is back.
    fn rest(&mut self) {
        // Closed already if the app came back too briefly for a step. What
        // follows may wait for the GPU, and only this thread opens the gate.
        self.game.away(false);
        self.mark = None;
        self.receive();
        self.requests();
        // The app may be ended without a word from here on.
        self.trips.flush();
        self.game.away(true);
        self.previous = None;
        self.beat = Beat::default();
        self.dirty = true;
        let _ = self.screen.device.poll(wgpu::PollType::wait_indefinitely());
    }
}

impl Drop for Play<'_> {
    /// A thread that waits with a scene could not end.
    fn drop(&mut self) {
        self.game.away(false);
    }
}

/// `route=K3&station=옥수&dir=1`, as in the address of the web edition.
fn choose(game: &mut Native, query: &str) {
    let value = |name: &str| query.split('&').find_map(|p| p.strip_prefix(name)?.strip_prefix('='));
    let ui = &mut game.session.ui;
    let Some(route) = value("route").and_then(|code| ui.catalog().find(code)) else { return };
    let stops = &ui.catalog().routes[route].stops;
    let stop = value("station").and_then(|name| stops.iter().position(|s| s.name == name || s.code == name));
    let way = if value("dir") == Some("-1") { -1 } else { 1 };
    let pick = ui.catalog().choose(route, stop, way);
    ui.choose(pick, true);
}
