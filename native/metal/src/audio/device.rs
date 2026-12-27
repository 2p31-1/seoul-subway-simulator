//! AudioToolbox output. Only its queue thread renders.
use super::{
    RATE,
    engine::{Command, Engine, Retired},
    local,
};
use std::{
    ffi::c_void,
    ptr,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU32, Ordering},
    },
    time::Instant,
};

mod watch;
use watch::{Act, Watch};

const FRAMES: usize = 512;
const BYTES: u32 = (FRAMES * 2 * size_of::<f32>()) as u32;
type Handle = *mut c_void;

#[repr(C)]
struct Format {
    rate: f64,
    id: u32,
    flags: u32,
    packet_bytes: u32,
    packet_frames: u32,
    frame_bytes: u32,
    channels: u32,
    bits: u32,
    reserved: u32,
}

const FORMAT: Format = Format {
    rate: RATE as f64,
    id: u32::from_be_bytes(*b"lpcm"),
    flags: 1 | 8, // kAudioFormatFlagIsFloat | kAudioFormatFlagIsPacked
    packet_bytes: 8,
    packet_frames: 1,
    frame_bytes: 8,
    channels: 2,
    bits: 32,
    reserved: 0,
};

// AudioQueueBuffer prefix. The packet-description fields are not
// used by constant-width LPCM. The queue allocates and frees buffers.
#[repr(C)]
struct Buffer {
    capacity: u32,
    data: *mut f32,
    size: u32,
}

#[link(name = "AudioToolbox", kind = "framework")]
unsafe extern "C" {
    fn AudioQueueNewOutput(
        format: *const Format,
        callback: unsafe extern "C" fn(Handle, Handle, *mut Buffer),
        context: Handle,
        run_loop: Handle,
        mode: Handle,
        flags: u32,
        out: *mut Handle,
    ) -> i32;
    fn AudioQueueAllocateBuffer(queue: Handle, size: u32, buffer: *mut *mut Buffer) -> i32;
    fn AudioQueueEnqueueBuffer(
        queue: Handle,
        buffer: *mut Buffer,
        packets: u32,
        descriptions: *const c_void,
    ) -> i32;
    fn AudioQueueStart(queue: Handle, time: *const c_void) -> i32;
    fn AudioQueueStop(queue: Handle, immediate: u8) -> i32;
    fn AudioQueueDispose(queue: Handle, immediate: u8) -> i32;
    fn AudioQueueSetParameter(queue: Handle, id: u32, value: f32) -> i32;
}

#[derive(Default)]
struct Mailbox {
    commands: Vec<Command>,
    retired: Vec<Retired>,
    spoken: Vec<(u64, bool)>,
}

struct State {
    bank: local::Bank,
    mailbox: Mutex<Mailbox>,
    engine: Mutex<Engine>,
    #[cfg(test)]
    probe: tests::Probe,
}

/// What the callback of one queue may touch. Disposing of a queue does not
/// wait for a callback which is running, so a late one must still find this:
/// it is never freed. `Device::drop` takes the state out once no callback uses
/// it, which leaves a few bytes for every queue ever opened.
struct Link {
    state: Mutex<Option<Arc<State>>>,
    /// A buffer could not be enqueued again.
    failed: AtomicBool,
    /// How often the queue asked for samples.
    beats: AtomicU32,
    /// The loudest sample since `describe`, as its bits.
    level: AtomicU32,
}

impl State {
    /// Obey the app's commands and render. Never waits for the app.
    fn fill(&self, samples: &mut [f32]) {
        if let Ok(mut engine) = self.engine.try_lock() {
            #[cfg(test)]
            self.probe.delay();
            if let Ok(mut mail) = self.mailbox.try_lock() {
                for command in mail.commands.drain(..) {
                    engine.receive(command);
                }
                mail.retired.append(&mut engine.retired);
                mail.spoken.append(&mut engine.spoken);
            }
            engine.render(samples, &self.bank);
        } else {
            #[cfg(test)]
            self.probe.blocked.fetch_add(1, Ordering::SeqCst);
            samples.fill(0.);
        }
    }
}

/// A running AudioQueue.
struct Device {
    raw: Handle,
    link: &'static Link,
}

