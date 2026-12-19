//! The complete game in a `CAMetalLayer`: scene, interface, operation and
//! sound, as in the macOS window. UIKit only passes on the layer, touches,
//! keys and its life cycle.
//!
//! One of two engines runs on the thread made here: the game without
//! JavaScript (`ios_play.rs`), or the web code in JavaScriptCore to compare
//! it with ([`Player`], which has a further thread for the page). UIKit's
//! main thread never waits for them, except to let the GPU finish when the
//! app leaves the screen.
#[path = "ios_play.rs"]
mod ios_play;

use super::Stage;
use crate::{
    audio::{Sound, apple},
    render::SurfaceSource,
    sim::{
        page::{Setup, wall_clock},
        worker::{Order, Update, Worker},
    },
    ui::{
        access::{Element, Field},
        event::{Comfort, Event},
        gesture::Phase,
        touch::Haptic,
    },
};
use serde::{Deserialize, Serialize};
use std::{
    ffi::{CStr, c_char, c_void},
    path::PathBuf,
    sync::{
        Arc, Condvar, Mutex, MutexGuard,
        atomic::{AtomicU32, AtomicUsize, Ordering},
        mpsc::{Sender, channel},
    },
    thread::JoinHandle,
    time::{Duration, Instant},
};

const STATE: u32 = 1;
const ELEMENTS: u32 = 2;
/// A longer gap is not made up for: the web game pauses a trip after two
/// seconds without a frame, which building a scene must not cause.
const GAP: f64 = 1.;
const KEPT: usize = 4096;

#[derive(Deserialize)]
#[serde(default)]
struct Options {
    /// Directory with the web build's public files, the bundle resources.
    resources: PathBuf,
    /// Where preferences are kept. Empty keeps them in memory.
    settings: PathBuf,
    /// The part of the web address after "?".
    query: String,
    width: u32,
    height: u32,
    scale: f64,
    /// Top, right, bottom and left in points.
    insets: [f32; 4],
    /// Play nothing, for tests.
    silent: bool,
    /// Run the web code instead of the native game, to compare them.
    web: bool,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            resources: PathBuf::new(),
            settings: PathBuf::new(),
            query: String::new(),
            width: 1,
            height: 1,
            scale: 1.,
            insets: [0.; 4],
            silent: false,
            web: false,
        }
    }
}

/// What UIKit reacts to.
#[derive(Clone, Default, PartialEq, Serialize)]
struct State {
    /// select, loading or trip. Empty until the page has started.
    screen: String,
    /// on, pause, route or finish during a trip.
    #[serde(skip_serializing_if = "Option::is_none")]
    stage: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    field: Option<Field>,
    #[serde(skip_serializing_if = "String::is_empty")]
    error: String,
    /// A page or a file of the bundle to show whenever `links` goes up.
    #[serde(skip_serializing_if = "String::is_empty")]
    link: String,
    links: u32,
}
#[derive(Default)]
struct Public {
    state: State,
    elements: Vec<Element>,
    /// Milliseconds on the page thread, to draw and until the GPU was done.
    page: Vec<f64>,
    draw: Vec<f64>,
    gpu: Vec<f64>,
    /// Seconds from the start to the first frame of the page and of a trip.
    first: [Option<f64>; 2],
    /// Milliseconds until the line was read, the surroundings were built and
    /// the first picture was drawn, for the last scene.
    open: [f64; 3],
    frames: usize,
}

#[derive(Default)]
struct Mail {
    /// Latest display time not drawn yet.
    tick: Option<f64>,
    size: Option<(u32, u32)>,
    active: bool,
    /// The drawing thread has stopped and the GPU has nothing left to do.
    idle: bool,
    quit: bool,
}

#[derive(Default)]
struct Shared {
    mail: Mutex<Mail>,
    bell: Condvar,
    rest: Condvar,
    public: Mutex<Public>,
    news: AtomicU32,
    haptic: AtomicU32,
}

/// Later calls still work after a panic on the other side.
fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}
fn keep(list: &mut Vec<f64>, ms: f64) {
    if list.len() >= KEPT {
        list.drain(..KEPT / 2);
    }
    list.push(ms);
}

