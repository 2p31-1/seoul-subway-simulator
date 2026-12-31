//! The train's load at the last departure. All masses are in tonnes.
//! Sources, proxy formations and the limits of the estimates: docs/train-performance.md.
use super::Simulation;
use crate::course::Course;
use crate::seoul::brake_blend::is_motor;
use crate::seoul::dynamics::Ratings;
use crate::train::express_interior::{PLACES, rows};
use crate::train::fleet::TrainSpec;
use crate::train::seated_load::seat_density;

const PERSON: f64 = 0.065;

/// Tare and nominal passengers. Use the actual formation of the game, even
/// where the published representative train had a different number of motors.
fn car(spec: &TrainSpec, i: usize) -> (f64, usize) {
    let n = spec.count as usize;
    let end = i == 0 || i + 1 == n;
    let motor = is_motor(spec, i);
    let places = if end { 148 } else { 160 };
    let tare = match spec.code.as_str() {
        // Urban rail report, table 51. Only line 3 has this total; the
        // distribution is estimated from the same report's 5M5T example.
        "K2" | "K3" | "K4" => {
            let t = if end {
                32.8
            } else if motor {
                38.5
            } else if i == 5 {
                31.7
            } else {
                26.5
            };
            if spec.code == "K3" { t * (341.5 / 342.8) } else { t }
        }
        // Tc-M2-M1-T-T-M2-M1-Tc, or Tc-M2-M1-T-M1-Tc.
        "K5" | "K6" | "K7" | "K8" | "K9" => {
            if end {
                30.9
            } else if !motor {
                29.
            } else if i == 2 || i + 2 == n {
                37.8
            } else {
                33.7
            }
        }
        "Ka" => return if end { (31.5, 113) } else { (if motor { 32. } else { 26.4 }, 124) },
        "Kb" => return (31.5, 103),
        "Kj" => return (31.3 / 2., 118),
        // Use the tare per metre of another LIM or rubber-tyred car of similar construction.
        "Kk" => return (31.5 * spec.length / 17.2, 133),
        "Kl" => return (46.5 / 2., 87),
        "Km" => return (46.5 / 2., 86),
        "Kn" => return (31.3 * spec.length / 26.14, if end { 52 } else { 54 }),
        "Kp" => return (46.5 / 2., 115),
        // Estimated split of 360 t and 1,062 passengers over the eight cars.
        "Ko" => return if end { (42., 126) } else { (if motor { 50. } else { 38. }, 135) },
        _ => {
            // KRIC 1997-98 dual-voltage cars. T1 is the equipped trailer
            // of the ten-car train. Other AC sets use this as a proxy.
            let t = if end {
                33.
            } else if motor {
                if i == 2 || i + 2 == n || n == 10 && i == 4 { 42. } else { 40. }
            } else if n == 10 && i == 5 {
                32.
            } else {
                27.5
            };
            match spec.code.as_str() {
                "K1" if n == 10 && spec.series == "311000" => t * (369.1 / 359.),
                "Kg" => t * (229.5 / 217.5),
                "KeX" => {
                    // The express only carries seated passengers. The last car has luggage space.
                    let pairs = rows(-1., i + 1 == n).len() + rows(1., i + 1 == n).len();
                    return (t, pairs * 2 * PLACES.len());
                }
                _ => t,
            }
        }
    };
    (tare, places)
}

/// Derived only from saved fields and the selected train. Rebuild at departure,
/// at the first step after a resume, and when changing trains.
#[derive(Clone, Default)]
pub(super) struct Load {
    leg: Option<(usize, f64)>,
    tonnes: Vec<f64>,
    total: f64,
    power_ratio: f64,
    steel: bool,
}

impl Load {
    fn board(&mut self, spec: &TrainSpec, density: f64) {
        self.tonnes.clear();
        self.total = 0.;
        self.steel = !matches!(spec.code.as_str(), "Kj" | "Kn" | "Kp");
        let mut half = 0.;
        for i in 0..spec.count as usize {
            let (tare, places) = car(spec, i);
            let aboard = (places as f64 * density).round();
            let tonnes = tare + PERSON * aboard;
            self.tonnes.push(tonnes);
            self.total += tonnes;
            half += tare + PERSON * places as f64 / 2.;
        }
        // Ratings are already in m/s². Load compensation keeps starting
        // acceleration and braking constant. At speed the installed kW,
        // rather than kW per tonne, stay constant.
        let reference = match spec.code.as_str() {
            "Ko" => 430.,
            "Kj" => 44.9,
            _ => half,
        };
        self.power_ratio = reference / self.total;
    }