/// The engine and the device it plays on. A device may fail, or come late.
/// The engine keeps the ride until the next one is there.
pub(super) struct Queue {
    device: Option<Device>,
    /// Rendered by `record` rather than by a device.
    offline: bool,
    state: Arc<State>,
    watch: Watch,
    /// Put away while the app is away or a call has the sound.
    resting: bool,
}

impl Queue {
    fn idle(offline: bool) -> Self {
        let state = Arc::new(State {
            bank: local::Bank::load(),
            mailbox: Mutex::new(Mailbox {
                commands: Vec::with_capacity(64),
                retired: Vec::with_capacity(16),
                spoken: Vec::with_capacity(16),
            }),
            engine: Mutex::new(Engine::new()),
            #[cfg(test)]
            probe: tests::Probe::default(),
        });
        Self {
            device: None,
            offline,
            state,
            watch: Watch::new(Instant::now()),
            resting: false,
        }
    }

    /// No device. The caller takes the samples with `record`.
    pub(super) fn offline() -> Self {
        Self::idle(true)
    }

    /// Without a device if there is none or this process is silent.
    pub(super) fn open() -> Self {
        let mut queue = Self::idle(false);
        queue.tend();
        queue
    }

    /// The next samples of an offline queue, interleaved stereo.
    pub(super) fn record(&self, samples: &mut [f32]) {
        if self.offline {
            self.state.fill(samples);
        }
    }

    /// Whether anything sent here is heard or recorded.
    pub(super) fn audible(&self) -> bool {
        self.offline || self.device.is_some()
    }

    /// Spoken lines which began (true) or ended since the last call.
    pub(super) fn spoken(&self) -> Vec<(u64, bool)> {
        let mail = self.state.mailbox.lock();
        mail.map_or_else(|_| Vec::new(), |mut mail| mail.spoken.drain(..).collect())
    }

    /// Once per frame: play on, on a new device if the old one fell silent or
    /// none ever opened. The ride, the music and a spoken line go on where
    /// they were. The system may stop a queue for a call, leave it stopped
    /// when the app returns, tear it down when its media services restart or
    /// refuse the first one while the session is being activated. The session
    /// itself is the business of AudioSession.swift.
    pub(super) fn tend(&mut self) {
        if self.offline || self.resting || super::silenced() {
            return;
        }
        let now = Instant::now();
        let link = self.device.as_ref().map(|d| d.link);
        let beats = link.map(|l| l.beats.load(Ordering::Relaxed));
        let broken = link.is_some_and(|l| l.failed.load(Ordering::Acquire));
        match self.watch.judge(beats, broken, now) {
            Act::Wait => {}
            Act::Start => {
                if let Some(device) = &self.device {
                    device.start();
                }
            }
            Act::Open => {
                // Drop the dead queue first so only one ever owns the hardware.
                self.device = None;
                self.device = Device::open(&self.state);
                self.watch.opened(Instant::now());
            }
        }
    }

    /// Give the device back, or take one again. iOS suspends an app that is
    /// away and may keep a queue from then on which never plays again.
    #[cfg_attr(not(target_os = "ios"), allow(dead_code))]
    pub(super) fn rest(&mut self, resting: bool) {
        if resting && !self.resting && self.device.is_some() {
            // The engine has just been told to fall silent, which takes 20 ms.
            std::thread::sleep(std::time::Duration::from_millis(50));
            self.device = None;
        }
        self.resting = resting;
        self.watch.hurry();
        self.tend();
    }

    /// For the information on the screen.
    #[cfg_attr(not(target_os = "ios"), allow(dead_code))]
    pub(super) fn describe(&self) -> String {
        match &self.device {
            _ if super::silenced() => "무음 실행".into(),
            _ if self.resting => "쉼".into(),
            None => "장치 없음".into(),
            Some(d) => {
                let beats = d.link.beats.load(Ordering::Relaxed);
                let level = f32::from_bits(d.link.level.swap(0, Ordering::Relaxed));
                format!("재생 {beats}회, 크기 {:.0}, {:.0}초 전", 1000. * level, self.watch.silence(Instant::now()).floor())
            }
        }
    }