impl Shared {
    fn publish(&self, what: u32) {
        self.news.fetch_or(what, Ordering::Release);
    }
    fn state(&self, change: impl FnOnce(&mut State)) {
        let mut public = lock(&self.public);
        let before = public.state.clone();
        change(&mut public.state);
        if public.state != before {
            self.publish(STATE);
        }
    }
}

pub struct App {
    shared: Arc<Shared>,
    orders: Option<Sender<Order>>,
    thread: Option<JoinHandle<()>>,
}

impl App {
    fn open(source: SurfaceSource, options: Options) -> Self {
        if !options.web {
            let (orders, inbox) = channel();
            return Self::run(orders, move |shared| {
                ios_play::Play::new(shared, source, options, inbox).map(|p| Box::new(p) as Box<dyn Engine + '_>)
            });
        }
        let size = (options.width.max(1), options.height.max(1));
        let settings = (!options.settings.as_os_str().is_empty()).then_some(options.settings);
        let mut setup = Setup::new(&options.resources, settings);
        setup.query = options.query;
        setup.touch = Some(options.insets);
        let public = setup.public.clone();
        let silent = options.silent;
        let worker = Worker::spawn(setup, (size.0, size.1, options.scale));
        Self::run(worker.orders(), move |shared| {
            let stage = Stage::new(source, size, public)?;
            let sound = (!silent).then(Sound::new);
            Ok(Box::new(Player::new(shared, stage, worker, sound)))
        })
    }
    /// `make` builds the engine on its own thread, which then runs it.
    fn run(
        orders: Sender<Order>,
        make: impl for<'a> FnOnce(&'a Shared) -> Result<Box<dyn Engine + 'a>, String> + Send + 'static,
    ) -> Self {
        let shared = Arc::new(Shared::default());
        lock(&shared.mail).active = true;
        let thread = std::thread::Builder::new()
            .name("stage".into())
            .spawn({
                let shared = shared.clone();
                move || {
                    hurry();
                    let play = || {
                        run(&shared, &mut *make(&shared)?);
                        Ok(())
                    };
                    let play = std::panic::AssertUnwindSafe(|| apple::pool(play));
                    let error = std::panic::catch_unwind(play)
                        .unwrap_or_else(|_| Err("그리기 스레드가 끝났습니다.".to_string()))
                        .err();
                    if let Some(e) = error {
                        log(&e);
                        shared.state(|s| s.error = e);
                    }
                    lock(&shared.mail).idle = true;
                    shared.rest.notify_all();
                }
            })
            .expect("stage thread");
        Self {
            shared,
            orders: Some(orders),
            thread: Some(thread),
        }
    }

    fn send(&self, order: Order) {
        if let Some(orders) = &self.orders {
            let _ = orders.send(order);
        }
    }
    fn event(&self, event: Event) {
        self.send(Order::Event(event));
    }

    fn resize(&self, width: u32, height: u32, scale: f64, insets: [f32; 4]) {
        let (width, height) = (width.max(1), height.max(1));
        self.send(Order::Insets(insets));
        self.send(Order::Size { width, height, scale });
        lock(&self.shared.mail).size = Some((width, height));
    }

    fn frame(&self, time: f64) {
        let mut mail = lock(&self.shared.mail);
        if mail.active {
            mail.tick = Some(time);
            self.shared.bell.notify_one();
        }
    }

    /// Off screen nothing may reach the GPU, so wait for what is under way.
    fn set_active(&self, active: bool) {
        // Before the last step, so that it can pause the trip.
        if !active {
            self.event(Event::Blur);
            self.event(Event::Visible(false));
        }
        {
            let mut mail = lock(&self.shared.mail);
            if mail.active == active {
                return;
            }
            mail.active = active;
            if active {
                mail.idle = false;
            } else {
                mail.tick = None;
            }
            self.shared.bell.notify_one();
        }
        if active {
            self.event(Event::Visible(true));
            return;
        }
        let mail = lock(&self.shared.mail);
        let wait = self.shared.rest.wait_timeout_while(mail, Duration::from_secs(3), |m| !m.idle && !m.active);
        if wait.is_ok_and(|(_, late)| late.timed_out()) {
            log("그리기가 3초 안에 멈추지 않았습니다.");
        }
    }
}

