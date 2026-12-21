//! The air compressors under the train and the dryer which blows off when
//! they stop (`compressor` in public/audio/rail.js).
use super::{TAU, ramp, sin, smooth, unit};

/// Shaft or rotor frequency in Hz at full speed and the relative levels of
/// its first partials, then the share of broadband noise, its beat with the
/// shaft and the level. A piston machine thumps with every stroke, a screw
/// one hums at the mesh of its lobes, a scroll one is quiet. Which fleet has
/// which is an assumption by age; see docs/seoul-audio.md.
struct Kind {
    hz: f64,
    partials: &'static [f64],
    noise: f64,
    beat: f64,
    level: f64,
}
static PISTON: Kind = Kind {
    hz: 24.3,
    partials: &[0.3, 0.52, 0.86, 0.21, 0.17, 0.4, 0.1, 0.13, 0.22],
    noise: 0.34,
    beat: 0.85,
    level: 0.15,
};
static SCREW: Kind = Kind {
    hz: 49.2,
    partials: &[0.31, 0.12, 0.08, 0.1, 0.72, 0.05, 0.04, 0.06, 0.09, 0.38],
    noise: 0.27,
    beat: 0.2,
    level: 0.135,
};
static SCROLL: Kind = Kind { hz: 48.7, partials: &[0.55, 0.34, 0.09, 0.12], noise: 0.16, beat: 0.12, level: 0.09 };

fn kind(code: &str, number: &str) -> &'static Kind {
    match (code, number) {
        ("Kb" | "Kj" | "Kk" | "Kl" | "Km" | "Kn" | "Kp", _) => &SCROLL,
        ("K4" | "K5" | "K6" | "K7" | "K8" | "Ka", _) | (_, "311047" | "5111") => &PISTON,
        _ => &SCREW,
    }
}

pub(super) struct Pump {
    kind: &'static Kind,
    pub spin: f64,
    gain: f64,
    phase: f64,
    hiss: f64,
    air: f64,
    /// Time since the dryer opened.
    pub purge: Option<f64>,
}
/// Where the nearest compressor is heard from.
pub(super) struct Ear {
    /// Metres ahead.
    pub at: f64,
    pub outside: f64,
    pub cab: f64,
    pub window: f64,
}

impl Pump {
    pub fn new(code: &str, number: &str) -> Self {
        Self { kind: kind(code, number), spin: 0., gain: 0., phase: 0., hiss: 0., air: 0., purge: None }
    }

    /// Runs up and down in simulated time, but keeps its pitch at every speed
    /// of the game. `[hz, dt, rate]` are the sample rate, the length of the
    /// block and the speed of the game.
    pub fn render(
        &mut self,
        [left, right]: [&mut [f32]; 2],
        on: bool,
        ear: &Ear,
        [fs, dt, rate]: [f64; 3],
        mut random: impl FnMut() -> f64,
    ) {
        let pull = if on { 3.1 } else { 4.6 };
        self.spin = smooth(self.spin, f64::from(on), 1. - (-dt * rate * pull).exp());
        if !on && self.spin < 0.0005 {
            self.spin = 0.;
        }
        if self.spin == 0. && self.purge.is_none() {
            return;
        }
        let &Kind { hz, partials, noise, beat, level } = self.kind;
        let apart = ear.at.abs() / 8.;
        let gain = (1. + 0.25 * ear.outside - 0.1 * ear.cab) / (1. + apart * apart);
        let step = hz * (0.22 + 0.78 * self.spin) / fs;
        let loud = level * self.spin * gain;
        let slew = 1. - (-1. / (fs * 0.02)).exp();
        let low = 1. - (-TAU * 920. / fs).exp();
        let wide = 1. - (-TAU * 2300. / fs).exp();
        let age = rate / fs;
        // From the side windows a train lies left and right, else ahead.
        let side = if ear.at == 0. { 0. } else { ear.at.signum() };
        let pan = side * unit(apart * 0.4) * (0.1 + 0.5 * ear.window + 0.25 * ear.outside);
        let (l, r) = ((1. - pan).sqrt(), (1. + pan).sqrt());
        for (left, right) in left.iter_mut().zip(right) {
            self.gain += slew * (loud - self.gain);
            self.phase += step;
            if self.phase >= 1. {
                self.phase -= 1.;
            }
            let (n, p) = (random(), self.phase);
            self.hiss += low * (n - self.hiss);
            self.air += wide * (n - self.air);
            let mut tone = 0.;
            for (k, partial) in partials.iter().enumerate() {
                tone += partial * sin((k + 1) as f64 * p);
            }
            let stroke = 0.5 + 0.5 * sin(3. * p);
            let mut sample = self.gain * (0.42 * tone + noise * self.hiss * (1. - beat + 2. * beat * stroke * stroke));
            if let Some(t) = self.purge {
                sample += 0.46
                    * gain
                    * ramp(0., 0.006, t)
                    * (0.8 * (-13. * t).exp() + 0.2 * (-3.4 * t).exp())
                    * (n - self.air);
                self.purge = Some(t + age).filter(|t| *t <= 1.6);
            }
            *left = (f64::from(*left) + l * sample) as f32;
            *right = (f64::from(*right) + r * sample) as f32;
        }
    }
}