    pub(super) fn send(&self, commands: impl IntoIterator<Item = Command>) {
        if !self.audible() {
            // Nobody renders. Know the train in case a device comes. What was
            // sent before the last one went comes first.
            if let (Ok(mut engine), Ok(mut mail)) = (self.state.engine.lock(), self.state.mailbox.lock()) {
                let mail = &mut *mail;
                mail.commands
                    .drain(..)
                    .chain(commands)
                    .filter(Command::lasts)
                    .for_each(|c| engine.receive(c));
                engine.retired.clear();
                mail.retired.clear();
            }
            return;
        }
        // Only the app thread may wait. The audio side takes the commands
        // without blocking or leaves them for its next buffer.
        let retired = match self.state.mailbox.lock() {
            Ok(mut mail) => {
                mail.commands.extend(commands);
                // A queue the system stopped takes nothing. Do not play its
                // backlog of frames and events late.
                if mail.commands.len() > 1024 {
                    mail.commands
                        .retain(|c| !matches!(c, Command::Frame(_) | Command::Around(_) | Command::Event(..)));
                }
                // Drained, not taken: the audio thread must find capacity.
                mail.retired.drain(..).collect::<Vec<_>>()
            }
            Err(_) => return,
        };
        drop(retired);
    }
}

impl Device {
    fn open(state: &Arc<State>) -> Option<Self> {
        let device = Self::prime(state)?;
        if super::hushed() {
            const VOLUME: u32 = 1; // kAudioQueueParam_Volume
            // SAFETY: a live queue. Its samples are zero as well, see refill.
            unsafe { AudioQueueSetParameter(device.raw, VOLUME, 0.) };
        }
        device.start().then_some(device)
    }

    fn start(&self) -> bool {
        // SAFETY: a live queue with its buffers enqueued.
        unsafe { AudioQueueStart(self.raw, ptr::null()) == 0 }
    }

    /// A queue with its buffers, not started: no hardware is in use yet.
    fn prime(state: &Arc<State>) -> Option<Self> {
        let link = Box::into_raw(Box::new(Link {
            state: Mutex::new(Some(state.clone())),
            failed: AtomicBool::new(false),
            beats: AtomicU32::new(0),
            level: AtomicU32::new(0),
        }));
        let mut raw = ptr::null_mut();
        // SAFETY: the context is freed only if there is no queue to use it.
        // A null run loop gives AudioToolbox its own playback thread.
        unsafe {
            let status = AudioQueueNewOutput(
                &FORMAT,
                refill,
                link.cast(),
                ptr::null_mut(),
                ptr::null_mut(),
                0,
                &mut raw,
            );
            if status != 0 || raw.is_null() {
                drop(Box::from_raw(link));
                return None;
            }
            // Disposes of the queue on every early return.
            let device = Self { raw, link: &*link };
            for _ in 0..3 {
                let mut buffer = ptr::null_mut();
                if AudioQueueAllocateBuffer(raw, BYTES, &mut buffer) != 0 || buffer.is_null() {
                    return None;
                }
                let data = (*buffer).data;
                if (*buffer).capacity < BYTES || data.is_null() || !data.is_aligned() {
                    return None;
                }
                // Prime with initialized silence. Each subsequent callback
                // can safely build a slice of floats of the same length.
                data.write_bytes(0, FRAMES * 2);
                (*buffer).size = BYTES;
                if AudioQueueEnqueueBuffer(raw, buffer, 0, ptr::null()) != 0 {
                    return None;
                }
            }
            Some(device)
        }
    }
}

