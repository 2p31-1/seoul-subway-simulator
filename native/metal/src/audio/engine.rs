//! Everything the output queue plays: the train mixer, the optional local
//! motor layer, a transfer cue and the PA voice. Independent of any device.
use super::{
    RATE, local,
    music::{Player, Source, Tune},
    radio::{Message, Set},
    rail::{Around, BLOCK, Event, Frame, Mixer},
};

pub(super) enum Command {
    /// A new ride. None falls silent.
    Ride(Option<Box<Mixer>>),
    Frame(Frame),
    Around(Around),
    /// Before the voice that announces the doors, at this time of the ride.
    Chime(f64),
    Event(Event, f64, f64),
    /// The train is back on the rails, at this earlier time.
    Rewind(f64),
    /// Fleet of the optional local layer.
    Layer(u8),
    Music(Tune),
    MusicVolume(u64, f32, f32),
    MusicStop(u64, f32),
    /// A spoken line, replacing the previous one.
    Speech(Tune),
    Silence(u64),
    /// A message of the train radio, its end, and how loud the set is.
    Radio(Message),
    RadioStop(u64),
    RadioLevel(f64),
    /// Stand still, silently, until released.
    Hold(bool),
}

impl Command {
    /// Whether it still matters when a device comes later. The rest would
    /// only be heard too late.
    pub(super) fn lasts(&self) -> bool {
        matches!(
            self,
            Self::Ride(_) | Self::Layer(_) | Self::Hold(_) | Self::MusicStop(..) | Self::Silence(_) | Self::RadioStop(_)
        )
    }
}

/// One line for the comparison of two rides. Numbers are exact, and the
/// numbers of tunes, which every ride counts for itself, are left out.
impl std::fmt::Display for Command {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let tune = |t: &Tune| {
            let add = |h: u64, v: f32| (h ^ u64::from(v.to_bits())).wrapping_mul(0x100_0000_01b3);
            let (count, sum) = match &t.source {
                Source::Cue(c) => (c[0].len(), c.iter().flatten().fold(0, |h, v| add(h, *v))),
                Source::Voice(v) => (v.len(), (0..v.len()).fold(0, |h, i| add(h, v.get(i)))),
            };
            format!("{} Hz, {count} samples {sum:016x}, volume {}", t.hz, t.volume)
        };
        match self {
            Self::Ride(mixer) => write!(f, "ride {}", mixer.is_some()),
            Self::Frame(frame) => write!(f, "frame {frame:?}"),
            Self::Around(around) => write!(f, "around {around:?}"),
            Self::Chime(at) => write!(f, "chime {at}"),
            Self::Rewind(at) => write!(f, "rewind {at}"),
            Self::Event(name, at, side) => write!(f, "event {name:?} {at} {side}"),
            Self::Layer(fleet) => write!(f, "layer {fleet}"),
            Self::Music(t) => write!(f, "music {}", tune(t)),
            Self::MusicVolume(_, volume, seconds) => write!(f, "music-volume {volume} {seconds}"),
            Self::MusicStop(_, seconds) => write!(f, "music-stop {seconds}"),
            Self::Speech(t) => write!(f, "speech {}", tune(t)),
            Self::Silence(_) => write!(f, "silence"),
            Self::Radio(m) => write!(f, "radio {}", m.id),
            Self::RadioStop(id) => write!(f, "radio-stop {id}"),
            Self::RadioLevel(level) => write!(f, "radio-level {level}"),
            Self::Hold(on) => write!(f, "hold {on}"),
        }
    }
}

/// What the audio thread no longer needs. The app thread frees it.
#[allow(dead_code)] // Only dropped.
pub(super) enum Retired {
    Mixer(Box<Mixer>),
    Player(Player),
    Message(Message),
}

#[derive(Default)]
pub(super) struct Engine {
    mixer: Option<Box<Mixer>>,
    /// The current transfer cue and the previous one while it fades.
    music: [Option<Player>; 2],
    /// The current line and the previous one while it fades.
    speech: [Option<Player>; 2],
    radio: Set,
    /// How much less than all of the PA is heard at the listener's place, and
    /// at the end of the last block.
    far: f32,
    lost: f32,
    /// Lines which began (true) or ended.
    pub spoken: Vec<(u64, bool)>,
    held: bool,
    /// Level lost to a hold, 0 to 1.
    hush: f32,
    layer: u8,
    local: local::Player,
    pub retired: Vec<Retired>,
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