impl Drop for App {
    fn drop(&mut self) {
        // The page thread ends with its last sender.
        self.orders = None;
        lock(&self.shared.mail).quit = true;
        self.shared.bell.notify_one();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// What the player sees now depends on this thread: run it on a fast core.
fn hurry() {
    unsafe extern "C" {
        fn pthread_set_qos_class_self_np(class: u32, relative: i32) -> i32;
    }
    const QOS_CLASS_USER_INTERACTIVE: u32 = 0x21;
    unsafe { pthread_set_qos_class_self_np(QOS_CLASS_USER_INTERACTIVE, 0) };
}

/// What the drawing thread runs.
trait Engine {
    /// Once per display frame, with its time in seconds.
    fn step(&mut self, time: f64, size: Option<(u32, u32)>);
    /// The app leaves the screen. Afterwards the GPU has nothing to do.
    fn rest(&mut self);
}
fn run(shared: &Shared, engine: &mut dyn Engine) {
    loop {
        let (time, size) = {
            let mut mail = lock(&shared.mail);
            loop {
                if mail.quit {
                    return;
                }
                if !mail.active && !mail.idle {
                    drop(mail);
                    apple::pool(|| engine.rest());
                    mail = lock(&shared.mail);
                    // The app may have returned meanwhile.
                    if !mail.active {
                        mail.idle = true;
                        shared.rest.notify_all();
                    }
                    continue;
                }
                if mail.active && let Some(time) = mail.tick.take() {
                    break (time, mail.size.take());
                }
                mail = shared.bell.wait(mail).unwrap_or_else(|e| e.into_inner());
            }
        };
        apple::pool(|| engine.step(time, size));
    }
}

/// The web code in JavaScriptCore.
struct Player<'a> {
    shared: &'a Shared,
    stage: Stage,
    worker: Worker,
    sound: Option<Sound>,
    started: Instant,
    /// Display time of the previous frame. None after a break.
    previous: Option<f64>,
    owed: f64,
    waiting: bool,
    failed: bool,
    dirty: bool,
    /// Pictures the GPU has not finished.
    queued: Arc<AtomicUsize>,
    timings: Arc<Mutex<Vec<f64>>>,
}

impl<'a> Player<'a> {
    fn new(shared: &'a Shared, stage: Stage, worker: Worker, sound: Option<Sound>) -> Self {
        Self {
            shared,
            stage,
            worker,
            sound,
            started: Instant::now(),
            previous: None,
            owed: 0.,
            waiting: false,
            failed: false,
            dirty: true,
            queued: Arc::default(),
            timings: Arc::default(),
        }
    }

    fn hold(&self, held: bool) {
        if let Some(sound) = &self.sound {
            sound.hold(held);
        }
    }

    fn take(&mut self, update: Update) {
        self.dirty |= update.interface.is_some() || update.scene.is_some();
        self.stage.apply(&update);
        if let Some(haptic) = update.haptic {
            let kind = match haptic {
                Haptic::Step => 1,
                Haptic::Neutral => 2,
                Haptic::Emergency => 3,
            };
            self.shared.haptic.store(kind, Ordering::Release);
        }
        if let Some(sound) = &mut self.sound {
            sound.play(&update.sounds, &update.tunes);
        }
        let mut public = lock(&self.shared.public);
        keep(&mut public.page, update.spent);
        let at = self.started.elapsed().as_secs_f64();
        public.first[0].get_or_insert(at);
        if let Some(elements) = update.elements {
            public.elements = elements;
            self.shared.publish(ELEMENTS);
        }
        drop(public);
        self.shared.state(|s| {
            s.screen = update.status.screen;
            s.stage = update.status.stage;
            s.field = update.field;
        });
    }