unsafe extern "C" fn refill(ctx: Handle, queue: Handle, buffer: *mut Buffer) {
    // SAFETY: a Link outlives every callback.
    let link = unsafe { &*ctx.cast::<Link>() };
    link.beats.fetch_add(1, Ordering::Relaxed);
    // Held until the buffer is back. Only `Device::drop` competes for it.
    let Ok(state) = link.state.try_lock() else { return };
    let Some(state) = &*state else { return };
    // SAFETY: the queue is alive, as `Device::drop` waits for the lock before
    // disposing of it. Only our primed buffers can be returned here, and they
    // are ours until enqueued.
    unsafe {
        let samples = std::slice::from_raw_parts_mut((*buffer).data, FRAMES * 2);
        // A panic leaves the engine locked for good: from then on the app is
        // silent, but it lives.
        if !super::apple::contain(|| state.fill(samples)) {
            samples.fill(0.);
        }
        // Bits of positive numbers are in the order of the numbers.
        let level = samples.iter().fold(0f32, |most, x| most.max(x.abs()));
        link.level.fetch_max(level.to_bits(), Ordering::Relaxed);
        if super::hushed() {
            samples.fill(0.);
        }
        (*buffer).size = BYTES;
        if AudioQueueEnqueueBuffer(queue, buffer, 0, ptr::null()) != 0 {
            link.failed.store(true, Ordering::Release);
        }
    }
    #[cfg(test)]
    state.probe.end();
}

