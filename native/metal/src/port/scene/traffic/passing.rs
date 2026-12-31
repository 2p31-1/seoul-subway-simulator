//! The passing road when there is no live Signals controller. A local's
//! inferred overtake identifies the express; its own calls determine motion.
use super::{Course, Platform, Service, counterpart, js};
use crate::seoul::service::{Counterpart, actual, motion::{Limits, Ramp}};

pub(super) fn sample(c: &Course, station: &Platform, service: &Service, time: f64) -> Option<Counterpart> {
    let wait = service.times.get(&station.i)?;
    let (arrival, departure) = wait.pass_at.zip(wait.leave)?;
    if arrival <= 0. || departure < arrival {
        return None;
    }
    let express = service.signal_trains.iter().flatten()
        .filter(|row| !row.reverse && Some(row.number.as_str()) == wait.other.as_deref())
        .find_map(|row| {
            let i = row.calls.iter().position(|p| p.station == station.d && js::or(p.arr, p.dep) == arrival && p.dep == departure)?;
            Some((&row.calls, i))
        });
    let (train, (arr, dep)) = if let Some((calls, i)) = express {
        let mut p = counterpart(calls, time, false)?;
        p.at = c.on_the_way(p.at, false);
        (p, actual(calls, i))
    } else {
        // An isolated overtake annotation may have no corresponding service.
        (estimate(station.berth, arrival, departure, time), (arrival, departure))
    };
    // Keep the existing lead time for the model. A slower approach can
    // already have visible cars before it enters the 26-second window.
    if (time < arr - 26. || time > dep + 26.) && station.away(train.at) >= 150. + c.half_train {
        return None;
    }
    Some(train)
}

fn estimate(berth: f64, arrival: f64, departure: f64, time: f64) -> Counterpart {
    let dt = if time < arrival { time - arrival } else { (time - departure).max(0.) };
    let (distance, v) = if departure > arrival {
        let limits = Limits::metro();
        let ramp = Ramp::new(16., if dt < 0. { limits.brake } else { limits.accel });
        let (x, v) = ramp.sample(dt.abs());
        (dt.signum() * x, v)
    } else {
        (dt * 18., 18.)
    };
    let standing = v == 0.;
    Counterpart {
        at: berth + distance,
        v,
        dwell: if standing { departure - time } else { 0. },
        since: if standing { time - arrival } else { 0. },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::traffic::Traffic;
    use crate::seoul::network::{Database, departure_course};
    use crate::seoul::service::{Runs, departures, read_runs, runs_file};
    use std::sync::Arc;

    #[test]
    fn siding_matches_the_express_clock_at_gayang_and_songpanaru() {
        let db = Database::read(include_bytes!("../../../../../assets/data/seoul.json")).unwrap();
        let bytes = crate::seoul::city::read(&format!("data/{}", runs_file("K9", 0.))).unwrap();
        let rows = read_runs(&bytes, "K9").unwrap();
        for (station, local, express, stops) in [(6, "C9012", "E9504", true), (33, "C9006", "E9502", false)] {
            let runs: Runs = Arc::new(rows.iter().filter(|r| r.number == local || r.number == express).cloned().collect());
            let b = departures(&runs, "K9", station, 1., 0.).into_iter().find(|b| b.run.number == local).unwrap();
            let (plan, c) = departure_course(&db, "K9", station, 1., Some(&b), None);
            let st = c.stations.iter().find(|p| p.i == station).unwrap();
            let s = plan.service.as_deref().unwrap();
            let wait = &s.times[&station];
            assert_eq!(wait.other.as_deref(), Some(express));
            let row = s.signal_trains.iter().flatten().find(|r| r.number == express).unwrap();
            let i = row.calls.iter().position(|p| p.station == st.d).unwrap();
            let (arr, dep) = actual(&row.calls, i);
            assert_eq!(dep > arr, stops);
            let mut scene = Traffic::new(&c, st.berth, 0., None);
            let mut opened = false;
            for t in [arr - 4., arr, (arr + dep) * 0.5, dep - 1., dep, dep + 0.125, dep + 4.] {
                let p = sample(&c, st, s, t).unwrap();
                let reference = counterpart(&row.calls, t, false).unwrap();
                assert_eq!((p.at, p.v), (c.on_the_way(reference.at, false), reference.v));
                scene.overtake(&c, None, s, st.berth, t - s.start);
                let seen = &scene.passing;
                assert!(seen.updated && !seen.cars.is_empty(), "{express} at {t}");
                assert!((seen.motion.speed - p.v * 3.6).abs() < 1e-6);
                let standing = stops && (arr..=dep).contains(&t);
                assert_eq!(seen.motion.standing, standing, "{express} at {t}");
                if !standing || t >= dep - 1. {
                    assert_eq!(seen.open(), 0.);
                }
                opened |= seen.open() > 0.;
            }
            assert_eq!(opened, stops);
            eprintln!("K9 local={local} express={express} planned={:?} actual={arr:.3}..{dep:.3} opened={opened}", wait.pass_at);
        }
    }

    #[test]
    fn isolated_overtake_preserves_the_cruise_and_eases_to_rest() {
        let dt = 0.125;
        let mut last = estimate(0., 100., 130., 70.);
        assert_eq!(last.v, 16.);
        let mut accel = 0.;
        for tick in 1..=720 {
            let time = 70. + f64::from(tick) * dt;
            let train = estimate(0., 100., 130., time);
            assert_eq!(train.v == 0., (100. ..=130.).contains(&time));
            let a = (train.v - last.v) / dt;
            assert!((-3.5 / 3.6 - 1e-6..=3. / 3.6 + 1e-6).contains(&a));
            assert!((a - accel).abs() <= dt + 1e-6);
            assert!((train.at - last.at - (train.v + last.v) * dt * 0.5).abs() <= dt.powi(3) / 12. + 1e-7);
            accel = a;
            last = train;
        }
        assert_eq!(last.v, 16.);
        let pass = estimate(0., 100., 100., 100.);
        assert_eq!((pass.at, pass.v, pass.dwell), (0., 18., 0.));
    }
}
