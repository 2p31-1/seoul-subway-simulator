//! How a train of each line pulls, brakes and rolls. The sources and what is
//! only estimated: docs/train-performance.md
//! Speeds in m/s, forces in m/s² of the whole train, rotating masses included.
pub use rail_core::{slew, travel, velocity};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ratings {
    /// Starting acceleration, full service brake and emergency brake in
    /// km/h/s, as they are published.
    pub accel: f64,
    pub brake: f64,
    pub emergency: f64,
    /// W per kg at the wheels. The tractive effort is constant up to the speed
    /// at which it takes this much, and falls with the speed from there on.
    pub power: f64,
    /// a + b v + c v²
    pub drag: [f64; 3],
}
/// Steel wheels in the open, and all trains without a formula of their own.
const OPEN: [f64; 3] = [0.014, 0., 0.000086];
/// 1.867 + 0.0359 V + 0.000745 V² kgf/t, for Korean trains in subway tunnels.
const SUBWAY: [f64; 3] = [0.016952, 0.0011734, 0.000087665];
const COMMUTER: Ratings = Ratings { accel: 3., brake: 3.5, emergency: 4.5, power: 3. / 3.6 * 11., drag: OPEN };
/// Nothing published was found.
const UNKNOWN: Ratings = Ratings { emergency: 1.31 * 3.6, ..COMMUTER };
/// 16 motors of 390 kW for some 430 t with everybody aboard. The drag is that
/// measured on the ITX-Cheongchun, with half as much air again for the tunnel.
const EXPRESS: Ratings =
    Ratings { accel: 2.5, brake: 3., emergency: 4., power: 13.4, drag: [0.0112, 0.000453, 0.0000337] };

impl Default for Ratings {
    fn default() -> Self {
        COMMUTER
    }
}
impl Ratings {
    /// By the line, as `Line::code`.
    pub fn of(code: &str) -> Self {
        let light = |accel, brake, emergency| Self { accel, brake, emergency, ..UNKNOWN };
        match code.as_bytes().get(1) {
            Some(b'o') => EXPRESS,
            Some(b'2' | b'3' | b'5'..=b'9' | b'a' | b'g') => Self { drag: SUBWAY, ..COMMUTER },
            Some(b'b' | b'l') => light(3.96, 3.96, 4.68),
            Some(b'p') => light(3.96, 3.96, 4.5),
            Some(b'n') => light(3.5, 3.5, 4.5),
            // Eight motors of 65 kW for 44.9 t.
            Some(b'j') => Self { power: 10.7, ..light(4.68, 4.68, 6.48) },
            Some(b'k' | b'm') => UNKNOWN,
            _ => COMMUTER,
        }
    }
    /// The full tractive effort.
    pub fn traction(&self, speed: f64) -> f64 {
        (self.accel / 3.6).min(self.power / speed.max(1.))
    }
    pub fn resistance(&self, speed: f64) -> f64 {
        let [a, b, c] = self.drag;
        a + (b + c * speed) * speed
    }
    pub fn rolling(&self, speed: f64, grade: f64) -> f64 {
        -self.resistance(speed) - grade * 9.806
    }
    /// The full service brake.
    pub fn service(&self) -> f64 {
        self.brake / 3.6
    }
    pub fn rapid(&self) -> f64 {
        self.emergency / 3.6
    }
    pub fn acceleration(&self, speed: f64, grade: f64, notch: i32) -> f64 {
        let force = match notch {
            -9 => -self.rapid(),
            1.. => self.traction(speed) * f64::from(notch) / 5.,
            _ => self.service() * f64::from(notch) / 8.,
        };
        force + self.rolling(speed, grade)
    }
    /// What is left of the effort on the level.
    fn gain(&self, speed: f64) -> f64 {
        (self.traction(speed) - self.resistance(speed)).max(0.02)
    }
    /// Seconds lost on the way up from one speed to another, against a train
    /// which had the higher speed all along.
    pub fn climb(&self, from: f64, to: f64) -> f64 {
        const STEP: f64 = 0.5;
        let (mut v, mut lost) = (from, 0.);
        while v < to {
            let step = STEP.min(to - v);
            let mid = v + step / 2.;
            lost += (1. - mid / to) * step / self.gain(mid);
            v += step;
        }
        lost
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Seconds until it goes so many km/h at full power on the level.
    fn reaches(r: &Ratings, kmh: f64) -> f64 {
        let (mut v, mut t) = (0., 0.);
        while v * 3.6 < kmh {
            v += r.acceleration(v, 0., 5) * 0.02;
            t += 0.02;
            assert!(t < 400., "{kmh} km/h is never reached");
        }
        t
    }
    #[test]
    fn a_commuter_train_pulls_as_before() {
        let r = Ratings::of("K1");
        for v in [0., 0.5, 5., 11., 14., 22., 30.] {
            assert!((r.traction(v) - rail_core::traction(v, 3.)).abs() < 1e-9);
            assert!((r.resistance(v) - rail_core::resistance(v)).abs() < 1e-12);
            for notch in [-8, -3, 0, 2, 5] {
                assert!((r.acceleration(v, 0.01, notch) - rail_core::acceleration(v, 0.01, 3., 3.5, notch)).abs() < 1e-9);
            }
        }
    }
    #[test]
    fn the_gtx_reaches_its_top_speed() {
        let r = Ratings::of("KoS");
        let t = [60., 100., 150., 170., 180.].map(|v| reaches(&r, v));
        println!("GTX-A to 60, 100, 150, 170, 180 km/h: {t:.0?} s");
        // The maker: 0.7 m/s² up to 60 km/h.
        assert!((r.traction(60. / 3.6) - 0.7).abs() < 0.01);
        assert!(t[0] < 27. && t[1] < 48. && t[2] < 95. && t[4] < 145., "{t:?}");
        // As fast as the motors allow, not more.
        assert!(r.traction(50.) * 50. <= 6240. / (430. * 1.08) + 0.01);
    }
    #[test]
    fn every_line_keeps_its_speed_uphill() {
        for (code, max) in [("K1", 100.), ("K2", 80.), ("K5", 80.), ("K9X", 80.), ("Kb", 80.), ("Kg", 90.), ("Ke", 110.),
            ("Kf", 110.), ("Kj", 70.), ("Kl", 70.), ("Kn", 60.), ("Kp", 40.), ("Ko", 180.)]
        {
            let r = Ratings::of(code);
            assert!(r.acceleration(max / 3.6, 0.002, 5) > 0., "{code}");
            assert!(r.acceleration(max / 3.6, 0., 5) < r.acceleration(5., 0., 5));
            assert!(r.rapid() > r.service() && r.service() >= 3. / 3.6, "{code}");
        }
    }
    #[test]
    fn the_way_up_costs_time() {
        let (gtx, commuter) = (Ratings::of("Ko"), Ratings::of("Ke"));
        assert!(gtx.climb(0., 40.) > 25. && gtx.climb(40., 40.) == 0.);
        assert!(gtx.climb(0., 30.) < commuter.climb(0., 30.));
    }
}
