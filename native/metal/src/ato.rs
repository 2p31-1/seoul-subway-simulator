//! One-stop driving assistance. Build the braking envelope backwards from
//! the next served platform, using the same grade and limits as the HUD.
use crate::{Drive, Route};

pub struct AutoRun {
    end: f64,
    // Squared speed in m²/s² at each metre before the stop.
    envelope: Vec<f64>,
    until_control: f64,
}

impl AutoRun {
    /// Marks a run which the web game controls. It never acts here.
    pub fn external() -> Self {
        Self {
            end: 0.,
            envelope: vec![0.],
            until_control: 0.,
        }
    }
    fn plan(r: &Route, start: f64, end: f64) -> Self {
        let count = (end - start).ceil() as usize;
        let mut envelope = Vec::with_capacity(count + 1);
        envelope.push(0.);
        for m in 1..=count {
            let f = r.sample((end - m as f64) as f32);
            let available = r.brake / 3.6 + f64::from(f.grade) * 9.806;
            let decel = (available * 0.68).clamp(0.24, 0.56);
            let limit = ((f64::from(f.limit) - 1.6) / 3.6).max(0.5);
            envelope.push((envelope[m - 1] + 2. * decel).min(limit * limit));
        }
        Self {
            end,
            envelope,
            until_control: 0.,
        }
    }
    fn target(&self, distance: f64) -> f64 {
        let d = distance.clamp(0., (self.envelope.len() - 1) as f64);
        let i = d.floor() as usize;
        let a = self.envelope[i];
        let b = self.envelope.get(i + 1).copied().unwrap_or(a);
        (a + (b - a) * d.fract()).sqrt()
    }
}

impl Drive {
    pub fn supports_ato(r: &Route) -> bool {
        r.code
            .strip_prefix('K')
            .and_then(|k| k.chars().next())
            .is_some_and(|key| "256789abegjklmnp".contains(key))
    }
    pub fn dispatch(&mut self, r: &Route) {
        if self.ato.is_some() {
            self.power(0);
            return;
        }
        if !Self::supports_ato(r)
            || self.reverser != 1
            || self.notch != 0
            || self.speed != 0.
            || !self.traction_ready()
            || self.paused
        {
            return;
        }
        let Some(stop) = self.nearby(r) else { return };
        if let Some(next) = r.stops.iter().find(|s| s.serve && s.d > stop.d) {
            self.ato = Some(AutoRun::plan(r, self.position, f64::from(next.d)));
        }
    }
    pub fn finish_if_stopped(&mut self) {
        if self.speed == 0.
            && self
                .ato
                .as_ref()
                .is_some_and(|a| a.end - self.position <= 0.1)
        {
            self.power(0);
        }
    }
    pub fn auto_step(&mut self, r: &Route, grade: f64, step: f64) {
        let Some(run) = &mut self.ato else { return };
        let remaining = run.end - self.position;
        // Continue applying the service brake right through zero velocity.
        // Never substitute the target coordinate for the integrated position.
        if remaining <= 0.085 && self.speed < 0.45 {
            self.notch = -6;
            return;
        }
        run.until_control -= step;
        if run.until_control > 0. {
            return;
        }
        run.until_control += 0.10;
        let v = self.speed;
        // Look through the response delay in the discrete controller, then
        // let the exact same notch and jerk integration handle the motion.
        let preview = if remaining < 6. { 0.36 } else { 0.85 };
        let wanted = run.target(remaining - v * preview);
        let force = (wanted - v) / preview - rail_core::rolling(v, grade);
        let notch = if force > 0. {
            5. * force / rail_core::traction(v, r.accel)
        } else {
            8. * force / (r.brake / 3.6)
        };
        self.notch = notch.round().clamp(-8., 5.) as i32;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_supported_leg_obeys_limits_and_serves_only_scheduled_stops() {
        let mut legs = 0;
        let mut skipped = 0;
        let mut worst = 0_f64;
        for r in &Route::catalog() {
            if !Drive::supports_ato(r) {
                let mut d = Drive::new(&r.stops[0]);
                d.advance(r, 0.8);
                d.dispatch(r);
                assert!(d.ato.is_none());
                continue;
            }
            let served: Vec<_> = r.stops.iter().filter(|s| s.serve).collect();
            skipped += r.stops.len() - served.len();
            for leg in served.windows(2) {
                let mut d = Drive::new(leg[0]);
                d.advance(r, 0.8);
                d.dispatch(r);
                let label = format!("{} {} → {}", r.code, leg[0].name, leg[1].name);
                assert!(d.ato.is_some(), "{label}");
                for _ in 0..36000 {
                    let old_speed = d.speed;
                    let old_position = d.position;
                    d.advance(r, 0.1);
                    assert!(d.position >= old_position, "{label}");
                    let limit = f64::from(r.sample(d.position as f32).limit);
                    assert!(
                        d.speed * 3.6 <= limit + 0.1,
                        "{label} speed {} > {limit}",
                        d.speed * 3.6
                    );
                    if d.ato.is_none() {
                        assert!(old_speed < 0.6, "{label} stopped abruptly from {old_speed}");
                        break;
                    }
                }
                assert!(
                    !d.doors
                        && d.speed == 0.
                        && d.notch == 0
                        && d.ato.is_none()
                        && (d.position - f64::from(leg[1].d)).abs() < 0.1,
                    "{label} at {} goal {} speed {}",
                    d.position,
                    leg[1].d,
                    d.speed
                );
                worst = worst.max((d.position - f64::from(leg[1].d)).abs());
                legs += 1;
            }
        }
        eprintln!("{legs} ATO legs with {skipped} skipped stations, max error {worst:.4} m");
        assert!(legs > 500 && skipped > 10);
    }
}