    pub(super) fn ratings(&self, mut train: Ratings) -> Ratings {
        if !self.tonnes.is_empty() {
            train.base *= self.power_ratio;
        }
        train
    }

    /// 700/R kgf per tonne equals an uphill grade of 0.7/R. Opposite bends
    /// both cost effort. Backing up only reverses the gradient.
    fn grade(&self, reverse: bool, mut track: impl FnMut(usize) -> (f64, f64)) -> f64 {
        let mut sum = 0.;
        for (i, &mass) in self.tonnes.iter().enumerate() {
            let (rise, bend) = track(i);
            let curve = if self.steel { 0.7 * bend.abs() } else { 0. };
            let slope = if reverse { -rise } else { rise };
            sum += mass * (slope + curve);
        }
        sum / self.total
    }

    pub(super) fn on(&self, c: &Course, position: f64, reverse: bool) -> f64 {
        if self.tonnes.is_empty() {
            let grade = c.grade(position);
            return if reverse { -grade } else { grade };
        }
        self.grade(reverse, |i| {
            let d = c.car(position, i as f64);
            (c.grade(d), c.curvature(d))
        })
    }
}

impl Simulation {
    /// Keep a change of the sky or a switch of camera from changing the
    /// physics. Without a timetable, use a notional midday start.
    pub(super) fn weigh(&mut self) {
        if self.brakes.is_none() {
            return;
        }
        let seconds = self.plan.service.as_ref().map_or(12. * 3600., |s| s.start) + self.leg_time;
        let leg = (self.current, seconds);
        if self.load.leg == Some(leg) {
            return;
        }
        let stop = &self.current_platform().stop;
        let density = seat_density(seconds / 3600., &stop.name, stop.transfers.as_ref().map_or(0, Vec::len) as f64);
        self.load.board(&self.course.line.train, density);
        self.load.leg = Some(leg);
        self.weigh_wheels();
    }

