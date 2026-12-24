//! The recorded sound bank, the doors of the train and one sample
//! voice. field.wav is embedded so that no host has to copy it: CC0 source
//! recordings, see native/assets/licenses/audio.md.
use super::{doors, ramp};
use std::sync::OnceLock;

static FIELD: &[u8] = include_bytes!("../../../../assets/audio/field.wav");
static INDEX: &str = include_str!("../../../../assets/audio/regions.json");

/// First frame and length in frames.
pub(super) type Region = [usize; 2];

struct Field {
    pcm: Vec<i16>,
    hz: f64,
    regions: Vec<(String, Region)>,
}

// Parse the little-endian PCM16 bank at its source rate.
fn field() -> &'static Field {
    static BANK: OnceLock<Field> = OnceLock::new();
    BANK.get_or_init(|| {
        let size = |i: usize| u32::from_le_bytes(FIELD[i..i + 4].try_into().unwrap()) as usize;
        let mut i = 12;
        while &FIELD[i..i + 4] != b"data" {
            i += 8 + size(i + 4).next_multiple_of(2);
        }
        let data = &FIELD[i + 8..i + 8 + size(i + 4)];
        let index: serde_json::Value = serde_json::from_str(INDEX).unwrap();
        Field {
            pcm: data
                .as_chunks::<2>()
                .0
                .iter()
                .map(|b| i16::from_le_bytes(*b))
                .collect(),
            hz: index["rate"].as_f64().unwrap(),
            regions: index["regions"]
                .as_object()
                .unwrap()
                .iter()
                .map(|(k, v)| (k.clone(), serde_json::from_value(v.clone()).unwrap()))
                .collect(),
        }
    })
}

/// Recordings shared by every train, followed by this fleet's doors. Door
/// regions start after the last field frame.
pub(super) struct Bank {
    field: &'static [i16],
    doors: Vec<i16>,
    motion: [[Region; 2]; 3],
    chime: Option<[Region; 3]>,
    /// Frames of the doors for each of the field.
    pub fine: f64,
    pub hz: f64,
    regions: &'static [(String, Region)],
}

impl Bank {
    pub(super) fn new(code: &str, number: &str) -> Self {
        // The exhaust of a door cylinder is strongest above 10 kHz.
        const FINE: f64 = 2.;
        let field = field();
        let first = field.pcm.len() / 2;
        #[cfg(test)]
        if super::AS_WEB.get() {
            let (pcm, motion) = super::web_doors::korean_doors(first, field.hz, code);
            return Self::with(field, doors::Doors { pcm, motion, chime: None }, 1.);
        }
        Self::with(field, doors::render(first, FINE * field.hz, code, number), FINE)
    }

    fn with(field: &'static Field, doors: doors::Doors, fine: f64) -> Self {
        Self {
            field: &field.pcm,
            doors: doors.pcm,
            motion: doors.motion,
            chime: doors.chime,
            fine,
            hz: field.hz,
            regions: &field.regions,
        }
    }

    pub(super) fn region(&self, key: &str) -> Region {
        self.regions.iter().find(|(k, _)| k == key).unwrap().1
    }

    /// The door cue for a time rate. Only 2x and 4x have their own render.
    pub(super) fn door(&self, opening: bool, rate: f64) -> Region {
        self.motion[row(rate)][opening as usize]
    }

    /// What some trains play before the voice.
    pub(super) fn chime(&self, rate: f64) -> Option<Region> {
        self.chime.map(|chime| chime[row(rate)])
    }

    fn part(&self, region: Region) -> &[i16] {
        let [start, frames] = region;
        let split = self.field.len() / 2;
        if start < split {
            &self.field[2 * start..2 * (start + frames)]
        } else {
            &self.doors[2 * (start - split)..2 * (start - split + frames)]
        }
    }
}

fn row(rate: f64) -> usize {
    if rate == 2. {
        1
    } else if rate == 4. {
        2
    } else {
        0
    }
}

#[derive(Clone, Copy)]
pub(super) struct Sample {
    pub region: Region,
    pub begin: f64,
    pub cursor: f64,
    pub pitch: f64,
    pub level: f64,
    pub pan: f64,
    /// Opening (true) or closing (false) when this voice plays a door.
    pub door: Option<bool>,
    left: f64,
    right: f64,
    looped: bool,
    end: f64,
}

impl Default for Sample {
    fn default() -> Self {
        Self {
            region: [0; 2],
            begin: 0.,
            cursor: 0.,
            pitch: 0.,
            level: 0.,
            pan: 0.,
            door: None,
            left: 0.,
            right: 0.,
            looped: false,
            end: f64::INFINITY,
        }
    }
}

/// Level, pitch and pan of a voice for one block.
pub(super) struct Mix(pub f64, pub f64, pub f64);

impl Sample {
    pub(super) fn active(&self) -> bool {
        self.region[1] > 0
    }

    pub(super) fn stop(&mut self) {
        self.region[1] = 0;
    }

    pub(super) fn enable(region: Region, mix: Mix, begin: f64, duration: f64) -> Self {
        Self {
            region,
            level: mix.0,
            pitch: mix.1,
            pan: mix.2,
            begin,
            end: begin + duration,
            ..Self::default()
        }
    }

    pub(super) fn looping(region: Region) -> Self {
        Self {
            looped: true,
            ..Self::enable(region, Mix(0., 1., 0.), 0., f64::INFINITY)
        }
    }

    pub(super) fn mix(
        &mut self,
        bank: &Bank,
        [left, right]: [&mut [f32]; 2],
        at: f64,
        ratio: f64,
        Mix(level, pitch, pan): Mix,
    ) {
        if !self.active() || (self.cursor == 0. && at < self.begin) {
            return;
        }
        let frames = self.region[1];
        let n = frames as f64;
        let size = left.len() as f64;
        let gain = level * ramp(0., 0.24, self.end - at) / 32768.;
        if at >= self.end {
            self.stop();
            return;
        }
        let step = pitch * ratio;
        let l = gain * (1. - pan).sqrt();
        let r = gain * (1. + pan).sqrt();
        let dl = (l - self.left) / size;
        let dr = (r - self.right) / size;
        if self.looped && level < 0.00001 && self.left == 0. && self.right == 0. {
            self.cursor = (self.cursor + size * step) % n;
            return;
        }
        let samples = bank.part(self.region);
        let (mut x, mut vl, mut vr) = (self.cursor, self.left, self.right);
        for (left, right) in left.iter_mut().zip(right) {
            if x >= n {
                if !self.looped {
                    self.region[1] = 0;
                    break;
                }
                x -= n;
            }
            let j = x as usize;
            let f = x - j as f64;
            let a = 2 * j;
            let b = if j + 1 < frames { a + 2 } else { 0 };
            let at = |a: usize, b: usize| {
                f64::from(samples[a]) + f * (f64::from(samples[b]) - f64::from(samples[a]))
            };
            vl += dl;
            vr += dr;
            *left = (f64::from(*left) + vl * at(a, b)) as f32;
            *right = (f64::from(*right) + vr * at(a + 1, b + 1)) as f32;
            x += step;
        }
        self.cursor = x;
        self.left = l;
        self.right = r;
    }
}
