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
        atomic::{AtomicBool, Ordering},
    },
};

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
    #[cfg(target_os = "ios")]
    fn AudioQueueGetProperty(queue: Handle, id: u32, data: *mut c_void, size: *mut u32) -> i32;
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
}

/// What the callback of one queue may touch.
struct Link {
    state: Arc<State>,
    closed: AtomicBool,
}

impl State {
    /// Obey the app's commands and render. Never waits for the app.
    fn fill(&self, samples: &mut [f32]) {
        if let Ok(mut engine) = self.engine.try_lock() {
            if let Ok(mut mail) = self.mailbox.try_lock() {
                for command in mail.commands.drain(..) {
                    engine.receive(command);
                }
                mail.retired.append(&mut engine.retired);
                mail.spoken.append(&mut engine.spoken);
            }
            engine.render(samples, &self.bank);
        } else {
            samples.fill(0.);
        }
    }
}

/// A running AudioQueue.
struct Device {
    raw: Handle,
    link: Arc<Link>,
}

/// The engine and the device it plays on. A device may fail, or come late.
/// The engine keeps the ride until the next one is there.
pub(super) struct Queue {
    device: Option<Device>,
    /// Rendered by `record` rather than by a device.
    offline: bool,
    state: Arc<State>,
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
        });
        Self {
            device: None,
            offline,
            state,
        }
    }

    /// No device. The caller takes the samples with `record`.
    pub(super) fn offline() -> Self {
        Self::idle(true)
    }

    /// Without a device if there is none or this process is silent.
    pub(super) fn open() -> Self {
        let mut queue = Self::idle(false);
        if !super::silenced() {
            queue.device = Device::open(&queue.state);
        }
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

    /// Play on, on a new device if the old one was torn down or none ever
    /// opened. The ride, the music and a spoken line go on where they were.
    #[cfg(target_os = "ios")]
    pub(super) fn recover(&mut self) {
        if super::silenced() || self.device.as_ref().is_some_and(|d| d.running() || d.restart()) {
            return;
        }
        // Drop the dead queue first so only one ever owns the hardware.
        self.device = None;
        self.device = Device::open(&self.state);
    }

    pub(super) fn send(&self, commands: impl IntoIterator<Item = Command>) {
        if !self.audible() {
            // Nobody renders. Know the train in case a device comes.
            if let Ok(mut engine) = self.state.engine.lock() {
                let lasting = |c: &Command| matches!(c, Command::Ride(_) | Command::Layer(_) | Command::Hold(_));
                commands.into_iter().filter(lasting).for_each(|c| engine.receive(c));
                engine.retired.clear();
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
                        .retain(|c| !matches!(c, Command::Frame(_) | Command::Event(..)));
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
        // SAFETY: a live queue with its buffers enqueued.
        (unsafe { AudioQueueStart(device.raw, ptr::null()) } == 0).then_some(device)
    }

    /// A queue with its buffers, not started: no hardware is in use yet.
    fn prime(state: &Arc<State>) -> Option<Self> {
        let link = Arc::new(Link {
            state: state.clone(),
            closed: AtomicBool::new(false),
        });
        let mut raw = ptr::null_mut();
        // SAFETY: context has a stable address through synchronous disposal.
        // A null run loop gives AudioToolbox its own playback thread.
        unsafe {
            let status = AudioQueueNewOutput(
                &FORMAT,
                refill,
                Arc::as_ptr(&link).cast_mut().cast(),
                ptr::null_mut(),
                ptr::null_mut(),
                0,
                &mut raw,
            );
            if status != 0 || raw.is_null() {
                return None;
            }
            // Disposes of the queue on every early return.
            let device = Self { raw, link };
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

    /// False once the queue stopped or could not re-enqueue a buffer.
    #[cfg(target_os = "ios")]
    fn running(&self) -> bool {
        const IS_RUNNING: u32 = u32::from_be_bytes(*b"aqrn");
        if self.link.closed.load(Ordering::Acquire) {
            return false;
        }
        let mut value = 0u32;
        let mut size = size_of::<u32>() as u32;
        // SAFETY: a UInt32 property read into a correctly sized buffer.
        let status = unsafe {
            AudioQueueGetProperty(self.raw, IS_RUNNING, (&raw mut value).cast(), &mut size)
        };
        status == 0 && value != 0
    }

    /// Resume a queue the system stopped. Its primed buffers are still
    /// enqueued unless a refill failed, in which case it must be rebuilt.
    #[cfg(target_os = "ios")]
    fn restart(&self) -> bool {
        // SAFETY: the queue is alive and owned by self.
        !self.link.closed.load(Ordering::Acquire)
            && unsafe { AudioQueueStart(self.raw, ptr::null()) } == 0
    }
}

unsafe extern "C" fn refill(ctx: Handle, queue: Handle, buffer: *mut Buffer) {
    // SAFETY: Only our primed buffers can be returned here. AudioToolbox
    // hands the client exclusive access until the buffer is re-enqueued.
    // Device::drop synchronously drains callbacks before releasing the Link.
    let link = unsafe { &*ctx.cast::<Link>() };
    if link.closed.load(Ordering::Acquire) {
        return;
    }
    let samples = unsafe { std::slice::from_raw_parts_mut((*buffer).data, FRAMES * 2) };
    link.state.fill(samples);
    if !link.closed.load(Ordering::Acquire) {
        // SAFETY: exclusive ownership ends at the enqueue call.
        unsafe {
            (*buffer).size = BYTES;
            if AudioQueueEnqueueBuffer(queue, buffer, 0, ptr::null()) != 0 {
                link.closed.store(true, Ordering::Release);
            }
        }
    }
}

impl Drop for Device {
    fn drop(&mut self) {
        self.link.closed.store(true, Ordering::Release);
        // SAFETY: The queue is uniquely owned here. Synchronous stop
        // can call refill; closed prevents re-enqueuing during shutdown.
        unsafe {
            AudioQueueStop(self.raw, 1);
            if AudioQueueDispose(self.raw, 1) != 0 {
                // A device failure must never make a late callback use a
                // dangling context if teardown could not be confirmed.
                std::mem::forget(self.link.clone());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::{
        music::Tune,
        rail::{Mixer, Train},
    };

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

            fn render(&mut self, frames: u32) -> Vec<f32> {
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

            /// The next samples. The queue's thread may need a moment.
            pub fn take(&mut self, samples: usize) -> Vec<f32> {
                let start = std::time::Instant::now();
                let mut out = Vec::new();
                while out.len() < samples {
                    let left = (samples - out.len()) / 2;
                    let more = self.render(left.min(FRAMES) as u32);
                    if more.is_empty() {
                        assert!(start.elapsed().as_secs() < 120, "{} of {samples}", out.len());
                        std::thread::yield_now();
                    }
                    out.extend(more);
                }
                out
            }
        }
    }

    /// A tune of 10 s tells by its samples whether any is lost or repeated.
    fn tune() -> (Command, Vec<f32>) {
        let wave: Vec<f32> = (1..=480_000u32).map(|i| i.wrapping_mul(2_654_435_761) as f32 / u32::MAX as f32 * 0.4).collect();
        let channels = Arc::new([wave.clone(), wave.iter().map(|x| -x).collect()]);
        (Command::Speech(Tune { id: 7, volume: 1., hz: RATE, channels }), wave)
    }

    /// Without the silence the queue was primed with.
    fn sounding(out: &[f32]) -> &[f32] {
        let silence = out.iter().take_while(|x| **x == 0.).count();
        println!("{} frames of silence", silence / 2);
        assert!(silence <= 3 * 2 * FRAMES);
        &out[silence..]
    }

    #[test]
    fn the_queue_plays_what_the_engine_renders() {
        let queue = Queue::idle(false);
        let (line, wave) = tune();
        queue.state.engine.lock().unwrap().receive(line);
        let mut export = export::Export::open(&queue.state);
        let out = export.take(2 * 490_000);
        let rest = sounding(&out);
        for (i, pair) in rest.chunks(2).enumerate() {
            let x = wave.get(i).copied().unwrap_or(0.);
            assert!((pair[0] - x).abs() < 1e-6 && (pair[1] + x).abs() < 1e-6, "{i}: {pair:?} {x}");
        }
        assert_eq!(queue.spoken(), [(7, true), (7, false)]);
    }

    /// The system tears a queue down in a ride. The next goes on.
    #[test]
    fn another_queue_goes_on_where_the_last_one_ended() {
        let queue = Queue::idle(false);
        let (line, wave) = tune();
        queue.state.engine.lock().unwrap().receive(line);
        let mut first = export::Export::open(&queue.state);
        first.take(2 * 48_000);
        drop(first);
        let out = export::Export::open(&queue.state).take(2 * 48_000);
        let rest = sounding(&out);
        // At most the buffers which the first had filled in advance are lost.
        let found = (48_000 - 3 * FRAMES..=48_000 + 3 * FRAMES)
            .find(|&at| (0..40_000).all(|i| (rest[2 * i] - wave[at + i]).abs() < 1e-6));
        println!("goes on at {found:?}");
        assert!(found.is_some());
    }
}