impl Drop for Device {
    fn drop(&mut self) {
        // Waits for a callback which is rendering. Later ones do nothing.
        let state = self.link.state.lock().unwrap_or_else(|e| e.into_inner()).take();
        // SAFETY: the queue is uniquely owned here and no callback uses it.
        unsafe {
            AudioQueueStop(self.raw, 1);
            AudioQueueDispose(self.raw, 1);
        }
        drop(state);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::{
        music::{Source, Tune},
        rail::{Mixer, Train},
    };
    use std::{
        sync::atomic::{AtomicU64, AtomicUsize},
        time::{Duration, Instant},
    };

    /// Watches and slows the callbacks.
    #[derive(Default)]
    pub struct Probe {
        delay: AtomicU64,
        begun: AtomicUsize,
        ended: AtomicUsize,
        /// The next callback panics while it holds the engine.
        broken: AtomicBool,
        /// Callbacks which found the engine in use and gave silence.
        pub blocked: AtomicUsize,
    }
    impl Probe {
        /// Runs in the callback while it holds the engine.
        pub fn delay(&self) {
            self.begun.fetch_add(1, Ordering::SeqCst);
            std::thread::sleep(Duration::from_millis(self.delay.load(Ordering::SeqCst)));
            assert!(!self.broken.swap(false, Ordering::SeqCst), "a broken engine");
        }
        pub fn end(&self) {
            self.ended.fetch_add(1, Ordering::SeqCst);
        }
    }

    /// On iOS the first queue may fail while the session is being activated,
    /// and the system may tear one down in a ride.
    #[test]
    fn the_train_waits_for_a_device() {
        let train = Train { code: "K3", number: "312025", length: 20. };
        let ride = Command::Ride(Some(Box::new(Mixer::new(f64::from(RATE), &train))));
        let mut queue = Queue::idle(false);
        assert!(!queue.audible());
        queue.send([ride, Command::Layer(b'3')]);
        assert!(queue.state.mailbox.lock().unwrap().commands.is_empty());
        assert!(queue.state.engine.lock().unwrap().riding());
        // The next ride replaces it, also without a device.
        queue.send([Command::Ride(None)]);
        assert!(!queue.state.engine.lock().unwrap().riding());
        queue.offline = true;
        assert!(queue.audible());
    }

    /// The app is told to be silent when it leaves, but its queue has stopped
    /// already and never takes the command. Back again, no queue opens at
    /// first. The late command must not silence what follows.
    #[test]
    fn a_command_nobody_took_does_not_come_after_newer_ones() {
        let mut queue = Queue::idle(true);
        let (line, _) = tune();
        queue.send([line, Command::Hold(true), Command::Silence(7)]);
        queue.offline = false;
        queue.send([Command::Hold(false)]);
        assert!(queue.state.mailbox.lock().unwrap().commands.is_empty());
        queue.offline = true;
        let (line, wave) = tune();
        queue.send([line]);
        let mut samples = vec![0.; 4096];
        queue.record(&mut samples);
        // It fades in from the silence of the first hold, if there was one.
        assert!((samples[4094] - wave[2047]).abs() < 1e-6);
    }

    /// AudioToolbox's mode for exports: the queue and its callback work as
    /// for a device, but the samples end up in memory and no hardware runs.
    mod export {
        use super::*;

        #[repr(C)]
        struct Layout {
            tag: u32,
            bitmap: u32,
            descriptions: u32,
        }
        #[repr(C)]
        struct Time {
            sample: f64,
            host: u64,
            scalar: f64,
            word: u64,
            smpte: [u32; 6],
            flags: u32,
            reserved: u32,
        }
        #[link(name = "AudioToolbox", kind = "framework")]
        unsafe extern "C" {
            fn AudioQueueSetOfflineRenderFormat(queue: Handle, format: *const Format, layout: *const Layout) -> i32;
            fn AudioQueueOfflineRender(queue: Handle, time: *const Time, buffer: *mut Buffer, frames: u32) -> i32;
        }

        pub struct Export {
            _device: Device,
            raw: Handle,
            buffer: *mut Buffer,
            at: f64,
        }

        impl Export {
            /// What `Device::open` does, with the output turned to memory
            /// before the start.
            pub fn open(state: &Arc<State>) -> Self {
                let device = Device::prime(state).unwrap();
                let raw = device.raw;
                let layout = Layout { tag: 101 << 16 | 2, bitmap: 0, descriptions: 0 };
                let mut buffer = ptr::null_mut();
                // SAFETY: a live queue. It starts only once it is certain
                // that nothing can be heard.
                unsafe {
                    assert_eq!(AudioQueueSetOfflineRenderFormat(raw, &FORMAT, &layout), 0);
                    assert_eq!(AudioQueueAllocateBuffer(raw, BYTES, &mut buffer), 0);
                    assert_eq!(AudioQueueStart(raw, ptr::null()), 0);
                }
                let mut export = Self { _device: device, raw, buffer, at: 0. };
                export.render(0);
                export
            }

            pub fn render(&mut self, frames: u32) -> Vec<f32> {
                let time = Time {
                    sample: self.at,
                    host: 0,
                    scalar: 0.,
                    word: 0,
                    smpte: [0; 6],
                    flags: 1,
                    reserved: 0,
                };
                // SAFETY: the buffer belongs to this queue, holds FRAMES
                // and is never enqueued.
                let samples = unsafe {
                    assert_eq!(AudioQueueOfflineRender(self.raw, &time, self.buffer, frames), 0);
                    std::slice::from_raw_parts((*self.buffer).data, (*self.buffer).size as usize / 4)
                };
                self.at += (samples.len() / 2) as f64;
                samples.to_vec()
            }

            /// The next `frames` which are not silent. Like a device, this
            /// mode plays silence where the queue's thread is late, which
            /// depends on how busy the machine is.
            pub fn take(&mut self, frames: usize) -> Vec<f32> {
                let start = Instant::now();
                let mut out = Vec::new();
                while out.len() < 2 * frames {
                    let more = self.render((frames - out.len() / 2).min(FRAMES) as u32);
                    if more.is_empty() {
                        std::thread::yield_now();
                    }
                    out.extend(more.chunks(2).filter(|x| **x != [0., 0.]).flatten());
                    assert!(start.elapsed().as_secs() < 120, "{} of {frames}", out.len() / 2);
                }
                out
            }
        }
    }

    /// A tune of 10 s tells by its samples whether any is lost or repeated.
    /// None of them is zero.
    fn tune() -> (Command, Vec<f32>) {
        let wave: Vec<f32> = (1..=480_000u32).map(|i| i.wrapping_mul(2_654_435_761) as f32 / u32::MAX as f32 * 0.4).collect();
        let source = Source::Cue(Arc::new([wave.clone(), wave.iter().map(|x| -x).collect()]));
        (Command::Speech(Tune { id: 7, volume: 1., hz: RATE, source }), wave)
    }

    #[test]
    fn the_queue_plays_what_the_engine_renders() {
        let queue = Queue::idle(false);
        let (line, wave) = tune();
        queue.state.engine.lock().unwrap().receive(line);
        let mut export = export::Export::open(&queue.state);
        // A queue which starves from the start may leave out its first buffer.
        // AudioToolbox does this without the engine as well. Nothing else may
        // be missing.
        let mut out = export.take(FRAMES);
        let from = if (out[0] - wave[0]).abs() < 1e-6 { 0 } else { FRAMES };
        out.extend(export.take(wave.len() - from - FRAMES));
        for (i, (pair, x)) in out.chunks(2).zip(&wave[from..]).enumerate() {
            assert!((pair[0] - x).abs() < 1e-6 && (pair[1] + x).abs() < 1e-6, "{i}: {pair:?} {x}");
        }
        assert_eq!(queue.state.probe.blocked.load(Ordering::SeqCst), 0);
        // The callback after the last sample tells the end.
        let (start, mut told) = (Instant::now(), queue.spoken());
        while told.len() < 2 && start.elapsed().as_secs() < 120 {
            export.render(FRAMES as u32);
            told.extend(queue.spoken());
        }
        assert_eq!(told, [(7, true), (7, false)]);
    }

    /// The system tears a queue down in a ride. The next goes on.
    #[test]
    fn another_queue_goes_on_where_the_last_one_ended() {
        let queue = Queue::idle(false);
        // The first queue is still rendering when it is torn down.
        queue.state.probe.delay.store(2, Ordering::SeqCst);
        let (line, wave) = tune();
        queue.state.engine.lock().unwrap().receive(line);
        let mut first = export::Export::open(&queue.state);
        let head = first.take(48_000);
        drop(first);
        let tail = export::Export::open(&queue.state).take(48_000);
        assert_eq!(queue.state.probe.blocked.load(Ordering::SeqCst), 0);
        // Where in the tune an output begins. Nothing may be missing in it.
        let begin = |out: &[f32]| {
            let same = |at: usize| out.chunks(2).zip(&wave[at..]).all(|(pair, x)| (pair[0] - x).abs() < 1e-6);
            (0..=wave.len() - out.len() / 2).find(|&at| same(at)).expect("a gap")
        };
        // A queue which starves from the start may leave out its first buffer.
        let (from, on) = (begin(&head), begin(&tail));
        println!("from {from}, goes on at {on}");
        assert!(from <= FRAMES);
        // Lost is what the first queue held: the rest of a buffer and three more.
        let end = from + head.len() / 2;
        assert!((end..=end.next_multiple_of(FRAMES) + 4 * FRAMES).contains(&on));
    }

    /// A panic in the callback would end the app. It only ends the sound.
    #[test]
    fn a_panic_in_the_callback_leaves_silence() {
        let mut queue = Queue::idle(false);
        let (line, _) = tune();
        queue.state.engine.lock().unwrap().receive(line);
        let mut export = export::Export::open(&queue.state);
        export.take(FRAMES);
        let probe = &queue.state.probe;
        probe.broken.store(true, Ordering::SeqCst);
        let start = Instant::now();
        // The queue still asks for samples after it.
        while probe.blocked.load(Ordering::SeqCst) < 8 {
            export.render(FRAMES as u32);
            assert!(start.elapsed().as_secs() < 120);
        }
        assert!(queue.state.engine.is_poisoned());
        assert!(export.render(FRAMES as u32).iter().all(|x| *x == 0.));
        // Nor does the app fall over it.
        let (line, _) = tune();
        queue.send([line, Command::Hold(true)]);
        queue.spoken();
        queue.offline = true;
        queue.record(&mut [1.; 64]);
        queue.offline = false;
        queue.send([Command::Hold(false)]);
    }

    /// AudioToolbox disposes of a queue while its callback still runs. That
    /// one must be over before the queue, its buffers and the engine are used
    /// by anyone else.
    #[test]
    fn a_queue_ends_after_its_last_callback() {
        let queue = Queue::idle(false);
        let probe = &queue.state.probe;
        probe.delay.store(30, Ordering::SeqCst);
        for _ in 0..5 {
            let begun = probe.begun.load(Ordering::SeqCst);
            let export = export::Export::open(&queue.state);
            let start = Instant::now();
            while probe.begun.load(Ordering::SeqCst) == begun {
                assert!(start.elapsed().as_secs() < 120);
                std::thread::yield_now();
            }
            drop(export);
            assert_eq!(probe.begun.load(Ordering::SeqCst), probe.ended.load(Ordering::SeqCst));
            assert!(queue.state.engine.try_lock().is_ok());
        }
    }
}