    fn draw(&mut self) {
        let _ = self.stage.device.poll(wgpu::PollType::Poll);
        // A slow GPU would otherwise collect several pictures and show every
        // touch that much later. The next one has the latest scene anyway.
        if !self.dirty || self.queued.load(Ordering::Acquire) >= 2 {
            return;
        }
        self.dirty = false;
        let start = Instant::now();
        self.stage.present();
        self.queued.fetch_add(1, Ordering::AcqRel);
        let (queued, timings) = (self.queued.clone(), self.timings.clone());
        self.stage.queue.on_submitted_work_done(move || {
            queued.fetch_sub(1, Ordering::AcqRel);
            keep(&mut lock(&timings), start.elapsed().as_secs_f64() * 1e3);
        });
        let mut public = lock(&self.shared.public);
        keep(&mut public.draw, start.elapsed().as_secs_f64() * 1e3);
        public.gpu.append(&mut lock(&self.timings));
        if public.gpu.len() > KEPT {
            public.gpu.drain(..KEPT / 2);
        }
        public.frames += 1;
        if self.stage.shown {
            let at = self.started.elapsed().as_secs_f64();
            public.first[1].get_or_insert(at);
        }
    }
}

impl Engine for Player<'_> {
    fn rest(&mut self) {
        self.hold(true);
        self.previous = None;
        let _ = self.stage.device.poll(wgpu::PollType::wait_indefinitely());
    }

    fn step(&mut self, time: f64, size: Option<(u32, u32)>) {
        if let Some((width, height)) = size {
            self.stage.resize(width, height);
            self.dirty = true;
        }
        match self.previous.replace(time) {
            Some(before) => self.owed += (time - before).max(0.),
            None => {
                self.owed = 1. / 60.;
                self.hold(false);
            }
        }
        while let Some(update) = self.worker.poll() {
            self.waiting = false;
            match update {
                Ok(update) => self.take(update),
                Err(e) => {
                    log(&e);
                    self.failed = true;
                    self.shared.state(|s| s.error = e);
                }
            }
        }
        for call in self.sound.as_mut().map(Sound::replies).unwrap_or_default() {
            self.worker.script(call);
        }
        if self.stage.interface.needs_full() {
            self.worker.send(Order::Repaint);
        }
        if !self.waiting && !self.failed {
            let dt = std::mem::take(&mut self.owed);
            self.worker.advance(if dt > GAP { 1. / 60. } else { dt }, wall_clock());
            self.waiting = true;
        }
        self.draw();
    }
}

/// A closed stderr must not abort the app.
fn log(text: &str) {
    use std::io::Write;
    let _ = writeln!(std::io::stderr(), "화면: {text}");
}

impl Public {
    fn describe(&self) -> String {
        let spread = |list: &[f64]| {
            let mut list = list.to_vec();
            list.sort_by(f64::total_cmp);
            [0.5, 0.95, 1.].map(|q| {
                let at = ((list.len().max(1) - 1) as f64 * q) as usize;
                (list.get(at).copied().unwrap_or(0.) * 10.).round() / 10.
            })
        };
        serde_json::json!({
            "state": self.state,
            "frames": self.frames,
            "first_s": self.first,
            "open_ms": self.open.map(f64::round),
            "page_ms": spread(&self.page),
            "draw_ms": spread(&self.draw),
            "gpu_ms": spread(&self.gpu),
        })
        .to_string()
    }
}

// ---- C ABI ----

unsafe fn text(s: *const c_char) -> Option<String> {
    if s.is_null() {
        return None;
    }
    unsafe { CStr::from_ptr(s) }.to_str().ok().map(str::to_owned)
}
/// Copies `text` and a NUL when both fit; returns the length either way.
unsafe fn give(text: &str, buf: *mut c_char, cap: usize) -> usize {
    if !buf.is_null() && text.len() < cap {
        unsafe {
            std::ptr::copy_nonoverlapping(text.as_ptr(), buf.cast(), text.len());
            *buf.add(text.len()) = 0;
        }
    }
    text.len()
}
/// Panics never cross the boundary.
fn guard<T>(default: T, f: impl FnOnce() -> T) -> T {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or(default)
}
unsafe fn with<T>(app: *const App, default: T, f: impl FnOnce(&App) -> T) -> T {
    match unsafe { app.as_ref() } {
        Some(app) => guard(default, || f(app)),
        None => default,
    }
}

