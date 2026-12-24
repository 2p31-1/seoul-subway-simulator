//! The recorded sound bank, the synthesized Korean doors and one sample
//! voice. field.wav is embedded so that no host has to copy it: CC0 source
//! recordings, see native/assets/licenses/audio.md.
use super::{ramp, sin};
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
    pub hz: f64,
    regions: &'static [(String, Region)],
}

impl Bank {
    pub(super) fn new(code: &str) -> Self {
        let field = field();
        let (doors, motion) = korean_doors(field.pcm.len() / 2, field.hz, code);
        Self {
            field: &field.pcm,
            doors,
            motion,
            hz: field.hz,
            regions: &field.regions,
        }
    }

    pub(super) fn region(&self, key: &str) -> Region {
        self.regions.iter().find(|(k, _)| k == key).unwrap().1
    }

    /// The door cue for a time rate. Only 2x and 4x have their own render.
    pub(super) fn door(&self, opening: bool, rate: f64) -> Region {
        let i = if rate == 2. {
            1
        } else if rate == 4. {
            2
        } else {
            0
        };
        self.motion[i][opening as usize]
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

// Closing warnings, calibrated from the frequency bands in docs/seoul-audio.md.
// Play the warning behind the last syllables of the spoken cue and during
// travel. Opening is mechanical only. Time is relative to the door event.
fn door_warning(profile: Profile, t: f64, rate: f64) -> f64 {
    if !(0. ..2.57).contains(&t) {
        return 0.;
    }
    let gate = ramp(0., 0.025, t) * ramp(0., 0.1, 2.57 - t);
    match profile {
        Profile::Korail => {
            let phase = 541. * t / rate + 0.077 * sin(3.8 * t / rate) + 0.014 * sin(13. * t / rate);
            gate * (0.116 + 0.009 * sin(6.3 * t))
                * (sin(phase) + 0.41 * sin(3. * phase) + 0.11 * sin(5. * phase))
        }
        Profile::Metro => {
            let high = (t % 0.91) < 0.495;
            let age = t % 0.91 - if high { 0. } else { 0.495 };
            let phase = if high { 823. } else { 671. } * age / rate;
            let edge =
                ramp(0., 0.016, age) * ramp(0., 0.021, if high { 0.495 } else { 0.415 } - age);
            gate * edge
                * (0.119 + 0.031 * (-9. * age).exp())
                * (sin(phase) + 0.16 * sin(2. * phase) + 0.084 * sin(3. * phase))
        }
        _ => {
            let bell = |x: f64, f: f64| {
                if x < 0. {
                    return 0.;
                }
                ramp(0., 0.007, x)
                    * (-4.1 * x).exp()
                    * (sin(x * f / rate) + 0.24 * sin(x * f * 2.008 / rate))
            };
            if profile == Profile::Urban {
                let age = t % 1.09;
                gate * (0.165 * bell(age, 836.) + 0.19 * bell(age - 0.294, 698.))
            } else {
                gate * (0.16 * bell(t, 532.)
                    + 0.17 * bell(t - 0.69, 532.)
                    + 0.15 * bell(t - 1.31, 799.)
                    + 0.14 * bell(t - 1.53, 1066.))
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Profile {
    Korail,
    Metro,
    Urban,
    Other,
}

// Rendered once per train. The panel and strike timelines follow the web
// Simulation.step, including the final mechanical lock at 3.60 s.
fn korean_doors(first: usize, hz: f64, code: &str) -> (Vec<i16>, [[Region; 2]; 3]) {
    let profile = match code.as_bytes().get(1) {
        Some(b'1' | b'c' | b'd' | b'f' | b'h' | b'i') => Profile::Korail,
        Some(b'2'..=b'4') => Profile::Metro,
        Some(b'5'..=b'8') => Profile::Urban,
        _ => Profile::Other,
    };
    let mut pcm = Vec::new();
    let mut regions = [[[0; 2]; 2]; 3];
    let mut seed = 1911_i32;
    // Envelope and motion follow simulated seconds. Render oscillators in
    // real seconds so the warning keeps its pitch even at 4x.
    for (row, rate) in regions.iter_mut().zip([1., 2., 4.]) {
        for (region, opening) in row.iter_mut().zip([false, true]) {
            let length = (if opening { 2.36 } else { 3.82 } * hz / rate).ceil() as usize;
            let start = pcm.len() / 2;
            *region = [first + start, length];
            let (from, to) = if opening { (0.15, 1.97) } else { (1.48, 3.38) };
            let echo = (hz * 0.019).round() as usize;
            let (mut phase, mut roller, mut low, mut high) = (0., 0., 0., 0.);
            for i in 0..length {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                let noise = f64::from(seed) / 2147483648.;
                low += 0.065 * (noise - low);
                high += 0.4 * (noise - high);
                let t = i as f64 * rate / hz;
                let slide = t - from;
                let hit = t - to;
                let speed = ramp(0., 0.32, slide) * ramp(0., 0.38, -hit);
                phase += (if opening { 292. } else { 247. } + 187. * speed + 5. * sin(5. * t)) / hz;
                roller += (13. + 19. * speed) / hz;
                let mut val = speed
                    * ((0.58 + 0.15 * sin(roller)) * low
                        + 0.073 * (high - low)
                        + 0.047 * sin(phase)
                        + 0.024 * sin(phase * 2.012)
                        + 0.009 * sin(phase * 4.018));
                if slide > -0.09 && slide < 0.72 {
                    val += (noise - high) * 0.33 * (-7. * (slide + 0.09)).exp();
                }
                // Paired door leaves reach the stops slightly apart. A separate,
                // much brighter snap marks the interlock after the rubber seal
                // compresses.
                let knock = |x: f64, f: f64| {
                    if !(0. ..=0.29).contains(&x) {
                        return 0.;
                    }
                    (0.43 * sin(f * x / rate) + 0.21 * sin(2.91 * f * x / rate)) * (-27. * x).exp()
                        + 0.47 * noise * (-56. * x).exp()
                };
                val += 0.46 * knock(slide + 0.071, 206.)
                    + knock(hit, if opening { 112. } else { 89. })
                    + 0.61 * knock(hit - 0.067, 127.);
                val += 0.49 * knock(hit + if opening { -0.13 } else { -0.22 }, 338.);
                if !opening {
                    val += door_warning(profile, t - 0.92, rate);
                }
                let reflection = if i < echo {
                    0.
                } else {
                    f64::from(pcm[2 * (start + i - echo)]) / 32768.
                };
                let value = (31000. * (val + 0.14 * reflection).tanh()) as i16;
                pcm.extend([value, value]);
            }
        }
    }
    (pcm, regions)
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
