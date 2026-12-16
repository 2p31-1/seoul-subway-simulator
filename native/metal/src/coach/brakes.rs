//! Cab indications, not a second longitudinal dynamics model. Pressures and
//! blending follow src/seoul/brake-blend.ts for a representative M/T pair.
const SERVICE: f64 = 360.;
pub(super) const EMERGENCY: f64 = 440.;
const FULL_MR: f64 = 900.;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BrakeState {
    /// Mean of the motor and trailer brake cylinders, in kPa.
    pub cylinder_kpa: f64,
    pub reservoir_kpa: f64,
    /// Electric contribution as a fraction of full train service braking.
    pub regen: f64,
    motor_kpa: f64,
    power: f64,
    charging: bool,
}

impl Default for BrakeState {
    fn default() -> Self {
        Self {
            cylinder_kpa: 0.,
            reservoir_kpa: FULL_MR,
            regen: 0.,
            motor_kpa: 0.,
            power: 0.,
            charging: false,
        }
    }
}

// Exact first-order response for a fixed command. Snap only below display
// resolution so the event loop can sleep once all instruments have settled.
fn approach(value: f64, target: f64, dt: f64, tau: f64) -> f64 {
    let error = (value - target) * (-dt / tau).exp();
    if error.abs() < 1e-5 {
        target
    } else {
        target + error
    }
}

impl BrakeState {
    pub(super) fn car_kpa(&self, motor: bool) -> f64 {
        if motor {
            self.motor_kpa
        } else {
            2. * self.cylinder_kpa - self.motor_kpa
        }
    }

    #[cfg(test)]
    pub fn effort(&self) -> f64 {
        self.cylinder_kpa / SERVICE + self.regen
    }

    pub(super) fn amps(&self) -> i32 {
        // Retain the cab's nominal 83 A per equivalent notch.
        (83. * (5. * self.power - 8. * self.regen)).round() as i32
    }

    pub fn settling(&self, notch: i32, speed: f64) -> bool {
        let mut next = *self;
        next.step(notch, speed, 1.);
        next != *self
    }

    /// `speed` in m/s, `dt` in simulation seconds, including station dwell.
    pub fn step(&mut self, notch: i32, speed: f64, dt: f64) {
        if dt <= 0. || !dt.is_finite() || !speed.is_finite() {
            return;
        }
        let emergency = notch <= -9;
        let demand = f64::from(-notch.clamp(-8, 0)) / 8.;
        let fade = ((speed.abs() * 3.6 - 4.) / 7.).clamp(0., 1.);
        let electric = (0.8 * demand).min(0.5) * fade;
        if emergency {
            self.regen = 0.;
            self.power = 0.;
        } else {
            self.regen = approach(self.regen, electric, dt, 0.12);
            self.power = approach(self.power, f64::from(notch.clamp(0, 5)) / 5., dt, 0.12);
        }

        // Motors take some of the trailer load before the air valves open.
        // With equal car weights, the two pressures must average to the
        // remaining train demand. EB bypasses blending and fills faster.
        let motor = SERVICE * (demand - 2. * electric).max(0.);
        let trailer = 2. * SERVICE * (demand - electric) - motor;
        let fill_tau = if emergency { 0.21 } else { 0.42 };
        let fill = |old: f64, target: f64| {
            let target = if emergency { EMERGENCY } else { target };
            approach(old, target, dt, if target > old { fill_tau } else { 0.55 })
        };
        let old_trailer = self.car_kpa(false);
        let new_trailer = fill(old_trailer, trailer);
        let new_motor = fill(self.motor_kpa, motor);
        let draw =
            0.05 * ((new_motor - self.motor_kpa).max(0.) + (new_trailer - old_trailer).max(0.));
        self.motor_kpa = new_motor;
        self.cylinder_kpa = (new_motor + new_trailer) * 0.5;

        // Exhaust vents to atmosphere. Only filling draws from the reservoir.
        let mut charge_time = 0.;
        if self.charging {
            charge_time = dt;
        } else if self.reservoir_kpa - draw < 850. {
            // Both valves fill with the same time constant. Invert the fill
            // curve to start the compressor mid-step, even on long dwells.
            let fraction = (self.reservoir_kpa - 850.) / draw;
            let start = -fill_tau * (fraction * (-dt / fill_tau).exp_m1()).ln_1p();
            charge_time = (dt - start).max(0.);
            self.charging = true;
        }
        self.reservoir_kpa = (self.reservoir_kpa - draw + 3. * charge_time).clamp(810., FULL_MR);
        self.charging &= self.reservoir_kpa < FULL_MR;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blend_fades_into_air_and_matches_motor_current() {
        let mut b = BrakeState::default();
        b.step(-8, 11. / 3.6, 12.);
        assert_eq!((b.car_kpa(true), b.car_kpa(false)), (0., SERVICE));
        assert_eq!(b.amps(), -332);
        b.step(-8, 7.5 / 3.6, 12.);
        assert!((b.cylinder_kpa - 270.).abs() < 1e-6);
        assert!((b.regen - 0.25).abs() < 1e-6);
        b.step(-8, 0., 12.);
        assert_eq!((b.car_kpa(true), b.car_kpa(false)), (SERVICE, SERVICE));
        assert_eq!(b.amps(), 0);
        assert_eq!(b.effort(), 1.);
        assert!(!b.settling(-8, 0.));
    }

    #[test]
    fn fixed_command_response_is_independent_of_refresh_rate() {
        let mut coarse = BrakeState::default();
        let mut fine = coarse;
        for notch in [-8, -2, 0, 5, -9] {
            coarse.step(notch, 15., 0.5);
            for _ in 0..60 {
                fine.step(notch, 15., 1. / 120.);
            }
            assert!((coarse.cylinder_kpa - fine.cylinder_kpa).abs() < 1e-6);
            assert!((coarse.regen - fine.regen).abs() < 1e-6);
            assert!((coarse.reservoir_kpa - fine.reservoir_kpa).abs() < 1e-6);
            assert_eq!(coarse.amps(), fine.amps());
        }
    }

    #[test]
    fn compressor_recharges_after_repeated_applications() {
        let mut b = BrakeState::default();
        b.step(-8, 0., 12.);
        assert_eq!(b.reservoir_kpa, 864.);
        b.step(0, 0., 12.);
        assert_eq!(b.reservoir_kpa, 864.);
        b.step(-9, 0., 1.);
        assert!(b.charging && b.settling(-9, 0.));
        b.step(-9, 0., 30.);
        assert_eq!(b.reservoir_kpa, FULL_MR);
        assert!(!b.settling(-9, 0.));
    }
}