/// # Safety
/// `layer` is NULL (draws nowhere) or a live `CAMetalLayer *` which outlives
/// the app; `options` is NUL-terminated UTF-8.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn seoul_metal_app_create(layer: *mut c_void, options: *const c_char) -> *mut App {
    let options = unsafe { text(options) };
    let options = match serde_json::from_str::<Options>(options.as_deref().unwrap_or("")) {
        Ok(options) => options,
        Err(e) => {
            log(&format!("시작 옵션: {e}"));
            return std::ptr::null_mut();
        }
    };
    let source = unsafe { SurfaceSource::metal_layer(layer) }.unwrap_or(SurfaceSource::Offscreen);
    guard(std::ptr::null_mut(), || {
        if cfg!(target_os = "ios") {
            crate::set_resource_dir(options.resources.clone());
        }
        Box::into_raw(Box::new(App::open(source, options)))
    })
}

/// # Safety
/// `app` is NULL or a handle which is not used again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn seoul_metal_app_destroy(app: *mut App) {
    if !app.is_null() {
        guard((), || drop(unsafe { Box::from_raw(app) }));
    }
}

/// # Safety
/// `app` is NULL or a live handle, here and below.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn seoul_metal_app_resize(
    app: *const App,
    width_px: u32,
    height_px: u32,
    scale: f32,
    top: f32,
    left: f32,
    bottom: f32,
    right: f32,
) {
    let scale = if scale.is_finite() && scale > 0. { f64::from(scale) } else { 1. };
    unsafe { with(app, (), |a| a.resize(width_px, height_px, scale, [top, right, bottom, left])) }
}

/// # Safety
/// See above.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn seoul_metal_app_frame(app: *const App, timestamp_s: f64) {
    unsafe { with(app, (), |a| a.frame(timestamp_s)) }
}

/// # Safety
/// See above.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn seoul_metal_app_set_active(app: *const App, active: bool) {
    unsafe { with(app, (), |a| a.set_active(active)) }
}

/// # Safety
/// See above.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn seoul_metal_app_touch(app: *const App, phase: u32, id: u32, x_pt: f32, y_pt: f32, seconds: f64) {
    let phase = match phase {
        0 => Phase::Down,
        1 => Phase::Move,
        2 => Phase::Up,
        _ => Phase::Cancel,
    };
    let event = Event::Touch { phase, id, x: x_pt, y: y_pt, seconds };
    unsafe { with(app, (), |a| a.event(event)) }
}

/// # Safety
/// See above.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn seoul_metal_app_wheel(app: *const App, x_pt: f32, y_pt: f32, dx_pt: f32, dy_pt: f32) {
    let [x, y, dx, dy] = [x_pt, y_pt, dx_pt, dy_pt].map(f64::from);
    unsafe { with(app, (), |a| a.event(Event::Wheel { x, y, dx, dy, modifiers: 0 })) }
}

/// # Safety
/// See above; `characters` is NULL or NUL-terminated UTF-8.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn seoul_metal_app_key(
    app: *const App,
    hid_usage: u16,
    characters: *const c_char,
    pressed: bool,
    modifiers: u32,
) -> bool {
    let Some(key) = crate::ios::hid_key(hid_usage) else {
        return false;
    };
    // winit's names are those of KeyboardEvent.code.
    let code = format!("{key:?}");
    let characters = unsafe { text(characters) }.unwrap_or_default();
    let name = key_name(&code, &characters);
    let event = Event::Key {
        code,
        name,
        down: pressed,
        repeat: false,
        modifiers: (modifiers & 15) as u8,
    };
    unsafe { with(app, (), |a| a.event(event)) };
    true
}
/// KeyboardEvent.key.
fn key_name(code: &str, characters: &str) -> String {
    match code {
        "Space" => " ".into(),
        "NumpadEnter" => "Enter".into(),
        _ if code.starts_with("Arrow")
            || matches!(code, "Enter" | "Escape" | "Tab" | "Backspace" | "Delete" | "Home" | "End" | "PageUp" | "PageDown") =>
        {
            code.into()
        }
        _ if characters.chars().any(char::is_control) => String::new(),
        _ => characters.into(),
    }
}

