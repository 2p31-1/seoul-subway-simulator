//! The page, the web scene and the interface on a thread of their own.
//!
//! Building a new stretch of track takes tens of milliseconds. The window
//! keeps drawing the previous scene meanwhile and the elapsed time is made
//! up for in the next step. Every update is a difference, so the window has
//! to apply all of them, in order.
use super::page::{Page, Setup, Status};
use crate::ui::view::{self, Patch, View};
use serde_json::Value;
use std::{
    sync::mpsc::{Receiver, Sender, channel},
    thread::JoinHandle,
};

pub enum Order {
    /// Input, as a JavaScript statement.
    Script(String),
    Size { width: u32, height: u32, scale: f64 },
    /// Send the whole interface again.
    Repaint,
    /// Seconds of page time and the wall clock in milliseconds.
    Tick { dt: f64, wall: f64 },
    /// Like Tick, and the value of an expression afterwards.
    Ask(String),
}

#[derive(Default)]
pub struct Update {
    pub status: Status,
    pub scene: Option<Vec<u8>>,
    pub interface: Option<Patch>,
    /// Messages for the sound mixer and the speech service.
    pub sounds: Vec<Value>,
    /// Samples of the melodies among them: id, left and right.
    pub tunes: Vec<(u64, [Vec<f32>; 2])>,
    pub cursor: String,
    /// A text field has the focus.
    pub typing: bool,
    pub fullscreen: bool,
    pub answer: Option<String>,
    /// Milliseconds the step took on the worker.
    pub spent: f64,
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
}

impl Station {
    fn open(setup: Setup, (width, height, scale): (u32, u32, f64)) -> Result<Self, String> {
        view::open(View::new(
            width,
            height,
            scale,
            false,
            setup.public.clone(),
        ));
        let page = Page::with_scene(setup, crate::ui::script::install)?;
        let mut station = Self { page, ready: false };
        station.size(width, height, scale)?;
        Ok(station)
    }

    fn size(&mut self, width: u32, height: u32, scale: f64) -> Result<(), String> {
        view::with(|v| v.resize(width, height, scale, false, [0.; 4]));
        self.page
            .resize(f64::from(width) / scale, f64::from(height) / scale, scale);
        self.layout()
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
        let start = std::time::Instant::now();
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
        let sounds = self.page.eval("game.sounds()")?;
        let sounds: Vec<Value> =
            serde_json::from_str(&sounds).map_err(|e| format!("소리 명령: {e}"))?;
        let mut tunes = Vec::new();
        for id in sounds
            .iter()
            .filter(|m| m["type"] == "music")
            .filter_map(|m| m["id"].as_u64())
        {
            let data = self.page.bytes(&format!("game.tune({id})"))?;
            let all: Vec<f32> = data
                .chunks_exact(4)
                .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
                .collect();
            let (left, right) = all.split_at(all.len() / 2);
            tunes.push((id, [left.to_vec(), right.to_vec()]));
        }
        self.ready = true;
        Ok(Update {
            status: self.page.status.clone(),
            scene,
            interface: view::patch(),
            sounds,
            tunes,
            cursor: self.page.eval("game.cursor??'default'")?,
            typing: self.page.eval("ui.typing")? == "true",
            fullscreen: self.page.eval("!!document.fullscreenElement")? == "true",
            answer: None,
            spent: start.elapsed().as_secs_f64() * 1e3,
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
