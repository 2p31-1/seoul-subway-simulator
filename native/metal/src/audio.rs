//! 48 kHz stereo sound for the app: the web game's mixer (rail.rs), fed by
//! the native simulation (drive.rs) or by the messages of the web game's own
//! RailAudio (web.rs). Only the output queue renders, see device.rs.
use crate::{Drive, Route};
use std::{
    cell::RefCell,
    sync::{Arc, Mutex, OnceLock},
};

pub(crate) mod apple;
mod device;
mod drive;
mod engine;
mod local;
mod music;
mod rail;
mod web;

pub(crate) use drive::Journey;
use engine::Command;
pub(crate) use rail::Event;
use rail::{Mixer, Train};
#[allow(unused_imports)] // The web game runs on macOS only so far.
pub(crate) use web::{Sound, Tunes, record};

const RATE: f32 = 48000.;
/// The web game's initial volume setting.
pub(crate) const VOLUME: f32 = 0.74;

/// No device output in this process, whatever the in-app mute says. The
/// iOS Simulator plays through the Mac's speakers, so automated runs there
/// are silent unless SEOUL_AUDIO=1. SEOUL_MUTE=1 silences any platform.
pub(crate) fn silenced() -> bool {
    static SILENCED: OnceLock<bool> = OnceLock::new();
    *SILENCED.get_or_init(|| {
        let on = |name| std::env::var(name).is_ok_and(|v| !v.is_empty() && v != "0");
        silence(
            cfg!(all(target_os = "ios", target_abi = "sim")),
            on("SEOUL_MUTE"),
            on("SEOUL_AUDIO"),
        )
    })
}

fn silence(simulator: bool, mute: bool, audio: bool) -> bool {
    mute || simulator && !audio
}

// Transfer cues come from the station PA, which the app updates just before
// the mixer. They share its output.
static CUES: Mutex<Vec<Command>> = Mutex::new(Vec::new());
const TRANSFER: u64 = u64::MAX;

fn cue(command: Command) {
    if let Ok(mut cues) = CUES.lock() {
        cues.push(command);
    }
}

/// Play the transfer music rendered by the web module at build time.
pub(crate) fn play_transfer(korail: bool, volume: f32) {
    static TUNES: [OnceLock<Arc<[Vec<f32>; 2]>>; 2] = [const { OnceLock::new() }; 2];
    let channels = TUNES[korail as usize].get_or_init(|| {
        let pcm: &[u8] = if korail {
            include_bytes!(concat!(env!("OUT_DIR"), "/transfer-korail.pcm"))
        } else {
            include_bytes!(concat!(env!("OUT_DIR"), "/transfer-metro.pcm"))
        };
        let at = |skip| {
            let samples = pcm.as_chunks::<2>().0.iter().skip(skip).step_by(2);
            samples
                .map(|b| f32::from(i16::from_le_bytes(*b)) / 32767.)
                .collect()
        };
        Arc::new([at(0), at(1)])
    });
    cue(Command::Music(music::Tune {
        id: TRANSFER,
        volume,
        hz: 24000.,
        channels: channels.clone(),
    }));
}

pub(crate) fn set_transfer_volume(volume: f32) {
    cue(Command::MusicVolume(TRANSFER, volume, 0.036));
}

pub(crate) fn stop_transfer() {
    cue(Command::MusicStop(TRANSFER, 0.018));
}

pub struct Audio {
    sampled: bool,
    volume: f32,
    ride: drive::Ride,
    output: Option<device::Queue>,
    /// What an offline ride was told, see engine::Command's Display.
    notes: Option<RefCell<String>>,
    #[cfg(target_os = "ios")]
    checked: Option<std::time::Instant>,
}

impl Audio {
    pub fn new() -> Self {
        // On iOS the Swift host (AudioSession.swift) is the only owner of the
        // AVAudioSession: it sets the ambient category before the engine
        // exists and activates off the main thread. An ambient session also
        // starts by itself when a queue starts, so nothing waits for that
        // activation here; if the queue cannot start yet, recover() retries.
        if let Ok(mut cues) = CUES.lock() {
            cues.clear();
        }
        Self {
            sampled: true,
            volume: VOLUME,
            ride: drive::Ride::default(),
            output: device::Queue::open(),
            notes: None,
            #[cfg(target_os = "ios")]
            checked: None,
        }
    }

    /// Without a device. `record` takes the samples instead.
    pub(crate) fn offline() -> Self {
        Self {
            sampled: false,
            volume: VOLUME,
            ride: drive::Ride::default(),
            output: Some(device::Queue::offline()),
            notes: Some(RefCell::default()),
            #[cfg(target_os = "ios")]
            checked: None,
        }
    }

    fn record(&self, stereo: &mut [f32]) {
        if let Some(output) = &self.output {
            output.record(stereo);
        }
    }

    /// Whether anything sent here is ever heard or recorded.
    fn audible(&self) -> bool {
        self.output.as_ref().is_some_and(device::Queue::audible)
    }