/// # Safety
/// See above; `value` is NUL-terminated UTF-8.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn seoul_metal_app_set_field(app: *const App, value: *const c_char) {
    if let Some(value) = unsafe { text(value) } {
        unsafe { with(app, (), |a| a.event(Event::Replace(value))) }
    }
}

/// # Safety
/// See above.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn seoul_metal_app_end_editing(app: *const App) {
    unsafe { with(app, (), |a| a.event(Event::Done)) }
}

/// # Safety
/// See above.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn seoul_metal_app_describe(app: *const App, on: bool) {
    unsafe { with(app, (), |a| a.send(Order::Describe(on))) }
}

/// # Safety
/// See above.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn seoul_metal_app_set_comfort(app: *const App, still: bool, steady: bool, contrast: bool) {
    unsafe { with(app, (), |a| a.event(Event::Comfort(Comfort { still, steady, contrast }))) }
}

/// # Safety
/// See above.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn seoul_metal_app_haptic(app: *const App) -> u32 {
    unsafe { with(app, 0, |a| a.shared.haptic.swap(0, Ordering::Acquire)) }
}

/// # Safety
/// See above.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn seoul_metal_app_news(app: *const App) -> u32 {
    unsafe { with(app, 0, |a| a.shared.news.swap(0, Ordering::Acquire)) }
}

/// # Safety
/// See above; `buf` is NULL or writable for `cap` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn seoul_metal_app_state_json(app: *const App, buf: *mut c_char, cap: usize) -> usize {
    let json = unsafe { with(app, String::new(), |a| lock(&a.shared.public).describe()) };
    unsafe { give(&json, buf, cap) }
}

