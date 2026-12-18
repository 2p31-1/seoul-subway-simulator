//! Everything the output queue plays: the train mixer, the optional local
//! motor layer and a transfer cue. Independent of any output device.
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

impl Engine {
    pub(super) fn new() -> Self {
        Self {
            // Enough for the callback never to allocate in practice.
            retired: Vec::with_capacity(16),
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
            Command::Music(tune) => {
                let previous = self.music[0].replace(Player::new(tune));
                let old = std::mem::replace(&mut self.music[1], previous);
                self.retired.extend(old.map(Retired::Player));
                if let Some(previous) = &mut self.music[1] {
                    previous.stop(0.018);
                }
            }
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
            for (pair, (l, r)) in out.chunks_mut(2).zip(left.iter().zip(&*right)) {
                pair[0] = l.clamp(-1., 1.);
                pair[1] = r.clamp(-1., 1.);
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
