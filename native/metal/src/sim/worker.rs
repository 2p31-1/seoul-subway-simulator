//! The page, the web scene and the interface on a thread of their own.
//!
//! Building a new stretch of track takes tens of milliseconds. The window
//! keeps drawing the previous scene meanwhile and the elapsed time is made
//! up for in the next step. Every update is a difference, so the window has
//! to apply all of them, in order.
use super::{order::Order, page::{Page, Setup, Status}};
use crate::ui::{
    access,
    event::{Comfort, Event},
    gesture::Touches,
    touch::Haptic,
    touch_link::Link,
    view::{self, Patch, View},
};
use serde_json::Value;
use std::{
    sync::mpsc::{Receiver, Sender, channel},
    thread::JoinHandle,
};

// The iOS view reads all of it, the window only a part.
#[cfg_attr(not(target_os = "ios"), allow(dead_code))]
#[derive(Default)]
pub struct Update {
    pub status: Status,
    pub scene: Option<Vec<u8>>,
    pub interface: Option<Patch>,
    /// Parts of the picture which follow, with the native controls.
    pub controls: Vec<Patch>,
    /// Messages for the sound mixer and the speech service.
    pub sounds: Vec<Value>,
    /// Samples of the melodies among them.
    pub tunes: crate::audio::Tunes,
    pub cursor: String,
    /// A text field has the focus.
    pub typing: bool,
    pub fullscreen: bool,
    /// The same, as the system keyboard needs it.
    pub field: Option<access::Field>,
    /// After `Order::Describe`, when something changed.
    pub elements: Option<Vec<access::Element>>,
    pub haptic: Option<Haptic>,
    pub answer: Option<String>,
    /// Milliseconds the step took on the worker.
    pub spent: f64,
    /// Millions of instructions and cycles of the worker in it. Other programs
    /// which take the processor away do not add to these.
    pub work: [f64; 2],
}

/// Instructions and cycles of this thread so far. For measurements only: the
/// call is not a public one, and nothing of this file is in a release.
fn counts() -> [u64; 2] {
    unsafe extern "C" {
        fn thread_selfcounts(kind: i32, out: *mut u64, size: usize) -> i32;
    }
    let mut out = [0; 2];
    // SAFETY: kind 1 fills two u64.
    unsafe { thread_selfcounts(1, out.as_mut_ptr(), size_of_val(&out)) };
    out
}

pub struct Worker {
    orders: Option<Sender<Order>>,
    updates: Receiver<Result<Update, String>>,
    thread: Option<JoinHandle<()>>,
    busy: bool,
    owed: f64,
}

struct Station {
    page: Page,
    ready: bool,
    touch: Option<[f32; 4]>,
    touches: Touches,
    describe: bool,
    /// Native controls of small windows and touch screens.
    link: Option<Link>,
    comfort: Comfort,
}

impl Station {
    fn open(setup: Setup, (width, height, scale): (u32, u32, f64)) -> Result<Self, String> {
        let touch = setup.touch;
        let mut first = View::new(width, height, scale, touch.is_some(), setup.public.clone());
        // The page builds its start screen inside the safe area.
        first.resize(width, height, scale, touch.is_some(), touch.unwrap_or_default());
        view::open(first);
        let page = Page::with_scene(setup, crate::ui::script::install)?;
        let mut station = Self {
            page,
            ready: false,
            touch,
            touches: Touches::default(),
            describe: false,
            link: None,
            comfort: Comfort::default(),
        };
        station.size(width, height, scale)?;
        Ok(station)
    }

    fn size(&mut self, width: u32, height: u32, scale: f64) -> Result<(), String> {
        let (coarse, insets) = (self.touch.is_some(), self.touch.unwrap_or_default());
        view::with(|v| v.resize(width, height, scale, coarse, insets));
        self.page
            .resize(f64::from(width) / scale, f64::from(height) / scale, scale);
        if let Some(link) = self.link.take() {
            link.close(&self.page)?;
        }
        self.link = Link::new(&self.page, (width, height), scale, self.touch, self.comfort)?;
        // The new bitmap of the controls needs a page to lie under.
        view::with(View::repaint);
        self.layout()
    }

    fn event(&mut self, event: Event) -> Result<(), String> {
        if let Event::Comfort(comfort) = event {
            self.comfort = comfort;
            if let Some(link) = &mut self.link {
                link.set_comfort(comfort);
            }
            return Ok(());
        }
        if let Some(link) = &mut self.link
            && link.event(&self.page, &event)?
        {
            return Ok(());
        }
        match event {
            Event::Touch { phase, id, x, y, seconds } => {
                let events = view::with(|v| self.touches.touch(v, phase, id, [x, y], seconds));
                events.iter().try_for_each(|e| self.page.run(&e.script()))
            }
            Event::Blur | Event::Visible(false) => {
                let held = self.touches.cancel();
                let all = held.iter().chain([&event]);
                all.map(|e| self.page.run(&e.script())).fold(Ok(()), Result::and)
            }
            _ => self.page.run(&event.script()),
        }
    }

    /// Tell the page about canvases whose boxes changed.
    fn layout(&mut self) -> Result<(), String> {
        self.page.run("ui.flush()")?;
        let resized = view::with(View::resized);
        if !resized.is_empty() {
            let list: Vec<_> = resized.iter().map(|id| id + 1).collect();
            self.page.run(&format!("game.notifyResized({list:?})"))?;
            self.page.run("ui.flush()")?;
        }
        Ok(())
    }

