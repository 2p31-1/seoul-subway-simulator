//! One transfer cue or spoken line beside the train, like an
//! AudioBufferSourceNode with its gain node.
use super::RATE;
use std::sync::Arc;

pub(super) struct Tune {
    pub id: u64,
    pub volume: f32,
    /// Sample rate of the buffer.
    pub hz: f32,
    pub channels: Arc<[Vec<f32>; 2]>,
}

pub(super) struct Player {
    tune: Tune,
    cursor: f64,
    gain: f32,
    target: f32,
    step: f32,
    /// Frames until a stop takes effect.
    left: Option<usize>,
}

impl Player {
    pub(super) fn new(tune: Tune) -> Self {
        Self {
            cursor: 0.,
            gain: tune.volume.clamp(0., 1.),
            target: tune.volume.clamp(0., 1.),
            step: 1.,
            left: None,
            tune,
        }
    }

    pub(super) fn id(&self) -> u64 {
        self.tune.id
    }

    pub(super) fn set_volume(&mut self, volume: f32, seconds: f32) {
        if self.left.is_none() {
            self.target = volume.clamp(0., 1.);
            // Never step the gain of a sounding cue.
            self.step = (self.target - self.gain).abs() / (seconds.max(0.005) * RATE);
        }
    }

    pub(super) fn stop(&mut self, seconds: f32) {
        self.set_volume(0., seconds);
        self.left = Some((seconds.max(0.005) * RATE) as usize);
    }

    /// Add to the mix. False when the cue has ended.
    pub(super) fn mix(&mut self, left: &mut [f32], right: &mut [f32]) -> bool {
        let [a, b] = &*self.tune.channels;
        let frames = a.len().min(b.len());
        for (left, right) in left.iter_mut().zip(right) {
            let i = self.cursor as usize;
            if i >= frames || self.left == Some(0) {
                return false;
            }
            if let Some(n) = &mut self.left {
                *n -= 1;
            }
            let t = self.cursor.fract() as f32;
            let at = |x: &[f32]| x[i] + t * (x.get(i + 1).copied().unwrap_or(0.) - x[i]);
            self.gain += (self.target - self.gain).clamp(-self.step, self.step);
            *left += self.gain * at(a);
            *right += self.gain * at(b);
            self.cursor += f64::from(self.tune.hz / RATE);
        }
        true
    }
}

/// Mono samples at `hz` converted to both channels of the output rate. Voices
/// come at 22 kHz, where the linear steps of Player would be audible.
pub(super) fn resample(x: &[f32], hz: f64) -> [Vec<f32>; 2] {
    const HALF: isize = 16;
    let step = hz / f64::from(RATE);
    let cutoff = step.recip().min(1.);
    let frames = (x.len() as f64 / step) as usize;
    let out: Vec<f32> = (0..frames)
        .map(|i| {
            let at = i as f64 * step;
            let first = at.floor() as isize - HALF + 1;
            let mut sum = 0.;
            for k in first..first + 2 * HALF {
                let Some(&v) = usize::try_from(k).ok().and_then(|k| x.get(k)) else {
                    continue;
                };
                let t = (at - k as f64) * std::f64::consts::PI;
                let sinc = if t.abs() < 1e-9 {
                    1.
                } else {
                    (t * cutoff).sin() / (t * cutoff)
                };
                let window = 0.5 + 0.5 * (t / HALF as f64).cos();
                sum += f64::from(v) * cutoff * sinc * window;
            }
            sum as f32
        })
        .collect();
    [out.clone(), out]
}
