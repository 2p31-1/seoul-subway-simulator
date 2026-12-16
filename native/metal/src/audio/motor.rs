use super::{DT, Envelope, Osc, Pattern, RATE, pulse, ramp, sine};
use std::f32::consts::{PI, TAU};

#[derive(Default)]
struct Slot {
    osc: Osc,
    hz: f32,
    target: f32,
    weight: f32,
}

impl Slot {
    fn set(&mut self, hz: f32, weight: f32) {
        // Hold the outgoing pitch during release. A reused silent slot
        // starts at its new pitch rather than gliding across the gap.
        if weight > 0. {
            if self.weight < 0.00001 {
                self.osc = Osc::default();
            }
            self.hz = hz;
        }
        self.target = weight;
    }

    fn step(&mut self) -> Option<f32> {
        self.weight += (self.target - self.weight) * (DT / 0.018);
        if self.target == 0. && self.weight < 0.00001 {
            self.weight = 0.;
            return None;
        }
        Some(self.osc.step(self.hz))
    }
}

#[derive(Default)]
pub(super) struct Motor {
    smooth_launch: bool,
    low: [Slot; 2],
    upper: [Slot; 2],
    brake: [Slot; 2],
    electrical: Osc,
    tooth: Osc,
    wheel: f32,
    flutter: f32,
    electrical_ratio: f32,
    mesh_ratio: f32,
    synchronous: bool,
    separate_brake: bool,
    field: f32,
    upper_level: f32,
    spread: f32,
    first: f32,
    third: f32,
}

impl Motor {
    pub(super) fn prepare(&mut self, p: &Pattern, speed: f32, fleet: u8) {
        self.smooth_launch = fleet == b'7';
        for i in 0..2 {
            self.low[i].set(p.low.hz[i], p.low.weight[i]);
            // Run at fc, not the measured 2fc, so odd orders wrap cleanly.
            self.upper[i].set(0.5 * p.upper.hz[i], p.upper.weight[i]);
            self.brake[i].set(0.5 * p.brake.hz[i], p.brake.weight[i]);
        }
        self.separate_brake = p.brake.hz != [0.; 2];
        self.synchronous = p.synchronous;
        self.electrical_ratio = if p.gear > 0. {
            2. * p.gear / (PI * 0.86)
        } else {
            6.8
        };
        self.mesh_ratio = 14. * p.gear / (PI * 0.86);
        let depth = 0.23 + 0.71 * ramp(0., 14., speed);
        self.first = pulse(1., depth);
        self.third = pulse(3., depth);
        self.field = p.field;
        self.upper_level = p.upper_level;
        self.spread = p.spread;
    }

    pub(super) fn sample(&mut self, env: &Envelope, speed: f32, roll: f32) -> (f32, f32) {
        let regen = 0.88 * env.regen;
        let load = env.power + regen;
        let slip = if self.synchronous { 0. } else { env.slip };
        let phase = self
            .electrical
            .step((speed * self.electrical_ratio + slip).max(0.));
        let (s, c) = (2. * TAU * phase).sin_cos();
        // Bounded phase jitter broadens the ridge without wandering off pitch.
        self.flutter += (roll - self.flutter) * (220. / RATE);
        let mut low = 0.;
        for slot in &mut self.low {
            if let Some(p) = slot.step() {
                low += slot.weight * sine(p + 0.12 * self.flutter);
            }
        }

        // On 762 let the main pitch emerge before the electrical sidebands.
        // At launch those close neighbours beat audibly at twice the electrical
        // frequency. Shape gains on the sample clock, not the pitch.
        let (onset, modulation) = if self.smooth_launch && load > 0. {
            let powered = env.power / load;
            (
                1. - powered * 0.85 * (1. - ramp(0., 0.95, speed)),
                1. - powered * 0.93 * (1. - ramp(1., 4., speed)),
            )
        } else {
            (1., 1.)
        };
        let width = if self.synchronous { 0.16 } else { 0.68 };
        let drive = if self.separate_brake { env.power } else { load };
        let mut upper = 0.;
        let mut odd = 0.;
        for (slots, level, amplitude, quadrature) in [
            (
                &mut self.upper,
                drive,
                self.upper_level * (1. + width * c * modulation),
                self.upper_level * 0.26 * s * modulation,
            ),
            (&mut self.brake, regen, 1. + 1.08 * c, 0.),
        ] {
            for slot in slots {
                if let Some(p) = slot.step() {
                    if level < 0.00001 {
                        continue;
                    }
                    // Double/triple angle identities reuse one sin_cos per
                    // voice for both sidebands and the two PWM groups.
                    let (a, b) = (TAU * (p + self.spread * self.flutter)).sin_cos();
                    let gain = level * slot.weight;
                    upper += gain * (amplitude * 2. * a * b + quadrature * (b * b - a * a));
                    odd += gain * a * (self.first + self.third * (3. - 4. * a * a));
                }
            }
        }
        // Native cab mix: compensate the narrow carriers for the output
        // trim while keeping the lower ridge under the body resonances.
        let field = self.field
            * (load * low * (1. + 0.21 * c * modulation)
                + 1.75 * upper
                + 0.8 * odd * sine(3. * phase) * modulation);
        let locked = ramp(4., 17., speed);
        let magnetic = load
            * (0.013 * s
                + 0.005 * sine(4. * phase + 0.11)
                + (0.006 + 0.015 * locked) * sine(6. * phase)
                + 0.004 * locked * sine(12. * phase));

        // Mechanical orders follow the axle, never the signed electrical slip.
        let gears = if self.mesh_ratio > 0. {
            self.wheel = (self.wheel + speed * DT / (PI * 0.86)).fract();
            let tooth = self.tooth.step(speed * self.mesh_ratio) + self.flutter;
            ramp(0.3, 4., speed)
                * (0.004 + 0.008 * load)
                * (sine(tooth) + 0.24 * sine(2. * tooth))
                * (1. + 0.13 * sine(2. * self.wheel) + 0.34 * roll)
        } else {
            0.
        };
        (env.gain * onset * (field + magnetic), env.gain * gears)
    }
}