    fn note(&self, line: impl std::fmt::Display) {
        if let Some(notes) = &self.notes {
            use std::fmt::Write;
            let _ = writeln!(notes.borrow_mut(), "{line}");
        }
    }

    fn send(&self, command: Command) {
        self.note(&command);
        if let Some(output) = &self.output {
            output.send([command]);
        }
    }

    pub fn supports_samples(&self, code: &str) -> bool {
        self.output
            .as_ref()
            .is_some_and(|q| q.bank().supports(fleet(code)))
    }

    pub fn set_sampled(&mut self, enabled: bool) -> bool {
        self.sampled = enabled;
        enabled && self.output.as_ref().is_some_and(|q| !q.bank().is_empty())
    }

    /// Master level, 0 to 1, as in the web settings.
    #[allow(dead_code)] // Called by the iOS engine ABI.
    pub fn set_volume(&mut self, volume: f32) {
        self.volume = if volume.is_finite() {
            volume.clamp(0., 1.)
        } else {
            VOLUME
        };
    }

    /// Follow the native simulation, once per app update.
    pub fn update(&mut self, drive: &Drive, route: &Route) {
        #[cfg(target_os = "ios")]
        self.recover();
        if let Some(output) = &self.output {
            let mut commands = self.ride.step(drive, route, f64::from(self.volume));
            commands.push(Command::Layer(fleet(&route.code), self.sampled));
            if let Ok(mut cues) = CUES.lock() {
                commands.append(&mut cues);
            }
            output.send(commands);
        }
    }

    /// A message of the web game's RailAudio or of its music player:
    /// open, frame, event, dispose, music-volume or music-stop. False if it
    /// is none of these.
    #[allow(dead_code)] // The web game runs on macOS only so far.
    pub fn message(&mut self, message: &serde_json::Value) -> bool {
        #[cfg(target_os = "ios")]
        self.recover();
        let Some(command) = decode(message) else {
            return false;
        };
        self.note(&command);
        if let Some(output) = &self.output {
            if let Command::Ride(Some(_)) = command {
                let code = message["code"].as_str().unwrap_or_default();
                output.send([Command::Layer(fleet(code), self.sampled)]);
            }
            output.send([command]);
        }
        true
    }

    /// Start a transfer cue given as two channels at `hz`.
    #[allow(dead_code)] // The web game runs on macOS only so far.
    pub fn music(&mut self, id: u64, volume: f32, hz: f32, channels: [Vec<f32>; 2]) {
        self.send(Command::Music(music::Tune {
            id,
            volume,
            hz,
            channels: Arc::new(channels),
        }));
    }

    /// iOS stops the queue for interruptions (calls, Siri, alarms) and may
    /// leave it stopped after the app returns to the foreground, and the
    /// first queue may fail to open while the host's activation is still in
    /// flight. update only runs while the app is active (the host drops
    /// Audio on deactivation and interruption), so at most once a second:
    /// restart the queue, or rebuild it if it was torn down or never opened.
    /// The session itself is never (re)activated here: that is the Swift
    /// host's job, done off the main thread.
    #[cfg(target_os = "ios")]
    fn recover(&mut self) {
        use std::time::{Duration, Instant};
        if silenced() {
            return;
        }
        if self
            .checked
            .is_some_and(|t| t.elapsed() < Duration::from_secs(1))
        {
            return;
        }
        self.checked = Some(Instant::now());
        if self.output.as_ref().is_some_and(device::Queue::running) {
            return;
        }
        if self.output.as_ref().is_some_and(device::Queue::restart) {
            return;
        }
        // Drop the dead queue first so only one ever owns the device. The
        // next one needs the vehicle again.
        self.output = None;
        self.output = device::Queue::open();
        self.ride = drive::Ride::default();
    }
}

fn decode(m: &serde_json::Value) -> Option<Command> {
    let number = |key: &str| m[key].as_f64();
    Some(match m["type"].as_str()? {
        "open" => Command::Ride(Some(Box::new(Mixer::new(
            f64::from(RATE),
            &Train {
                code: m["code"].as_str().filter(|code| !code.is_empty())?,
                // A string for most fleets, a number in some tables.
                number: &m["number"]
                    .as_str()
                    .map_or_else(|| m["number"].to_string(), str::to_owned),
                length: number("length")?,
            },
        )))),
        "frame" => Command::Frame(rail::message::frame(m)?),
        "event" => Command::Event(
            rail::message::event(m["name"].as_str()?)?,
            number("at")?,
            number("side")?,
        ),
        "dispose" => Command::Ride(None),
        "music-volume" => Command::MusicVolume(
            m["id"].as_u64()?,
            number("volume")? as f32,
            number("seconds")? as f32,
        ),
        "music-stop" => Command::MusicStop(m["id"].as_u64()?, number("seconds")? as f32),
        _ => return None,
    })
}

// Second letter of the service, which selects the optional local loop.
fn fleet(code: &str) -> u8 {
    code.as_bytes().get(1).copied().unwrap_or_default()
}

fn ramp(start: f32, end: f32, x: f32) -> f32 {
    let t = ((x - start) / (end - start)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

#[cfg(test)]
mod tests;
