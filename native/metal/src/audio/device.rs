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
        let format = Format {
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
        let link = Arc::new(Link {
            state: state.clone(),
            closed: AtomicBool::new(false),
        });
        let mut raw = ptr::null_mut();
        // SAFETY: context has a stable address through synchronous disposal.
        // A null run loop gives AudioToolbox its own playback thread.
        unsafe {
            let status = AudioQueueNewOutput(
                &format,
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
            (AudioQueueStart(raw, ptr::null()) == 0).then_some(device)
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
    use crate::audio::rail::{Mixer, Train};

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
}