    pub(super) fn weigh_wheels(&mut self) {
        if let Some(rails) = &mut self.adhesion {
            rails.set_load(&self.load.tonnes);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seoul::network::{Database, ROUTES, departure_course};
    use crate::train::fleet::get_train_spec;

    fn close(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-9, "{a} vs {b}");
    }

    fn loaded(code: &str, density: f64) -> Load {
        let mut load = Load::default();
        load.board(&get_train_spec(code, None), density);
        load
    }

    #[test]
    fn car_masses_follow_the_actual_order_and_short_sets() {
        assert_eq!(loaded("K1", 0.).tonnes, [33., 40., 42., 27.5, 42., 32., 27.5, 40., 42., 33.]);
        assert_eq!(loaded("Kd", 0.).tonnes, [33., 40., 42., 27.5, 42., 33.]);
        assert_eq!(loaded("K1G", 0.).tonnes, [33., 40., 42., 33.]);
        assert_eq!(loaded("K2S", 0.).tonnes, [32.8, 38.5, 38.5, 32.8]);
        assert_eq!(loaded("K2D", 0.).tonnes, [32.8, 38.5, 38.5, 26.5, 38.5, 32.8]);
        let mut other = Load::default();
        other.board(&get_train_spec("K1", Some("311047")), 0.);
        close(other.total, 369.1);
        close(loaded("K3", 0.).total, 341.5);
        close(loaded("K4", 0.).total, 349.6);
        close(loaded("K5M", 0.).total, 262.8);
        close(loaded("K8", 0.).total, 200.1);
        close(loaded("Ka", 0.).total, 243.8);
        close(loaded("Kg", 0.).total, 229.5);
        close(loaded("Km", 0.).total, 46.5);
        close(loaded("KoS", 0.).total, 360.);
    }

    #[test]
    fn the_driver_and_baggage_spaces_limit_boarding() {
        for (code, people) in [
            ("K1", 1576),
            ("K5", 1256),
            ("K8", 936),
            ("Ka", 970),
            ("Kb", 206),
            ("KeX", 256),
            ("KjD", 236),
            ("Kk", 133),
            ("Kl", 174),
            ("Km", 172),
            ("Kn", 158),
            ("KoS", 1062),
        ] {
            close(loaded(code, 1.).total - loaded(code, 0.).total, f64::from(people) * PERSON);
        }
        let express = get_train_spec("KeX", None);
        assert_eq!(car(&express, 0).1, 48);
        assert_eq!(car(&express, 5).1, 16);
        let passengers = loaded("K1", 1.);
        close(passengers.total, 461.44);
        let driven: f64 = [1_usize, 2, 4, 7, 8].iter().map(|&i| passengers.tonnes[i]).sum();
        close(driven, 258.);
    }

    #[test]
    fn all_routes_compensate_at_start_then_share_a_fixed_power_limit() {
        for (code, ..) in ROUTES {
            let empty = loaded(code, 0.);
            let full = loaded(code, 1.);
            let original = Ratings::of(code);
            let light = empty.ratings(original);
            let heavy = full.ratings(original);
            assert!(full.total > empty.total && empty.total > 0.);
            close(light.traction(0.), original.traction(0.));
            close(heavy.traction(0.), light.traction(0.));
            close(heavy.service(), original.service());
            close(heavy.rapid(), original.rapid());
            let speed = light.base * 1.1;
            assert!(light.traction(speed) > heavy.traction(speed));
            close(light.traction(speed) * empty.total, heavy.traction(speed) * full.total);
        }
    }

    #[test]
    fn slopes_follow_car_centres_and_bends_resist_in_both_directions() {
        let load = loaded("K1G", 0.);
        let track = |i: usize| [(0.02, 0.), (0., 1. / 350.), (-0.010, -1. / 350.), (0., 0.)][i];
        let slope = (33. * 0.02 - 42. * 0.010) / 148.;
        let curve = (40. + 42.) * 0.002 / 148.;
        close(load.grade(false, track), slope + curve);
        close(load.grade(true, track), -slope + curve);
        for code in ["Kj", "Kn", "Kp"] {
            close(loaded(code, 1.).grade(true, |_| (0.01, 0.005)), -0.01);
        }
    }

    #[test]
    fn a_saved_gimpo_ato_trip_rebuilds_the_same_load_and_stop() {
        use crate::scene::world::view::Mode as View;
        use crate::seoul::environment::Preferences;
        use crate::session::Pick;
        use crate::simulation::saved::{Look, Saved};
        use crate::simulation::{Mode, Phase};

        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let (plan, course) = departure_course(&db, "Km", 0, 1., None, None);
        let plan = std::sync::Arc::new(plan);
        let begin = || Simulation::new(course.clone(), plan.clone(), Mode::Drive).unwrap();
        let mut run = begin();
        // Start at the evening peak instead of the default midday estimate.
        // The new session must recover that load from the departure time.
        let midday = run.load.total;
        run.elapsed = 5. * 3600.;
        run.use_door();
        run.step(4.5);
        assert!(run.can_dispatch());
        run.operate_ato();
        for _ in 0..150 {
            run.step(0.1);
            let power = run.load.ratings(run.course.line.drive).traction(run.speed);
            assert!(run.effort.asked(power) <= power + 1e-9);
        }
        assert!(run.ato && run.phase == Phase::Driving && run.speed > 0.);
        assert!(run.load.total > midday);
        let aboard = run.load.tonnes.clone();
        let pick = Pick { key: "Km".into(), index: 0, dir: 1., booking: None, vehicle: "1117".into() };
        let look = Look { view: View::Cab, car: 0, sitting: false, at: None, cab: None };
        let json = Saved::new(&run, &pick, look, "real", 0.).unwrap().write();
        assert!(!json.contains("tonnes") && !json.contains("powerRatio"));
        let mut back = begin();
        back.resume(&serde_json::from_str(&json).unwrap(), "real", &Preferences::default(), 0.).unwrap();
        for _ in 0..2400 {
            run.step(0.1);
            back.step(0.1);
            assert_eq!(run.load.tonnes, aboard);
            assert_eq!(back.load.tonnes, aboard);
            assert_eq!(run.phase, back.phase);
            close(run.speed, back.speed);
            close(run.position, back.position);
            if !run.results.is_empty() {
                break;
            }
        }
        assert!(run.results.len() == 1 && run.results[0].automatic && run.results[0].error.abs() < 0.05);
    }
}
