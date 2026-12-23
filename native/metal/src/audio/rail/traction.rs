//! Inverter ridges, magnetic orders and gear mesh of one vehicle type.
use super::{TAU, bands, ramp, sin, smooth, unit};

#[derive(Clone, Copy, Default)]
struct Voice {
    phase: f64,
    step: f64,
    pitch: f64,
    gain: f64,
    level: f64,
}

// Audible magnetic force components rather than a square-wave inverter
// output. Each ridge has two phase accumulators so a pulse-pattern change
// can release the old tone while the new one starts, in either direction.
struct Ridge {
    hz: Vec<f64>,
    slots: Vec<usize>,
    voices: [Voice; 2],
    inv: f64,
    spread: f64,
    slew: f64,
    fade: f64,
    quadrature: f64,
    odd: f64,
}

impl Ridge {
    fn new(rows: &[[f64; 5]], column: usize, rate: f64, spread: f64) -> Self {
        let hz: Vec<f64> = rows
            .iter()
            .map(|row| {
                if row[column] == 0. {
                    row[2]
                } else {
                    row[column]
                }
            })
            .collect();
        let mut slots = vec![0];
        for i in 1..rows.len() {
            let jump = rows[i][0] - rows[i - 1][0] < 0.31 && (hz[i] - hz[i - 1]).abs() > 90.;
            slots.push(slots[i - 1] ^ jump as usize);
        }
        let voice = |phase| Voice {
            phase,
            ..Voice::default()
        };
        let inv = 1. / rate;
        Self {
            hz,
            slots,
            voices: [voice(0.), voice(0.31)],
            inv,
            spread,
            slew: 1. - (-inv / 0.008).exp(),
            fade: 1. - (-inv / 0.018).exp(),
            quadrature: 0.,
            odd: 0.,
        }
    }

    fn set(&mut self, i: usize, t: f64, gain: f64, extension: f64) {
        let (a, b) = (self.slots[i - 1], self.slots[i]);
        if a == b {
            self.voices[a].pitch = (smooth(self.hz[i - 1], self.hz[i], t) + extension) * self.inv;
            self.voices[a].level = gain;
            self.voices[1 - a].level = 0.;
        } else {
            self.voices[a].pitch = self.hz[i - 1] * self.inv;
            self.voices[b].pitch = self.hz[i] * self.inv;
            self.voices[a].level = gain * (1. - t).sqrt();
            self.voices[b].level = gain * t.sqrt();
        }
    }

    fn sample(&mut self, flutter: f64, pwm: Option<(f64, f64)>) -> f64 {
        let (mut tone, mut quad, mut odd) = (0., 0., 0.);
        for v in &mut self.voices {
            if v.gain < 0.00001 {
                if v.level == 0. {
                    continue;
                }
                v.step = v.pitch;
            }
            v.gain += self.fade * (v.level - v.gain);
            v.step += self.slew * (v.pitch - v.step);
            v.phase += v.step * (1. + self.spread * flutter);
            // The measured centre represents 2fc. Wrap after two periods to
            // keep the odd components at fc and 3fc phase-continuous.
            if v.phase >= 2. {
                v.phase -= 2.;
            }
            tone += v.gain * sin(v.phase);
            if let Some((first, third)) = pwm {
                quad += v.gain * sin(v.phase + 0.25);
                odd += v.gain * (first * sin(0.5 * v.phase) + third * sin(1.5 * v.phase));
            }
        }
        self.quadrature = quad;
        self.odd = odd;
        tone
    }
}

// A centred bipolar pulse with duty d has coefficient 4 sin(nπd)/(πn).
// Project the three phases at the peak of the third electrical order:
// their relative currents are +½, +½, -1. Keep just the audible odd
// carrier groups. The measured centre and its sidebands supply order 2.
fn pulse_group(n: f64, depth: f64) -> f64 {
    let w = std::f64::consts::PI * n;
    8. / (3. * w) * ((w * (0.5 + 0.25 * depth)).sin() - (w * (0.5 - 0.5 * depth)).sin())
}

