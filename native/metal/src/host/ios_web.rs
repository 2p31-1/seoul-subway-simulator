//! The web code in JavaScriptCore behind the iOS view, with its interface and
//! scene, to compare the game with.
use super::{App, ELEMENTS, Engine, GAP, KEPT, Options, Shared, keep, lock, log};
use crate::{
    app::live::Stage,
    audio::Sound,
    render::SurfaceSource,
    sim::{
        order::Order,
        page::Setup,
        worker::{Update, Worker},
    },
    ui::touch::Haptic,
    wall_clock,
};
use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    time::Instant,
};

pub fn open(source: SurfaceSource, options: Options) -> App {
    let size = (options.width.max(1), options.height.max(1));
    let settings = (!options.settings.as_os_str().is_empty()).then_some(options.settings);
    let mut setup = Setup::new(&options.resources, settings);
    setup.query = options.query;
    setup.touch = Some(options.insets);
    let public = setup.public.clone();
    let silent = options.silent;
    let worker = Worker::spawn(setup, (size.0, size.1, options.scale));
    App::run(worker.orders(), move |shared| {
        let stage = Stage::new(source, size, public, true)?;
        let sound = (!silent).then(Sound::new);
        Ok(Box::new(Player::new(shared, stage, worker, sound)))
    })
}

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

    fn hold(&mut self, held: bool) {
        if let Some(sound) = &mut self.sound {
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