    fn tick(&mut self, dt: f64, wall: f64) -> Result<Update, String> {
        let (start, before) = (std::time::Instant::now(), counts());
        view::with(|v| self.touches.step(v, dt));
        self.page.tick(dt, wall)?;
        self.layout()?;
        // Nothing new is recorded while the trip is paused.
        let drawn = "!!globalThis.host?.world?.renderer.packer.passes.length\
                     &&game.current?.stage!=='loading'";
        let scene = if self.page.eval(drawn)? == "true" {
            Some(self.page.bytes("host.take()")?)
        } else {
            None
        };
        let (sounds, tunes) = self.page.sounds()?;
        self.ready = true;
        let (interface, controls) = match &mut self.link {
            Some(link) => link.tick(&self.page, dt, view::patch())?,
            None => (view::patch(), Vec::new()),
        };
        let describe = self.describe && (interface.is_some() || !controls.is_empty());
        let mut elements = describe.then(|| view::with(access::elements));
        if let (Some(list), Some(link)) = (&mut elements, &self.link) {
            link.elements(list);
        }
        let cursor = match &self.link {
            Some(link) if link.points() => "pointer".into(),
            _ => self.page.eval("game.cursor??'default'")?,
        };
        Ok(Update {
            status: self.page.status.clone(),
            scene,
            interface,
            controls,
            field: self.touch.and_then(|_| view::with(access::field)),
            elements,
            sounds,
            tunes,
            cursor,
            typing: self.page.eval("ui.typing")? == "true",
            haptic: self.link.as_mut().and_then(Link::haptic),
            fullscreen: self.page.eval("!!document.fullscreenElement")? == "true",
            answer: None,
            spent: start.elapsed().as_secs_f64() * 1e3,
            work: std::array::from_fn(|i| (counts()[i] - before[i]) as f64 / 1e6),
        })
    }
}

impl Worker {
    pub fn spawn(setup: Setup, size: (u32, u32, f64)) -> Self {
        let (orders, inbox) = channel();
        let (outbox, updates) = channel();
        let thread = std::thread::Builder::new()
            .name("page".into())
            // The scene code recurses deeply.
            .stack_size(16 << 20)
            .spawn(move || {
                let mut station = match Station::open(setup, size) {
                    Ok(station) => station,
                    Err(e) => return drop(outbox.send(Err(e))),
                };
                while let Ok(order) = inbox.recv() {
                    let result = match order {
                        Order::Script(source) => {
                            // One failed event must not end the trip.
                            if let Err(e) = station.page.run(&source) {
                                eprintln!("입력: {e}");
                            }
                            continue;
                        }
                        Order::Event(event) => {
                            if let Err(e) = station.event(event) {
                                eprintln!("입력: {e}");
                            }
                            continue;
                        }
                        Order::Insets(insets) => {
                            station.touch = Some(insets);
                            continue;
                        }
                        // A call pauses the trip, as leaving the page does. The
                        // screen goes on.
                        Order::Audible(on) => {
                            let pause = "game.visibility(false);game.visibility(true)";
                            if !on && let Err(e) = station.page.run(pause) {
                                eprintln!("입력: {e}");
                            }
                            continue;
                        }
                        // The page stays as it is below the keyboard.
                        Order::Keyboard(_) | Order::Show(_) => continue,
                        Order::Describe(on) => {
                            if on != station.describe {
                                station.describe = on;
                                view::with(View::repaint);
                            }
                            continue;
                        }
                        Order::Size {
                            width,
                            height,
                            scale,
                        } => match station.size(width, height, scale) {
                            Ok(()) => continue,
                            Err(e) => Err(e),
                        },
                        Order::Repaint => {
                            view::with(View::repaint);
                            continue;
                        }
                        Order::Tick { dt, wall } => station.tick(dt, wall),
                        Order::Ask(source) => station.page.eval(&source).map(|answer| Update {
                            status: station.page.status.clone(),
                            answer: Some(answer),
                            ..Default::default()
                        }),
                    };
                    if outbox.send(result).is_err() {
                        return;
                    }
                }
            })
            .expect("page thread");
        Self {
            orders: Some(orders),
            updates,
            thread: Some(thread),
            busy: false,
            owed: 0.,
        }
    }

    pub fn send(&self, order: Order) {
        if let Some(orders) = &self.orders {
            let _ = orders.send(order);
        }
    }
    pub fn script(&self, source: impl Into<String>) {
        self.send(Order::Script(source.into()));
    }

    /// Another way in for input, usable from other threads.
    #[cfg_attr(not(target_os = "ios"), allow(dead_code))]
    pub fn orders(&self) -> Sender<Order> {
        self.orders.clone().expect("the worker runs")
    }

    /// Ask for the next step. While one is running its time is added up.
    pub fn advance(&mut self, dt: f64, wall: f64) {
        self.owed += dt;
        if !self.busy {
            self.busy = true;
            let dt = std::mem::take(&mut self.owed);
            self.send(Order::Tick { dt, wall });
        }
    }
    fn finish(&mut self, update: Result<Update, String>) -> Result<Update, String> {
        self.busy = false;
        update
    }
    /// A finished step, without waiting.
    pub fn poll(&mut self) -> Option<Result<Update, String>> {
        let update = self.updates.try_recv().ok()?;
        Some(self.finish(update))
    }
    pub fn wait(&mut self) -> Result<Update, String> {
        let update = self
            .updates
            .recv()
            .unwrap_or_else(|_| Err("운행 스레드가 끝났습니다.".into()));
        self.finish(update)
    }
    /// The value of an expression, after everything ordered so far.
    pub fn ask(&mut self, source: &str) -> Result<String, String> {
        self.send(Order::Ask(source.into()));
        Ok(self.wait()?.answer.unwrap_or_default())
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        self.orders = None;
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}
