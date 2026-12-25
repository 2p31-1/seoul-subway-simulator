//! One transfer cue or spoken line beside the train, like an
//! AudioBufferSourceNode with its gain node.
use super::RATE;
use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering},
};

pub(super) struct Tune {
    pub id: u64,
    pub volume: f32,
    /// Sample rate of the buffer.
    pub hz: f32,
    pub source: Source,
}

pub(super) enum Source {
    /// Complete, left and right.
    Cue(Arc<[Vec<f32>; 2]>),
    /// Mono, and it may still grow while it plays.
    Voice(Arc<Stream>),
}

/// Samples of a line which the app thread adds and the audio thread plays.
/// Neither waits for the other.
pub(super) struct Stream {
    samples: Box<[AtomicU32]>,
    written: AtomicUsize,
    closed: AtomicBool,
}

impl Stream {
    /// Room for so many samples. What is not used costs no memory: large
    /// blocks come from the system as pages which are only there once written.
    pub(super) fn new(room: usize) -> Self {
        Self {
            // SAFETY: zero is a valid AtomicU32.
            samples: unsafe { Box::new_zeroed_slice(room).assume_init() },
            written: AtomicUsize::new(0),
            closed: AtomicBool::new(false),
        }
    }

    /// Only one thread adds. What does not fit is left out.
    pub(super) fn add(&self, more: &[f32]) {
        let at = self.written.load(Ordering::Relaxed);
        let more = &more[..more.len().min(self.samples.len() - at)];
        for (cell, x) in self.samples[at..].iter().zip(more) {
            cell.store(x.to_bits(), Ordering::Relaxed);
        }
        self.written.store(at + more.len(), Ordering::Release);
    }

    /// Nothing more comes.
    pub(super) fn close(&self) {
        self.closed.store(true, Ordering::Release);
    }

    pub(super) fn closed(&self) -> bool {
        self.closed.load(Ordering::Acquire)
    }

    pub(super) fn len(&self) -> usize {
        self.written.load(Ordering::Acquire)
    }

    pub(super) fn get(&self, i: usize) -> f32 {
        f32::from_bits(self.samples[i].load(Ordering::Relaxed))
    }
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
        let (frames, more) = match &self.tune.source {
            Source::Cue(channels) => (channels[0].len().min(channels[1].len()), false),
            // Closed first: nothing is added after that.
            Source::Voice(stream) => {
                let closed = stream.closed();
                (stream.len(), !closed)
            }
        };
        for (left, right) in left.iter_mut().zip(right) {
            let i = self.cursor as usize;
            if self.left == Some(0) {
                return false;
            }
            if let Some(n) = &mut self.left {
                *n -= 1;
            }
            if i >= frames {
                if more {
                    // The synthesizer is late: silence until it goes on.
                    continue;
                }
                return false;
            }
            self.gain += (self.target - self.gain).clamp(-self.step, self.step);
            match &self.tune.source {
                Source::Cue(channels) => {
                    let t = self.cursor.fract() as f32;
                    let at = |x: &[f32]| x[i] + t * (x.get(i + 1).copied().unwrap_or(0.) - x[i]);
                    *left += self.gain * at(&channels[0]);
                    *right += self.gain * at(&channels[1]);
                    self.cursor += f64::from(self.tune.hz / RATE);
                }
                // Already at the output rate.
                Source::Voice(stream) => {
                    let x = self.gain * stream.get(i);
                    *left += x;
                    *right += x;
                    self.cursor += 1.;
                }
            }
        }
        true
    }
}

/// Mono samples converted to the output rate as they come. Voices have
/// 22 kHz, where the linear steps of Player would be audible.
pub(super) struct Converter {
    /// The output rate and that of the voice without their common divisor.
    up: usize,
    down: usize,
    /// A windowed sinc for every position between two samples.
    kernels: Vec<[f32; 2 * HALF]>,
    /// The end of what came, and how much of it is gone already.
    kept: Vec<f32>,
    gone: usize,
    made: usize,
}

const HALF: usize = 16;

impl Converter {
    pub(super) fn new(hz: f64) -> Self {
        let (mut a, mut b) = (RATE as usize, (hz.round() as usize).max(1));
        while b > 0 {
            (a, b) = (b, a % b);
        }
        let (up, down) = (RATE as usize / a, (hz.round() as usize).max(1) / a);
        let cutoff = (up as f64 / down as f64).min(1.);
        let kernel = |phase: usize| {
            std::array::from_fn(|k| {
                let at = phase as f64 / up as f64 + HALF as f64 - 1. - k as f64;
                let t = at * std::f64::consts::PI;
                let x = t * cutoff;
                let sinc = if x.abs() < 1e-9 { 1. } else { x.sin() / x };
                (cutoff * sinc * (0.5 + 0.5 * (t / HALF as f64).cos())) as f32
            })
        };
        Self {
            up,
            down,
            kernels: (0..up).map(kernel).collect(),
            // Silence before the first sample.
            kept: vec![0.; HALF - 1],
            gone: 0,
            made: 0,
        }
    }

    /// What the next samples complete, at the end all that is left.
    pub(super) fn convert(&mut self, samples: &[f32], end: bool) -> Vec<f32> {
        self.kept.extend_from_slice(samples);
        let came = self.gone + self.kept.len() - (HALF - 1);
        let total = came * self.up / self.down;
        if end {
            self.kept.resize(self.kept.len() + 2 * HALF, 0.);
        }
        let mut out = Vec::with_capacity(samples.len() * self.up / self.down + 1);
        while !end || self.made < total {
            let at = self.made * self.down;
            let first = at / self.up - self.gone;
            let Some(near) = self.kept.get(first..first + 2 * HALF) else { break };
            let kernel = &self.kernels[at % self.up];
            out.push(near.iter().zip(kernel).map(|(x, k)| x * k).sum());
            self.made += 1;
        }
        let first = (self.made * self.down / self.up - self.gone).min(self.kept.len());
        self.kept.drain(..first);
        self.gone += first;
        out
    }
}
