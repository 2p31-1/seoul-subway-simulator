//! Everything the output queue plays: the train mixer, the optional local
//! motor layer, a transfer cue and the PA voice. Independent of any device.
use super::{
    RATE, local,
    music::{Player, Tune},
    rail::{BLOCK, Event, Frame, Mixer},
};

pub(super) enum Command {
    /// A new ride. None falls silent.
    Ride(Option<Box<Mixer>>),
    Frame(Frame),
    Event(Event, f64, f64),
    /// The doors started to open (true) or close at this simulation time.
    Doors(bool, f64),
    /// Vehicle of the optional local layer, and whether it is enabled.
    Layer(u8, bool),
    Music(Tune),
    MusicVolume(u64, f32, f32),
    MusicStop(u64, f32),
    /// A spoken line, replacing the previous one.
    Speech(Tune),
    Silence(u64),
    /// Stand still, silently, until released.
    Hold(bool),
}

/// One line for the comparison of two rides. Numbers are exact, and the
/// numbers of tunes, which every ride counts for itself, are left out.
impl std::fmt::Display for Command {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let tune = |t: &Tune| {
            let samples = t.channels.iter().flatten();
            let sum = samples.fold(0u64, |h, v| (h ^ u64::from(v.to_bits())).wrapping_mul(0x100_0000_01b3));
            format!("{} Hz, {} samples {sum:016x}, volume {}", t.hz, t.channels[0].len(), t.volume)
        };
        match self {
            Self::Ride(mixer) => write!(f, "ride {}", mixer.is_some()),
            Self::Frame(frame) => write!(f, "frame {frame:?}"),
            Self::Event(name, at, side) => write!(f, "event {name:?} {at} {side}"),
            Self::Doors(open, at) => write!(f, "doors {open} {at}"),
            Self::Layer(fleet, on) => write!(f, "layer {fleet} {on}"),
            Self::Music(t) => write!(f, "music {}", tune(t)),
            Self::MusicVolume(_, volume, seconds) => write!(f, "music-volume {volume} {seconds}"),
            Self::MusicStop(_, seconds) => write!(f, "music-stop {seconds}"),
            Self::Speech(t) => write!(f, "speech {}", tune(t)),
            Self::Silence(_) => write!(f, "silence"),
            Self::Hold(on) => write!(f, "hold {on}"),
        }
    }
}

/// What the audio thread no longer needs. The app thread frees it.
#[allow(dead_code)] // Only dropped.
pub(super) enum Retired {
    Mixer(Box<Mixer>),
    Player(Player),
}

#[derive(Default)]
pub(super) struct Engine {
    mixer: Option<Box<Mixer>>,
    /// The current transfer cue and the previous one while it fades.
    music: [Option<Player>; 2],
    /// The current line and the previous one while it fades.
    speech: [Option<Player>; 2],
    /// Lines which began (true) or ended.
    pub spoken: Vec<(u64, bool)>,
    held: bool,
    /// Level lost to a hold, 0 to 1.
    hush: f32,
    doors: Option<(bool, f64)>,
    layer: (u8, bool),
    layer_mix: f32,
    local: local::Player,
    pub retired: Vec<Retired>,
}

/// Door travel of the web Simulation, 0 shut to 1 open.
pub(super) fn door_travel(opening: bool, t: f64) -> f64 {
    let smooth = |t: f64| 0.5 - 0.5 * (t.clamp(0., 1.) * std::f64::consts::PI).cos();
    if opening {
        smooth((t - 0.15) / 1.82)
    } else {
        1. - smooth((t - 1.48) / 1.9)
    }
}

/// Start a tune while the one before fades. Returns what was still fading.
fn replace(slots: &mut [Option<Player>; 2], tune: Tune) -> Option<Retired> {
    let previous = slots[0].replace(Player::new(tune));
    let old = std::mem::replace(&mut slots[1], previous);
    if let Some(previous) = &mut slots[1] {
        previous.stop(0.018);
    }
    old.map(Retired::Player)
}

impl Engine {
    pub(super) fn new() -> Self {
        Self {
            // Enough for the callback never to allocate in practice.
            retired: Vec::with_capacity(16),
            spoken: Vec::with_capacity(16),
            ..Self::default()
        }
    }