// Unit-peak bandpass for a damped mechanical mode. Keeping the centre
// fixed lets rising electrical and tooth orders excite it only in passing.
pub(super) struct BodyMode {
    a: f64,
    b: f64,
    c: f64,
    x: f64,
    xx: f64,
    y: f64,
    yy: f64,
}

impl BodyMode {
    pub(super) fn new(rate: f64, hz: f64, q: f64) -> Self {
        let w = TAU * hz / rate;
        let alpha = w.sin() / (2. * q);
        Self {
            a: 2. * w.cos() / (1. + alpha),
            b: (alpha - 1.) / (1. + alpha),
            c: alpha / (1. + alpha),
            x: 0.,
            xx: 0.,
            y: 0.,
            yy: 0.,
        }
    }

    pub(super) fn sample(&mut self, x: f64) -> f64 {
        let y = self.c * (x - self.xx) + self.a * self.y + self.b * self.yy;
        self.xx = self.x;
        self.x = x;
        self.yy = self.y;
        self.y = y;
        y
    }
}

/// Controls of the running mix for one block.
pub(super) struct Motion {
    pub speed: f64,
    pub outside: f64,
    pub linear: bool,
    /// Vehicle and listener level. Kp's near-zero mechanical level does not
    /// attenuate the field of the linear motor. It has neither tooth sound
    /// nor rolling contact.
    pub level: f64,
}

/// What the drive reads from the running mix for one sample.
pub(super) struct Axle {
    pub flutter: f64,
    pub secondary: f64,
    pub wheel: f64,
    pub mesh: f64,
    pub contact: f64,
}

pub(super) struct Drive {
    rows: &'static [[f64; 5]],
    stepped: bool,
    pub(super) synchronous: bool,
    end: f64,
    field: f64,
    upper_level: f64,
    lower: Ridge,
    upper: Ridge,
    braking: Option<Ridge>,
    frame: BodyMode,
    cover: BodyMode,
    fade: f64,
    pub(super) color: f64,
    load: f64,
    gain: f64,
    pub(super) far: f64,
    first: f64,
    third: f64,
    target: f64,
    level: f64,
    gear: f64,
    locked: f64,
}

impl Drive {
    pub(super) fn new(rate: f64, code: &str, key: &str) -> Self {
        let rows = bands::ridges(key);
        let stepped = matches!(key, "311047" | "5111");
        let synchronous = key == "K5";
        let spread = match key {
            "K2" | "Kk" => 0.78,
            "K9" => 0.32,
            "2058" => 0.074,
            "2045" => 0.045,
            _ => 0.021,
        };
        Self {
            rows,
            stepped,
            synchronous,
            end: if key == "Ko" {
                56.
            } else {
                (rows[rows.len() - 1][0] + 4.).max(20.)
            },
            // Relative levels of the narrow upper ridge against the broadband
            // background in the reference clips. The 312025 braking tone is
            // more prominent than its power tone.
            field: if key == "5111" {
                0.043
            } else if code == "K2" {
                0.039
            } else {
                0.027
            },
            upper_level: match key {
                "312025" => 0.61,
                "312014" => 0.58,
                "311047" => 0.79,
                _ => 1.,
            },
            lower: Ridge::new(rows, 1, rate, if stepped { 0.06 } else { 0.12 }),
            upper: Ridge::new(rows, 2, rate, spread),
            // Some recordings contain a distinct regenerative carrier. Don't
            // sweep through the intervening frequencies on a notch change.
            braking: rows
                .iter()
                .any(|row| row[4] != 0.)
                .then(|| Ridge::new(rows, 4, rate, spread)),
            frame: BodyMode::new(rate, if stepped { 242. } else { 173. }, 3.2),
            cover: BodyMode::new(rate, if synchronous { 436. } else { 684. }, 4.6),
            fade: 1. - (-1. / (rate * 0.026)).exp(),
            color: 1. - (-48. / rate).exp(),
            load: 0.,
            gain: 0.,
            far: 0.,
            first: 0.,
            third: 0.,
            target: 0.,
            level: 0.,
            gear: 0.,
            locked: 0.,
        }
    }

