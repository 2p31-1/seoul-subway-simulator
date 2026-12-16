use super::{DT, Input, Pattern, RATE, ramp};

#[derive(Default)]
pub(super) struct Envelope {
    pub(super) power: f32,
    pub(super) regen: f32,
    pub(super) gain: f32,
    pub(super) slip: f32,
    target_power: f32,
    target_regen: f32,
    target_gain: f32,
    target_slip: f32,
}

impl Envelope {
    pub(super) fn prepare(&mut self, input: Input, p: &Pattern) -> f32 {
        let power = (input.notch as f32 / 5.).clamp(0., 1.) * ramp(0.01, 0.45, input.speed);
        let brake = (-(input.notch as f32) / 8.).clamp(0., 1.);
        let regen = if input.notch <= -9 {
            0.
        } else {
            brake * ramp(0.7, 2.2, input.speed)
        };
        self.target_power = power;
        self.target_regen = regen;
        let slip_hz = if p.synchronous {
            0.
        } else if p.gear == 0. {
            3.7 // Linear induction motor, no rotating gear train.
        } else {
            2.25
        };
        self.target_slip = slip_hz * (power - regen);

        // Normalize the web mixer's listener levels to the passenger compartment.
        let perspective = if input.cab {
            0.85
        } else if input.inside {
            0.95
        } else {
            1.24
        };
        self.target_gain = p.gain * (perspective / 0.95);

        // The pneumatic mixer already smooths this demand independently.
        (brake - 0.89 * regen).max(0.)
    }

    pub(super) fn tick(&mut self) {
        // Matched time constants keep total load bounded during a direct
        // power-to-brake crossfade, with slip passing through zero at balance.
        const LOAD: f32 = DT / 0.04;
        const LISTENER: f32 = 1. / (RATE * 0.026);
        self.power += LOAD * (self.target_power - self.power);
        self.regen += LOAD * (self.target_regen - self.regen);
        self.slip += LOAD * (self.target_slip - self.slip);
        self.gain += LISTENER * (self.target_gain - self.gain);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_reversal_and_camera_change_fade_in_sample_time() {
        let mut env = Envelope::default();
        let mut input = Input {
            speed: 5.,
            notch: 5,
            inside: true,
            ..Input::default()
        };
        let p = Pattern::at(b'1', input.speed);
        for (notch, slip) in [(5, 2.25), (-8, -2.25), (0, 0.)] {
            input.notch = notch;
            input.cab = notch < 0;
            let previous = (env.slip, env.gain);
            env.prepare(input, &p);
            assert_eq!((env.slip, env.gain), previous);
            env.tick();
            assert!((env.slip - previous.0).abs() < 0.003);
            assert!((env.gain - previous.1).abs() < 0.002);
            for _ in 1..RATE as usize / 2 {
                env.tick();
                assert!(env.power + env.regen <= 1.0001);
            }
            assert!((env.slip - slip).abs() < 0.001);
            let gain = if input.cab { 0.85 / 0.95 } else { 1. };
            assert!((env.gain - p.gain * gain).abs() < 0.001);
        }
    }
}
