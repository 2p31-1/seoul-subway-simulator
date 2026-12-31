//! A signal or a moving obstruction may interrupt the timetable at any time.
//! Integrate a speed change from the current acceleration. A restart, a
//! released brake and the last fraction of a stop all use the same jerk.
use crate::seoul::service::motion::Limits;

const JERK: f64 = 0.90;

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct IntercityMotion {
    pub v: f64,
    pub a: f64,
}

impl IntercityMotion {
    /// Exact integral of ramp, constant effort and release. Include the
    /// velocity still to come while unwinding the current acceleration.
    fn toward(self, target: f64, limits: Limits, dt: f64) -> (f64, Self) {
        if dt <= 0. {
            return (0., self);
        }
        let sign = if self.v + self.a * self.a.abs() / (2. * JERK) < target { 1. } else { -1. };
        let change = (target - self.v) * sign;
        let limit = if sign > 0. {
            limits.accel.min(limits.power_per_tonne / target.max(1e-6))
        } else {
            limits.brake
        };
        let peak = (JERK * change + 0.5 * self.a * self.a).max(0.).sqrt().min(limit);
        let rise = (peak - sign * self.a) / JERK;
        let ramp_change = 0.5 * ((sign * self.a + peak) * rise.abs() + peak * peak / JERK);
        let hold = ((change - ramp_change) / peak.max(1e-12)).max(0.);
        let mut left = dt;
        let mut x = 0.;
        let mut state = self;
        // A higher requested speed can lower the power-limited effort.
        // Slew down to the new bound before holding it.
        let phases = [(rise.abs(), rise.signum() * sign * JERK), (hold, 0.), (peak / JERK, -sign * JERK)];
        for (duration, j) in phases {
            let t = left.min(duration);
            x += t * (state.v + t * (state.a / 2. + j * t / 6.));
            state.v += t * (state.a + j * t / 2.);
            state.a += j * t;
            left -= t;
            if left <= 0. {
                return (x, state);
            }
        }
        (if target == 0. { x } else { x + left * target }, Self { v: target, a: 0. })
    }

    /// Distance needed to match a moving target, in its reference frame.
    fn approach(self, speed: f64, limits: Limits) -> f64 {
        let relative = Self { v: self.v - speed, ..self };
        if relative.v + self.a * self.a.abs() / (2. * JERK) <= 0. && relative.v <= 0. {
            return 0.;
        }
        relative.toward(0., limits, f64::INFINITY).0.max(0.)
    }

    pub fn stopping(self, limits: Limits) -> f64 { self.approach(0., limits) }

    /// When a view starts halfway through a braking manoeuvre there is no
    /// prior sample. Bound the initial speed by the observed free distance.
    pub fn initial(speed: f64, room: f64, limits: Limits) -> Self {
        let start = Self { v: speed.clamp(0., limits.vmax), a: 0. };
        if start.stopping(limits) <= room {
            return start;
        }
        let (mut low, mut high) = (0., start.v);
        for _ in 0..40 {
            let mid = 0.5 * (low + high);
            if (Self { v: mid, a: 0. }).stopping(limits) <= room {
                low = mid;
            } else {
                high = mid;
            }
        }
        Self { v: low, a: 0. }
    }

    /// Follow the target speed until the instant braking must begin. A
    /// moving timetable can also be a limit. Its gap is measured at step end.
    pub fn advance(self, wanted: f64, free: f64, catch: Option<(f64, f64)>, limits: Limits, dt: f64) -> (f64, Self) {
        let wanted = wanted.clamp(0., limits.vmax);
        let cruise = |t| self.toward(wanted, limits, t);
        let mut result = cruise(dt);
        for (room, speed) in [Some((free, 0.)), catch].into_iter().flatten() {
            if !room.is_finite() || result.0 + result.1.approach(speed, limits) <= room {
                continue;
            }
            let (mut low, mut high) = (0., dt);
            if self.approach(speed, limits) < room - dt * speed - 1e-8 {
                for _ in 0..32 {
                    let mid = 0.5 * (low + high);
                    let (x, state) = cruise(mid);
                    if x + state.approach(speed, limits) <= room - (dt - mid) * speed {
                        low = mid;
                    } else {
                        high = mid;
                    }
                }
            }
            let (x, state) = cruise(low);
            let (dx, after) = state.toward(speed, limits, dt - low);
            if x + dx < result.0 {
                result = (x + dx, after);
            }
        }
        // Only an obstruction newly placed inside the stopping distance
        // can need this guard. Never cross an occupied interval.
        if result.0 > free + 1e-7 {
            return (free.max(0.), Self::default());
        }
        (result.0.max(0.).min(free.max(0.)), result.1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seoul::intercity_schedule::IntercityKind;

    #[test]
    fn release_brake_and_remain_at_a_signal_without_a_velocity_step() {
        const DT: f64 = 0.1;
        for kind in [IntercityKind::Ktx, IntercityKind::Mugunghwa, IntercityKind::Itx] {
            let limits = kind.limits();
            let mut old = IntercityMotion::default();
            let mut room = 500.;
            for i in 0..1000 {
                let (dx, next) = old.advance(25., room, None, limits, DT);
                assert!((next.a - old.a).abs() <= DT + 1e-7, "{kind:?} {i} {old:?} {next:?}");
                assert!((next.v - old.v).abs() <= DT * limits.brake + 1e-7);
                assert!(dx >= 0. && dx <= room);
                assert!((dx - (old.v + next.v) * DT / 2.).abs() < DT.powi(3) / 12. + 1e-7);
                room -= dx;
                old = next;
            }
            assert!(room < 1e-6 && old.v < 1e-6, "{kind:?} {room} {old:?}");
            let (dx, _) = old.advance(25., 100., None, limits, DT);
            assert!((dx - JERK * DT.powi(3) / 6.).abs() < 1e-7);
        }
    }

    #[test]
    fn trapezoid_underestimates_travel_when_acceleration_decreases() {
        let dt = 0.1;
        let v = 20.;
        let j = -JERK;
        let distance = v * dt + j * dt * dt * dt / 6.;
        let mean = (v + (v + j * dt * dt / 2.)) * dt / 2.;
        assert!(distance > mean);
        assert!((distance - mean - JERK * dt.powi(3) / 12.).abs() < 1e-12);
    }
}