/// # Safety
/// See above.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn seoul_metal_app_elements_json(app: *const App, buf: *mut c_char, cap: usize) -> usize {
    let json = unsafe {
        with(app, String::new(), |a| {
            serde_json::to_string(&lock(&a.shared.public).elements).unwrap_or_default()
        })
    };
    unsafe { give(&json, buf, cap) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;
    use std::ffi::CString;

    struct Phone(*mut App, f64);
    impl Phone {
        fn new(web: bool) -> Self {
            let options = serde_json::json!({
                "resources": crate::sim::page::tests::public(),
                "query": "route=K3&station=옥수&dir=1",
                "width": 603, "height": 1311, "scale": 1.5,
                "insets": [59., 0., 34., 0.], "silent": true, "web": web,
            });
            let options = CString::new(options.to_string()).unwrap();
            let app = unsafe { seoul_metal_app_create(std::ptr::null_mut(), options.as_ptr()) };
            assert!(!app.is_null());
            unsafe { seoul_metal_app_describe(app, true) };
            Self(app, 0.)
        }
        fn json(&self, get: unsafe extern "C" fn(*const App, *mut c_char, usize) -> usize) -> Value {
            let size = unsafe { get(self.0, std::ptr::null_mut(), 0) };
            let mut buf = vec![0u8; size + 4096];
            unsafe { get(self.0, buf.as_mut_ptr().cast(), buf.len()) };
            let text = CStr::from_bytes_until_nul(&buf).unwrap();
            serde_json::from_slice(text.to_bytes()).unwrap()
        }
        fn state(&self) -> Value {
            self.json(seoul_metal_app_state_json)["state"].clone()
        }
        fn frame(&mut self) {
            self.1 += 1. / 60.;
            unsafe { seoul_metal_app_frame(self.0, self.1) };
            std::thread::sleep(Duration::from_millis(4));
        }
        /// Centre of the element with this label.
        fn find(&self, label: &str) -> Option<[f32; 2]> {
            let list = self.json(seoul_metal_app_elements_json);
            let found = list.as_array()?.iter().find(|e| {
                e["kind"] != "text" && e["label"].as_str().is_some_and(|l| l.contains(label))
            })?;
            let r: Vec<f32> = found["rect"].as_array()?.iter().map(|v| v.as_f64().unwrap() as f32).collect();
            Some([r[0] + r[2] / 2., r[1] + r[3] / 2.])
        }
        fn until(&mut self, what: &str, done: impl Fn(&Self) -> bool) {
            let start = Instant::now();
            while !done(self) {
                // Unsigned test binaries run without the JIT. A trip then takes
                // minutes to open on a busy machine.
                assert!(start.elapsed().as_secs() < 900, "{what}: {}", self.state());
                self.frame();
            }
        }
        fn touch(&self, phase: u32, [x, y]: [f32; 2]) {
            unsafe { seoul_metal_app_touch(self.0, phase, 1, x, y, self.1) }
        }
        fn tap(&mut self, label: &str) {
            self.until(label, |p| p.find(label).is_some());
            let at = self.find(label).unwrap();
            self.touch(0, at);
            self.frame();
            self.touch(2, at);
        }
    }
    impl Drop for Phone {
        fn drop(&mut self) {
            unsafe { seoul_metal_app_destroy(self.0) }
        }
    }

    #[test]
    fn a_finger_starts_and_pauses_a_trip() {
        drive(Phone::new(false));
    }
    #[test]
    fn the_web_code_behaves_the_same() {
        drive(Phone::new(true));
    }
    fn drive(mut phone: Phone) {
        phone.until("선택 화면", |p| p.state()["screen"] == "select");
        phone.tap("직접 운전");
        phone.until("운행", |p| p.state()["screen"] == "trip" && p.state()["stage"] == "on");
        phone.until("레버", |p| p.find("메뉴").is_some());
        unsafe { seoul_metal_app_set_comfort(phone.0, true, true, true) };
        phone.tap("비상");
        let drawn = |p: &Phone| p.json(seoul_metal_app_state_json)["frames"].as_u64().unwrap();
        let from = drawn(&phone);
        phone.until("열 장", |p| drawn(p) >= from + 10);
        assert_eq!(unsafe { seoul_metal_app_haptic(phone.0) }, 0, "짧게 누르면 안내만 한다");
        let at = phone.find("비상").unwrap();
        phone.touch(0, at);
        phone.until("비상제동의 진동", |p| unsafe { seoul_metal_app_haptic(p.0) } == 3);
        phone.touch(2, at);
        // Leaving the app pauses the trip and stops the drawing.
        unsafe { seoul_metal_app_set_active(phone.0, false) };
        let frames = phone.json(seoul_metal_app_state_json)["frames"].clone();
        phone.frame();
        phone.frame();
        assert_eq!(phone.json(seoul_metal_app_state_json)["frames"], frames);
        unsafe { seoul_metal_app_set_active(phone.0, true) };
        phone.until("일시정지", |p| p.state()["stage"] == "pause");
        phone.tap("계속 운행");
        phone.until("재개", |p| p.state()["stage"] == "on");
        println!("{}", phone.json(seoul_metal_app_state_json));
    }

    #[test]
    fn a_scene_waits_for_the_app_to_return() {
        let mut phone = Phone::new(false);
        phone.until("선택 화면", |p| p.state()["screen"] == "select");
        phone.tap("직접 운전");
        phone.until("장면 준비", |p| p.state()["screen"] == "loading");
        unsafe { seoul_metal_app_set_active(phone.0, false) };
        assert!(lock(&unsafe { &*phone.0 }.shared.mail).idle, "GPU를 놓지 않았다");
        std::thread::sleep(Duration::from_secs(5));
        unsafe { seoul_metal_app_set_active(phone.0, true) };
        phone.until("운행", |p| p.state()["screen"] == "trip");
    }

    #[test]
    fn names_keys_as_a_browser_does() {
        assert_eq!(key_name("Space", " "), " ");
        assert_eq!(key_name("ArrowUp", "UIKeyInputUpArrow"), "ArrowUp");
        assert_eq!(key_name("KeyW", "w"), "w");
        assert_eq!(key_name("Enter", "\r"), "Enter");
        assert_eq!(key_name("KeyC", "\u{3}"), "");
    }
}