    pub(super) fn receive(&mut self, command: Command) {
        match command {
            Command::Ride(mixer) => {
                let old = std::mem::replace(&mut self.mixer, mixer);
                self.retired.extend(old.map(Retired::Mixer));
                self.doors = None;
            }
            Command::Frame(frame) => {
                if let Some(mixer) = &mut self.mixer {
                    mixer.frame(frame);
                }
            }
            Command::Event(event, at, side) => {
                if let Some(mixer) = &mut self.mixer {
                    mixer.event(event, at, side);
                }
            }
            Command::Doors(opening, at) => self.doors = Some((opening, at)),
            Command::Layer(fleet, on) => self.layer = (fleet, on),
            Command::Music(tune) => self.retired.extend(replace(&mut self.music, tune)),
            Command::MusicVolume(id, volume, seconds) => {
                if let Some(p) = self.music[0].as_mut().filter(|p| p.id() == id) {
                    p.set_volume(volume, seconds);
                }
            }
            Command::MusicStop(id, seconds) => {
                if let Some(p) = self.music[0].as_mut().filter(|p| p.id() == id) {
                    p.stop(seconds);
                }
            }
            Command::Speech(line) => {
                self.spoken.push((line.id, true));
                self.retired.extend(replace(&mut self.speech, line));
            }
            Command::Silence(id) => {
                if let Some(p) = self.speech[0].as_mut().filter(|p| p.id() == id) {
                    p.stop(0.005);
                }
            }
            Command::Hold(held) => self.held = held,
        }
    }

    /// Interleaved stereo.
    pub(super) fn render(&mut self, stereo: &mut [f32], bank: &local::Bank) {
        let (mut left, mut right) = ([0.; BLOCK], [0.; BLOCK]);
        for out in stereo.chunks_mut(2 * BLOCK) {
            let n = out.len() / 2;
            let (left, right) = (&mut left[..n], &mut right[..n]);
            left.fill(0.);
            right.fill(0.);
            if self.held && self.hush == 1. {
                out.fill(0.);
                continue;
            }
            if let Some(mixer) = &mut self.mixer {
                if let Some((opening, at)) = self.doors {
                    mixer.set_doors(door_travel(opening, mixer.time() - at));
                }
                mixer.render(left, right);
            }
            self.motor_layer(left, right, bank);
            for slot in &mut self.music {
                if slot.as_mut().is_some_and(|p| !p.mix(left, right)) {
                    self.retired.extend(slot.take().map(Retired::Player));
                }
            }
            for slot in &mut self.speech {
                if slot.as_mut().is_some_and(|p| !p.mix(left, right))
                    && let Some(line) = slot.take()
                {
                    self.spoken.push((line.id(), false));
                    self.retired.push(Retired::Player(line));
                }
            }
            for (pair, (l, r)) in out.chunks_mut(2).zip(left.iter().zip(&*right)) {
                const STEP: f32 = 1. / (0.020 * RATE);
                let target = f32::from(self.held);
                self.hush += (target - self.hush).clamp(-STEP, STEP);
                pair[0] = (l * (1. - self.hush)).clamp(-1., 1.);
                pair[1] = (r * (1. - self.hush)).clamp(-1., 1.);
            }
        }
    }

    // User-supplied K4 and K5 motor loops, on top of the untouched web mix.
    fn motor_layer(&mut self, left: &mut [f32], right: &mut [f32], bank: &local::Bank) {
        let (fleet, on) = self.layer;
        let Some(mixer) = self.mixer.as_ref().filter(|_| bank.supports(fleet)) else {
            return;
        };
        let [speed, power, regen] = mixer.load().map(|x| x as f32);
        let level = mixer.level() as f32;
        for (left, right) in left.iter_mut().zip(right) {
            // A 30 ms linear ramp reaches exact zero, unlike a one-pole tail.
            const STEP: f32 = 1. / (0.030 * RATE);
            self.layer_mix += (f32::from(on) - self.layer_mix).clamp(-STEP, STEP);
            let x = self.local.tick(bank, fleet, speed, power, regen);
            *left += self.layer_mix * level * x;
            *right += self.layer_mix * level * x;
        }
    }
}