    pub(super) fn prepare(&mut self, motion: &Motion, power: f64, braking: f64) {
        let speed = motion.speed;
        let rows = self.rows;
        let mut i = 1;
        while i < rows.len() - 1 && speed > rows[i][0] {
            i += 1;
        }
        let (a, b) = (&rows[i - 1], &rows[i]);
        let t = unit((speed - a[0]) / (b[0] - a[0]));
        let share = smooth(a[3], b[3], t);
        // Fade the measured low-speed pattern into rotation-locked orders.
        // Never hold the last measured pitch indefinitely at line speed.
        let tail = 1. - ramp(0.5 * self.end, self.end, speed);
        let extension = (speed - b[0]).max(0.);
        let drive = unit(power) * ramp(0.01, 0.53, speed);
        let brake = unit(braking) * ramp(0.7, 2.2, speed);
        let total = unit(drive + 0.88 * brake);
        self.lower
            .set(i, t, (1. - share) * total * tail, extension * 34.);
        let upper = if self.braking.is_some() { drive } else { total };
        self.upper.set(i, t, share * upper * tail, extension * 53.);
        if let Some(ridge) = &mut self.braking {
            ridge.set(i, t, share * 0.88 * brake * tail, extension * 53.);
        }
        self.target = total;
        let depth = 0.23 + 0.71 * ramp(0., 14., speed);
        self.first = pulse_group(1., depth);
        self.third = pulse_group(3., depth);
        self.level = motion.level;
        self.gear = if motion.linear {
            0.
        } else {
            ramp(0.3, 4., speed) * (0.7 + 0.3 * motion.outside)
        };
        self.locked = ramp(4., 17., speed);
    }

    pub(super) fn sample(&mut self, axle: &Axle, p: f64, rotor_wobble: f64) -> f64 {
        self.load += self.fade * (self.target - self.load);
        self.gain += self.fade * (self.level - self.gain);
        let flutter = axle.flutter;
        let pwm = Some((self.first, self.third));
        let low = self.lower.sample(flutter, None);
        let drive = self.upper.sample(flutter, pwm);
        let (brake, brake_odd) = self
            .braking
            .as_mut()
            .map_or((0., 0.), |r| (r.sample(flutter, pwm), r.odd));
        // Sidebands of the measured centre move apart by twice the electrical
        // frequency on each side. Sine and cosine weights let the two sides
        // differ in strength, as on 312025 under power and in regeneration.
        let s = sin(2. * p);
        let c = sin(2. * p + 0.25);
        let width = if self.synchronous {
            0.16
        } else if self.stepped {
            0.32
        } else {
            0.68
        };
        let upper = self.upper_level
            * (drive * (1. + width * c) + 0.26 * self.upper.quadrature * s)
            + brake * (1. + 1.08 * c);
        let pulses = (self.upper.odd + brake_odd) * sin(3. * p);
        let field = self.field * (upper + low * (1. + 0.21 * c) + 0.65 * pulses);
        let magnetic = self.load
            * (0.011 * s
                + 0.005 * sin(4. * p + 0.11)
                + (0.004 + 0.009 * self.locked) * sin(6. * p)
                + 0.004 * self.locked * sin(12. * p));
        let tooth = axle.mesh + rotor_wobble + flutter * 1.3;
        let mesh = self.gear
            * (0.003 + 0.007 * self.load)
            * (sin(tooth) + 0.23 * sin(2. * tooth))
            * (1. + 0.13 * sin(2. * axle.wheel) + 0.47 * axle.contact);
        let excitation = field + magnetic + mesh;
        let body = self
            .frame
            .sample(excitation + 0.07 * self.load * axle.contact);
        let cover = self
            .cover
            .sample(excitation + 0.08 * self.load * axle.contact);
        self.far = self.gain
            * (0.007 * self.load * (sin(2. * axle.secondary) + 0.55 * sin(6. * axle.secondary))
                + 0.35 * body
                - 0.23 * cover);
        self.gain * (excitation + 0.52 * body + 0.26 * cover)
    }
}
