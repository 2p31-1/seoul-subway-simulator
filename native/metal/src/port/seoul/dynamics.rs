//! How a train of each line pulls, brakes and rolls. The sources and what is
//! only estimated: docs/train-performance.md
//! Speeds in m/s, forces in m/s² of the whole train, rotating masses included.
pub use rail_core::{slew, travel, velocity};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ratings {
    /// Starting acceleration, full service brake and emergency brake in
    /// km/h/s.
    pub accel: f64,
    pub brake: f64,
    pub emergency: f64,
    /// What the signals ask for in an emergency and a train past its stop
    /// gets, in m/s².
    pub forced: f64,
    /// m/s. The tractive effort is constant up to this speed, and falls with
    /// the speed from there on.
    pub base: f64,
    /// a + b v + c v²
    pub drag: [f64; 3],
    /// Sideways acceleration in m/s² that the advisory speed of a bend allows,
    /// cant left out.
    pub bend: f64,
}
/// Baseline for metro and Korail trains, as in `rail_core`. The driver's
/// train adjusts the power per tonne at each departure.
const COMMUTER: Ratings =
    Ratings { accel: 3., brake: 3.5, emergency: 1.31 * 3.6, forced: 1.36, base: 11., drag: [0.014, 0., 0.000086], bend: 1.02 };
/// 16 motors of 390 kW for some 430 t with everybody aboard, or 13.4 W/kg with
/// the rotating masses. The drag is that measured on the ITX-Cheongchun, with
/// half as much air again for the tunnel. In bends it may use 260 mm of cant and
/// cant deficiency together, the limit of the rules for new track in ballast,
/// over the 1.5 m between the rail heads. The rules allow 310 mm on slabs.
const EXPRESS: Ratings = Ratings {
    accel: 2.5,
    brake: 3.,
    emergency: 4.,
    forced: 4. / 3.6,
    base: 13.4 / (2.5 / 3.6),
    drag: [0.0112, 0.000453, 0.0000337],
    bend: 9.81 * 0.26 / 1.5,
};

/// Light trains of the published rates in km/h/s: starting, full service brake
/// and emergency brake. The power in W/kg is that of the others unless known,
/// and the drag is theirs as well.
const fn light(accel: f64, brake: f64, emergency: f64, power: f64) -> Ratings {
    Ratings { accel, brake, emergency, forced: emergency / 3.6, base: power / (accel / 3.6), ..COMMUTER }
}
const POWER: f64 = 11. * 3. / 3.6;

impl Default for Ratings {
    fn default() -> Self {
        COMMUTER
    }
}
impl Ratings {
    /// By the line, as `Line::code`.
    pub fn of(code: &str) -> Self {
        match code.get(..2) {
            Some("Ko") => EXPRESS,
            Some("Kb" | "Kl") => light(3.96, 3.96, 4.68, POWER),
            // The least emergency brake of the 1.8 to 3 m/s² given, and eight
            // motors of 65 kW for 44.9 t.
            Some("Kj") => light(4.68, 4.68, 6.48, 10.7),
            // Gimpo Goldline, two motor cars. Traction power remains an estimate.
            Some("Km") => light(3.96, 4.32, 4.68, POWER),
            Some("Kn") => light(3.5, 3.5, 4.5, POWER),
            Some("Kp") => light(3.96, 3.96, 4.5, POWER),
            _ => COMMUTER,
        }
    }
    /// The full tractive effort.
    pub fn traction(&self, speed: f64) -> f64 {
        self.accel / 3.6 * (self.base / speed.max(1.)).min(1.)
    }
    pub fn resistance(&self, speed: f64) -> f64 {
        let [a, b, c] = self.drag;
        a + (b + c * speed) * speed
    }
    pub fn rolling(&self, speed: f64, grade: f64) -> f64 {
        -self.resistance(speed) - grade * 9.806
    }
    /// The advisory speed of a bend of so many 1/m, in km/h.
    pub fn bend_speed(&self, curvature: f64) -> f64 {
        ((self.bend / curvature.abs().max(0.0001)).sqrt() * 3.6).max(28.)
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
            _ => f64::from(notch) * self.service() / 8.,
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
    fn the_other_trains_run_as_before() {
        for code in ["K1", "K1S", "K2", "K5M", "K9", "K9X", "Ka", "Kc", "Ke", "Kg", "Kk"] {
            assert_eq!(Ratings::of(code), Ratings::default(), "{code}");
        }
        let r = Ratings::default();
        for v in [0., 0.5, 5., 11., 14.3, 22.2, 30.7] {
            assert_eq!(r.traction(v), rail_core::traction(v, 3.));
            assert!((r.resistance(v) - rail_core::resistance(v)).abs() < 1e-15);
            for notch in [-9, -8, -3, 0, 2, 5] {
                assert!((r.acceleration(v, 0.01, notch) - rail_core::acceleration(v, 0.01, 3., 3.5, notch)).abs() < 1e-15);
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
    fn light_trains_start_and_stop_harder() {
        let metro = reaches(&Ratings::of("K2"), 60.);
        for code in ["Kb", "Kj", "KjD", "Kl", "Km", "Kn", "Kp"] {
            let r = Ratings::of(code);
            let t = reaches(&r, 60.);
            println!("{code} to 60 km/h: {t:.1} s, {metro:.1} s for the metro");
            assert!(t < metro && r.rapid() > r.service() && r.forced <= r.rapid(), "{code}");
        }
    }
    #[test]
    fn gimpo_uses_the_published_rates_without_raising_the_power_rating() {
        let r = Ratings::of("Km");
        assert!((r.traction(0.) - 1.1).abs() < 1e-12);
        assert!((r.service() - 1.2).abs() < 1e-12);
        assert!((r.rapid() - 1.3).abs() < 1e-12);
        assert!((r.traction(20.) * 20. - POWER).abs() < 1e-12);
        assert_eq!(Ratings::of("K9X"), Ratings::default());
        assert_eq!(Ratings::of("Kk"), Ratings::default());
    }
    #[test]
    fn the_gtx_leans_into_bends() {
        let speed = |code: &str, radius: f64| Ratings::of(code).bend_speed(-1. / radius);
        assert!((speed("K9", 520.) - 82.9).abs() < 0.1 && (speed("Ko", 520.) - 107.1).abs() < 0.1);
        assert_eq!(speed("K1", 20.), 28.);
    }
    #[test]
    fn the_way_up_costs_time() {
        let (gtx, commuter) = (Ratings::of("Ko"), Ratings::of("Ke"));
        assert!(gtx.climb(0., 40.) > 25. && gtx.climb(40., 40.) == 0.);
        assert!(gtx.climb(0., 30.) < commuter.climb(0., 30.));
    }
}
