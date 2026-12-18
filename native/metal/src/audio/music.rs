//! One transfer cue beside the train, like an AudioBufferSourceNode with its
//! gain node.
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