    #[cfg(test)]
    pub(super) fn riding(&self) -> bool {
        self.mixer.is_some()
    }

    pub(super) fn receive(&mut self, command: Command) {
        match command {
            Command::Ride(mixer) => {
                let old = std::mem::replace(&mut self.mixer, mixer);
                self.retired.extend(old.map(Retired::Mixer));
                (self.far, self.lost) = (0., 0.);
            }
            Command::Frame(frame) => {
                if let Some(mixer) = &mut self.mixer {
                    mixer.frame(frame);
                }
            }
            Command::Around(around) => {
                self.far = 1. - around.address as f32;
                if let Some(mixer) = &mut self.mixer {
                    mixer.around(around);
                }
            }
            Command::Chime(at) => {
                if let Some(mixer) = &mut self.mixer {
                    mixer.chime(at);
                }
            }
            Command::Event(event, at, side) => {
                if let Some(mixer) = &mut self.mixer {
                    mixer.event(event, at, side);
                }
            }
            Command::Rewind(at) => {
                if let Some(mixer) = &mut self.mixer {
                    mixer.rewind(at);
                }
            }
            Command::Layer(fleet) => self.layer = fleet,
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
            Command::Radio(message) => {
                self.spoken.push((message.id, true));
                self.retired.extend(self.radio.say(message).map(Retired::Message));
            }
            Command::RadioStop(id) => self.radio.stop(id),
            Command::RadioLevel(level) => self.radio.set_level(level),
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
                mixer.render(left, right);
            }
            self.motor_layer(left, right, bank);
            if self.radio.duck == 0. && self.far == 0. && self.lost == 0. {
                self.address(left, right);
            } else {
                // In the cab the PA makes room for the control room. Away from
                // the train its lines run on unheard.
                let (mut l, mut r) = ([0.; BLOCK], [0.; BLOCK]);
                self.address(&mut l[..n], &mut r[..n]);
                let level = 1. - self.radio.duck as f32;
                const STEP: f32 = 1. / (0.08 * RATE);
                for ((l, r), (x, y)) in left.iter_mut().zip(right.iter_mut()).zip(l.iter().zip(&r)) {
                    self.lost += (self.far - self.lost).clamp(-STEP, STEP);
                    *l += level * (1. - self.lost) * x;
                    *r += level * (1. - self.lost) * y;
                }
            }
            if let Some(message) = self.radio.mix(left, right) {
                self.spoken.push((message.id, false));
                self.retired.push(Retired::Message(message));
            }
            // The web game cuts the peaks off, and has no boom under them.
            let peak: fn(f32) -> f32 =
                if self.mixer.as_ref().is_some_and(|m| m.has_body()) { bend } else { |x| x.clamp(-1., 1.) };
            for (pair, (l, r)) in out.chunks_mut(2).zip(left.iter().zip(&*right)) {
                const STEP: f32 = 1. / (0.020 * RATE);
                let target = f32::from(self.held);
                self.hush += (target - self.hush).clamp(-STEP, STEP);
                pair[0] = peak(l * (1. - self.hush));
                pair[1] = peak(r * (1. - self.hush));
            }
        }
    }

    /// The PA of the train.
    fn address(&mut self, left: &mut [f32], right: &mut [f32]) {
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
    }

    // User-supplied K4 and K5 motor loops, on top of the untouched web mix.
    fn motor_layer(&mut self, left: &mut [f32], right: &mut [f32], bank: &local::Bank) {
        let Some(mixer) = self.mixer.as_ref().filter(|_| bank.supports(self.layer)) else {
            return;
        };
        let [speed, power, regen] = mixer.load().map(|x| x as f32);
        let level = mixer.level() as f32;
        for (left, right) in left.iter_mut().zip(right) {
            let x = level * self.local.tick(bank, self.layer, speed, power, regen);
            *left += x;
            *right += x;
        }
    }
}

/// Bends what is louder than 0.8 towards 1, which it never passes.
pub(super) fn bend(x: f32) -> f32 {
    const KNEE: f32 = 0.8;
    let over = x.abs() - KNEE;
    if over <= 0. { x } else { (KNEE + (1. - KNEE) * (over / (1. - KNEE)).tanh()).copysign(x) }
}
