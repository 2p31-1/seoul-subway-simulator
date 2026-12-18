//! src/scene/adaptive.ts
use crate::js;

/// A single slow frame or a paused tab must not ratchet quality down.
/// Respond to sustained frame times, keeping a wider margin for recovery
/// than for a reduction. High/low presets bypass this policy.
#[derive(Clone, Debug)]
pub struct ResolutionPolicy {
    pub scale: f64,
    previous: f64,
    frames: f64,
    slow: f64,
    total: f64,
    stable: f64,
}

impl Default for ResolutionPolicy {
    fn default() -> Self {
        Self { scale: 1., previous: 0., frames: 0., slow: 0., total: 0., stable: 0. }
    }
}

impl ResolutionPolicy {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn reset(&mut self) {
        self.stable = 0.;
        self.previous = 0.;
        self.clear();
        self.scale = 1.;
    }
    fn clear(&mut self) {
        self.slow = 0.;
        self.frames = 0.;
        self.total = 0.;
    }
    /// True when the scale changed.
    pub fn sample(&mut self, now: f64) -> bool {
        let dt = now - self.previous;
        let first = self.previous == 0.;
        self.previous = now;
        if first || dt <= 0. {
            return false;
        }
        if dt > 250. {
            self.stable = 0.;
            self.clear();
            return false;
        }
        self.total += js::min(dt, 80.);
        self.frames += 1.;
        if dt > 28. {
            self.slow += 1.;
        }
        if self.total < 1350. {
            return false;
        }
        let (mean, fraction) = (self.total / self.frames, self.slow / self.frames);
        self.clear();
        let previous = self.scale;
        if mean > 31. && fraction > 0.4 {
            self.stable = 0.;
            self.scale = js::max(64., js::round(previous * 100.) - 12.) / 100.;
        } else if previous < 1. && mean < 21.5 && fraction < 0.08 {
            self.stable += 1.;
            if self.stable >= 3. {
                self.stable = 0.;
                self.scale = js::min(100., js::round(previous * 100.) + 12.) / 100.;
            }
        } else {
            self.stable = 0.;
        }
        previous != self.scale
    }
}
